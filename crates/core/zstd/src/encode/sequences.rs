use super::{
    bits::{BITS_PER_ADD_MAX, BitWriter},
    fse::{self, CState, CTable},
};
use crate::sequence::{
    LITERAL_LENGTH_BASELINES, LITERAL_LENGTH_DEFAULT_DISTRIBUTION, LITERAL_LENGTH_EXTRA_BITS,
    LL_DEFAULT_LOG, MATCH_LENGTH_BASELINES, MATCH_LENGTH_DEFAULT_DISTRIBUTION,
    MATCH_LENGTH_EXTRA_BITS, ML_DEFAULT_LOG, OF_DEFAULT_LOG, OFFSET_DEFAULT_DISTRIBUTION,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sequence {
    pub(crate) literal_length: u32,
    pub(crate) match_length: u32,
    pub(crate) offset_base: u32,
}

const OFFSET_CODES: usize = 32;
const LONG_COUNT_FROM: usize = 0x80;
const LONGEST_COUNT_FROM: usize = 0x7F00;
const LOW_PROBABILITY_FROM: usize = 2048;
const LITERAL_CODE_TABLE: usize = 64;
const MATCH_CODE_TABLE: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Literal,
    Offset,
    Match,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Literal, Self::Offset, Self::Match];

    const fn table_log_max(self) -> u32 {
        match self {
            Self::Literal | Self::Match => 9,
            Self::Offset => 8,
        }
    }

    const fn symbols(self) -> usize {
        match self {
            Self::Literal => LITERAL_LENGTH_BASELINES.len(),
            Self::Offset => OFFSET_CODES,
            Self::Match => MATCH_LENGTH_BASELINES.len(),
        }
    }

    const fn defaults(self) -> (&'static [i16], u32) {
        match self {
            Self::Literal => (&LITERAL_LENGTH_DEFAULT_DISTRIBUTION, LL_DEFAULT_LOG),
            Self::Offset => (&OFFSET_DEFAULT_DISTRIBUTION, OF_DEFAULT_LOG),
            Self::Match => (&MATCH_LENGTH_DEFAULT_DISTRIBUTION, ML_DEFAULT_LOG),
        }
    }
}

#[derive(Clone, Copy)]
enum Table {
    Predefined,
    Rle,
    Compressed {
        norm: [i16; MATCH_LENGTH_BASELINES.len()],
        max_symbol: usize,
        table_log: u32,
    },
}

#[derive(Clone, Copy)]
enum Mode {
    Predefined = 0,
    Rle = 1,
    Compressed = 2,
    Repeat = 3,
}

const fn code_table<const N: usize>(baselines: &[u32], shift: u32) -> [u8; N] {
    let mut table = [0_u8; N];
    let mut value = 0;
    while value < N {
        let mut code = 0;
        while code + 1 < baselines.len() && baselines[code + 1] <= value as u32 + shift {
            code += 1;
        }
        table[value] = code as u8;
        value += 1;
    }
    table
}

static LITERAL_CODES: [u8; LITERAL_CODE_TABLE] = code_table(&LITERAL_LENGTH_BASELINES, 0);
static MATCH_CODES: [u8; MATCH_CODE_TABLE] = code_table(&MATCH_LENGTH_BASELINES, 3);
const LITERAL_CODE_DELTA: u32 = 19;
const MATCH_CODE_DELTA: u32 = 36;
const SYMBOLS: usize = 256;

const fn padded_bases(src: &[u32]) -> [u32; SYMBOLS] {
    let mut table = [0_u32; SYMBOLS];
    let mut index = 0;
    while index < src.len() {
        table[index] = src[index];
        index += 1;
    }
    table
}

const fn padded_bits(src: &[u8]) -> [u8; SYMBOLS] {
    let mut table = [0_u8; SYMBOLS];
    let mut index = 0;
    while index < src.len() {
        table[index] = src[index];
        index += 1;
    }
    table
}

static LITERAL_BASES: [u32; SYMBOLS] = padded_bases(&LITERAL_LENGTH_BASELINES);
static LITERAL_BITS: [u8; SYMBOLS] = padded_bits(&LITERAL_LENGTH_EXTRA_BITS);
static MATCH_BASES: [u32; SYMBOLS] = padded_bases(&MATCH_LENGTH_BASELINES);
static MATCH_BITS: [u8; SYMBOLS] = padded_bits(&MATCH_LENGTH_EXTRA_BITS);

#[inline]
fn literal_code(length: u32) -> u8 {
    match LITERAL_CODES.get(length as usize) {
        Some(&code) => code,
        None => (fse::highbit(length) + LITERAL_CODE_DELTA) as u8,
    }
}

#[inline]
fn match_code(length: u32) -> u8 {
    let base = length - 3;
    match MATCH_CODES.get(base as usize) {
        Some(&code) => code,
        None => (fse::highbit(base) + MATCH_CODE_DELTA) as u8,
    }
}

#[derive(Default)]
pub(crate) struct SequenceCoder {
    committed: [Option<Table>; 3],
    pending: [Option<Table>; 3],
    codes: Vec<u32>,
    tables: [CTable; 3],
    spread: Vec<u8>,
    description: Vec<u8>,
}

impl SequenceCoder {
    pub(crate) const fn reset(&mut self) {
        self.committed = [None; 3];
        self.pending = [None; 3];
    }

    pub(crate) const fn commit(&mut self) {
        self.committed = self.pending;
    }

    pub(crate) fn write(&mut self, out: &mut Vec<u8>, sequences: &[Sequence]) -> usize {
        self.pending = self.committed;
        let count = sequences.len();
        if count < LONG_COUNT_FROM {
            out.push(count as u8);
        } else if count < LONGEST_COUNT_FROM {
            out.extend_from_slice(&[((count >> 8) + LONG_COUNT_FROM) as u8, count as u8]);
        } else {
            let rest = u16::try_from(count - LONGEST_COUNT_FROM)
                .expect("a block's sequences fit the count field");
            out.push(0xFF);
            out.extend_from_slice(&rest.to_le_bytes());
        }
        if count == 0 {
            return 0;
        }
        let mut covered = 0_usize;
        let mut counts = [[0_u32; SYMBOLS]; 3];
        self.codes.clear();
        for sequence in sequences {
            assert!(
                sequence.match_length >= 3,
                "a match is at least three bytes"
            );
            assert!(sequence.offset_base >= 1, "an offset value is at least one");
            let literal = literal_code(sequence.literal_length);
            let offset = fse::highbit(sequence.offset_base) as u8;
            let matched = match_code(sequence.match_length);
            counts[0][usize::from(literal)] += 1;
            counts[1][usize::from(offset)] += 1;
            counts[2][usize::from(matched)] += 1;
            covered += sequence.match_length as usize;
            self.codes.push(
                u32::from(literal) | (u32::from(offset) << 8) | (u32::from(matched) << 16),
            );
        }
        let modes_at = out.len();
        out.push(0);
        let mut modes = 0_u8;
        for (index, kind) in Kind::ALL.into_iter().enumerate() {
            let mode = self.choose(index, kind, &counts[index], count, out);
            modes |= (mode as u8) << (6 - 2 * index);
        }
        out[modes_at] = modes;
        self.encode(out, sequences);
        covered
    }

    fn choose(
        &mut self,
        index: usize,
        kind: Kind,
        counts: &[u32],
        total: usize,
        out: &mut Vec<u8>,
    ) -> Mode {
        let max_symbol = counts.iter().rposition(|&n| n > 0).unwrap_or(0);
        assert!(max_symbol < kind.symbols(), "a code is in its alphabet");
        if counts[max_symbol] as usize == total {
            out.push(max_symbol as u8);
            self.tables[index].rle(max_symbol as u8);
            self.pending[index] = Some(Table::Rle);
            return Mode::Rle;
        }
        let (defaults, default_log) = kind.defaults();
        let predefined = fse::cost_bits(counts, max_symbol, defaults, default_log);
        let repeat = match self.committed[index] {
            Some(Table::Predefined) => predefined,
            Some(Table::Compressed {
                norm,
                max_symbol: covered,
                table_log,
            }) if max_symbol <= covered => {
                fse::cost_bits(counts, max_symbol, &norm[..=covered], table_log)
            }
            _ => None,
        };
        let table_log = fse::optimal_table_log(kind.table_log_max(), total, max_symbol);
        let mut norm = [0_i16; MATCH_LENGTH_BASELINES.len()];
        fse::normalize(
            &mut norm,
            table_log,
            counts,
            total,
            max_symbol,
            total >= LOW_PROBABILITY_FROM,
        );
        self.description.clear();
        fse::write_description(&mut self.description, &norm, max_symbol, table_log);
        let compressed = fse::cost_bits(counts, max_symbol, &norm, table_log)
            .expect("a distribution covers its own symbols")
            + 8.0 * self.description.len() as f64;
        let best_reused = match (repeat, predefined) {
            (Some(repeat), Some(predefined)) if predefined < repeat => {
                Some((Mode::Predefined, predefined))
            }
            (Some(repeat), _) => Some((Mode::Repeat, repeat)),
            (None, Some(predefined)) => Some((Mode::Predefined, predefined)),
            (None, None) => None,
        };
        match best_reused {
            Some((Mode::Repeat, cost)) if cost <= compressed => {
                let Some(Table::Compressed {
                    norm,
                    max_symbol,
                    table_log,
                }) = self.committed[index]
                else {
                    let (defaults, default_log) = kind.defaults();
                    self.tables[index].build(
                        defaults,
                        defaults.len() - 1,
                        default_log,
                        &mut self.spread,
                    );
                    return Mode::Repeat;
                };
                self.tables[index].build(&norm, max_symbol, table_log, &mut self.spread);
                Mode::Repeat
            }
            Some((Mode::Predefined, cost)) if cost <= compressed => {
                self.tables[index].build(
                    defaults,
                    defaults.len() - 1,
                    default_log,
                    &mut self.spread,
                );
                self.pending[index] = Some(Table::Predefined);
                Mode::Predefined
            }
            _ => {
                out.extend_from_slice(&self.description);
                self.tables[index].build(&norm, max_symbol, table_log, &mut self.spread);
                self.pending[index] = Some(Table::Compressed {
                    norm,
                    max_symbol,
                    table_log,
                });
                Mode::Compressed
            }
        }
    }

    fn encode(&self, out: &mut Vec<u8>, sequences: &[Sequence]) {
        let [literal_table, offset_table, match_table] = &self.tables;
        let last = sequences.len() - 1;
        let last_codes = self.codes[last];
        let last_literal = last_codes as u8;
        let last_offset = (last_codes >> 8) as u8;
        let last_match = (last_codes >> 16) as u8;
        let mut bits = BitWriter::new(out);
        let mut match_state = CState::new(match_table, last_match);
        let mut offset_state = CState::new(offset_table, last_offset);
        let mut literal_state = CState::new(literal_table, last_literal);
        add_extra(
            &mut bits,
            &sequences[last],
            last_literal,
            last_offset,
            last_match,
        );
        let mut cursor = last;
        while cursor > 1 {
            let first = encode_step(
                self.codes[cursor - 1],
                &sequences[cursor - 1],
                &mut offset_state,
                &mut match_state,
                &mut literal_state,
                offset_table,
                match_table,
                literal_table,
            );
            let second = encode_step(
                self.codes[cursor - 2],
                &sequences[cursor - 2],
                &mut offset_state,
                &mut match_state,
                &mut literal_state,
                offset_table,
                match_table,
                literal_table,
            );
            let first_bits = first.1 + first.3;
            let second_bits = second.1 + second.3;
            if first_bits + second_bits <= BITS_PER_ADD_MAX {
                let first_value = first.0 | (first.2 << first.1);
                let second_value = second.0 | (second.2 << second.1);
                bits.add(
                    first_value | (second_value << first_bits),
                    first_bits + second_bits,
                );
            } else {
                emit_step(&mut bits, first);
                emit_step(&mut bits, second);
            }
            cursor -= 2;
        }
        if cursor == 1 {
            let step = encode_step(
                self.codes[0],
                &sequences[0],
                &mut offset_state,
                &mut match_state,
                &mut literal_state,
                offset_table,
                match_table,
                literal_table,
            );
            emit_step(&mut bits, step);
        }
        match_state.flush(&mut bits, match_table);
        offset_state.flush(&mut bits, offset_table);
        literal_state.flush(&mut bits, literal_table);
        bits.close();
    }
}

#[inline]
const fn mask(value: u64, bits: u32) -> u64 {
    value & ((1_u64 << bits).wrapping_sub(1))
}

#[inline(always)]
fn encode_step(
    packed: u32,
    sequence: &Sequence,
    offset_state: &mut CState,
    match_state: &mut CState,
    literal_state: &mut CState,
    offset_table: &CTable,
    match_table: &CTable,
    literal_table: &CTable,
) -> (u64, u32, u64, u32) {
    let literal_code = packed as u8;
    let offset_code = (packed >> 8) as u8;
    let match_code = (packed >> 16) as u8;
    let (offset_value, offset_bits) = offset_state.next(offset_table, offset_code);
    let (match_value, match_bits) = match_state.next(match_table, match_code);
    let (literal_value, literal_bits) = literal_state.next(literal_table, literal_code);
    let state_bits = offset_bits + match_bits;
    let states = mask(offset_value, offset_bits)
        | (mask(match_value, match_bits) << offset_bits)
        | (mask(literal_value, literal_bits) << state_bits);
    let state_bits = state_bits + literal_bits;
    let (extra, extra_bits) = if literal_code < 16 && match_code < 32 {
        let offset_bits = u32::from(offset_code);
        (
            u64::from(sequence.offset_base - (1 << offset_bits)),
            offset_bits,
        )
    } else {
        extra(sequence, literal_code, offset_code, match_code)
    };
    (states, state_bits, extra, extra_bits)
}

#[inline(always)]
fn emit_step(bits: &mut BitWriter<'_>, step: (u64, u32, u64, u32)) {
    let (states, state_bits, extra, extra_bits) = step;
    if state_bits + extra_bits <= BITS_PER_ADD_MAX {
        bits.add(states | (extra << state_bits), state_bits + extra_bits);
    } else {
        bits.add(states, state_bits);
        bits.add(extra, extra_bits);
    }
}

#[inline]
fn add_extra(
    bits: &mut BitWriter<'_>,
    sequence: &Sequence,
    literal_code: u8,
    offset_code: u8,
    match_code: u8,
) {
    let (value, bits_out) = extra(sequence, literal_code, offset_code, match_code);
    bits.add(value, bits_out);
}

#[inline]
fn extra(
    sequence: &Sequence,
    literal_code: u8,
    offset_code: u8,
    match_code: u8,
) -> (u64, u32) {
    let literal_code = usize::from(literal_code);
    let match_code = usize::from(match_code);
    let literal_bits = u32::from(LITERAL_BITS[literal_code]);
    let match_bits = u32::from(MATCH_BITS[match_code]);
    let literal_extra = u64::from(sequence.literal_length - LITERAL_BASES[literal_code]);
    let match_extra = u64::from(sequence.match_length - MATCH_BASES[match_code]);
    let offset_bits = u32::from(offset_code);
    let value = literal_extra
        | (match_extra << literal_bits)
        | (u64::from(sequence.offset_base - (1 << offset_bits)) << (literal_bits + match_bits));
    (value, literal_bits + match_bits + offset_bits)
}
