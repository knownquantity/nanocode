use super::sequences::Sequence;

const HASH_MULTIPLIER: u64 = 0xCF1B_BCDC_B7A5_6463;
const SEARCH_STRENGTH: u32 = 8;
const HASH_READ_SIZE: usize = 8;
const LONG_MATCH: u32 = 8;
const REPEAT_OFFSETS_START: [u32; 3] = [1, 4, 8];
pub(crate) const MATCH_MIN: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Strategy {
    Fast,
    DoubleFast,
}

#[inline]
fn read32(data: &[u8], at: usize) -> u32 {
    let word = data[at..].first_chunk::<4>().expect("four bytes");
    u32::from_le_bytes(*word)
}

#[inline]
fn read64(data: &[u8], at: usize) -> u64 {
    let word = data[at..].first_chunk::<8>().expect("eight bytes");
    u64::from_le_bytes(*word)
}

#[inline]
fn read128(data: &[u8], at: usize) -> u128 {
    let word = data[at..].first_chunk::<16>().expect("sixteen bytes");
    u128::from_le_bytes(*word)
}

#[inline]
const fn hash(word: u64, bytes: u32, log: u32) -> usize {
    ((word << (64 - 8 * bytes)).wrapping_mul(HASH_MULTIPLIER) >> (64 - log)) as usize
}

#[inline]
const fn hash_window(word: u64, bytes: u32, log: u32) -> usize {
    (word.wrapping_mul(HASH_MULTIPLIER) >> (8 * bytes - log)) as usize
}

#[inline]
const fn entry(position: usize, word: u64) -> u64 {
    (position as u64) << 32 | (word as u32 as u64)
}

#[inline]
const fn entry_position(entry: u64) -> usize {
    (entry >> 32) as usize
}

#[inline]
const fn compact_entry(position: usize, word: u64) -> u32 {
    (position as u32) << 8 | (word >> 56) as u32
}

#[inline]
const fn compact_position(entry: u32) -> usize {
    (entry >> 8) as usize
}

#[inline]
const fn short_entry(position: usize, word: u64) -> u32 {
    (position as u32) << 8 | ((word >> 24) as u32 & 0xFF)
}

#[inline(always)]
fn common(data: &[u8], earlier: usize, current: usize, end: usize) -> usize {
    let mut length = 0;
    while current + length + 16 <= end {
        let difference = read128(data, earlier + length) ^ read128(data, current + length);
        if difference != 0 {
            return length + (difference.trailing_zeros() / 8) as usize;
        }
        length += 16;
    }
    while current + length + 8 <= end {
        let difference = read64(data, earlier + length) ^ read64(data, current + length);
        if difference != 0 {
            return length + (difference.trailing_zeros() / 8) as usize;
        }
        length += 8;
    }
    while current + length < end && data[earlier + length] == data[current + length] {
        length += 1;
    }
    length
}

#[inline(always)]
fn common8(data: &[u8], earlier: usize, current: usize, end: usize) -> usize {
    let mut length = 0;
    if current + 8 <= end {
        let difference = read64(data, earlier) ^ read64(data, current);
        if difference != 0 {
            return (difference.trailing_zeros() / 8) as usize;
        }
        length = 8;
    }
    while current + length + 16 <= end {
        let difference = read128(data, earlier + length) ^ read128(data, current + length);
        if difference != 0 {
            return length + (difference.trailing_zeros() / 8) as usize;
        }
        length += 16;
    }
    while current + length + 8 <= end {
        let difference = read64(data, earlier + length) ^ read64(data, current + length);
        if difference != 0 {
            return length + (difference.trailing_zeros() / 8) as usize;
        }
        length += 8;
    }
    while current + length < end && data[earlier + length] == data[current + length] {
        length += 1;
    }
    length
}

#[inline]
const fn reaches(distance_max: usize, candidate: usize, position: usize) -> bool {
    position.wrapping_sub(candidate).wrapping_sub(1) < distance_max
}

#[inline]
fn repeat_word(distance_max: usize, data: &[u8], position: usize, offset: u32, word: u32) -> bool {
    let offset = offset as usize;
    offset <= position
        && offset <= distance_max
        && read32(data, position - offset) == word
}

pub(crate) struct Emitter {
    pub(crate) literals: Vec<u8>,
    pub(crate) sequences: Vec<Sequence>,
    pub(crate) repeats: [u32; 3],
}

impl Emitter {
    pub(crate) fn new(block_max: usize) -> Self {
        Self {
            literals: Vec::with_capacity(block_max),
            sequences: Vec::with_capacity(block_max / MATCH_MIN),
            repeats: REPEAT_OFFSETS_START,
        }
    }

    pub(crate) const fn reset(&mut self) {
        self.repeats = REPEAT_OFFSETS_START;
    }

    #[inline(always)]
    fn emit(&mut self, data: &[u8], anchor: usize, start: usize, offset: usize, length: usize) {
        assert!(anchor <= start, "a match starts after its literals");
        assert!(length >= MATCH_MIN, "a match is at least {MATCH_MIN} bytes");
        assert!(
            offset >= 1 && offset <= start,
            "a match reaches back into the history"
        );
        self.literals.extend_from_slice(&data[anchor..start]);
        let literal_length = (start - anchor) as u32;
        let offset_base = self.offset_base(offset as u32, literal_length == 0);
        self.sequences.push(Sequence {
            literal_length,
            match_length: length as u32,
            offset_base,
        });
    }

    const fn offset_base(&mut self, offset: u32, no_literals: bool) -> u32 {
        let [first, second, third] = self.repeats;
        if no_literals {
            if offset == second {
                self.repeats = [second, first, third];
                return 1;
            }
            if offset == third {
                self.repeats = [third, first, second];
                return 2;
            }
            if first > 1 && offset == first - 1 {
                self.repeats = [offset, first, second];
                return 3;
            }
        } else {
            if offset == first {
                return 1;
            }
            if offset == second {
                self.repeats = [second, first, third];
                return 2;
            }
            if offset == third {
                self.repeats = [third, first, second];
                return 3;
            }
        }
        self.repeats = [offset, first, second];
        offset + 3
    }

    fn tail(&mut self, data: &[u8], anchor: usize, end: usize) {
        self.literals.extend_from_slice(&data[anchor..end]);
    }
}

pub(crate) struct Matcher {
    hash_log: u32,
    compact: bool,
    chain_log: u32,
    match_bytes: u32,
    distance_max: usize,
    tables: Tables,
}

enum Tables {
    Fast(Vec<u64>),
    DoubleFast { long: Vec<u32>, short: Vec<u32>, tags: Vec<u8> },
}

impl Matcher {
    pub(crate) fn new(
        strategy: Strategy,
        hash_log: u32,
        chain_log: u32,
        match_min: u32,
        distance_max: usize,
        compact: bool,
    ) -> Self {
        let tables = match strategy {
            Strategy::Fast => Tables::Fast(vec![0; 1 << hash_log]),
            Strategy::DoubleFast => Tables::DoubleFast {
                long: vec![0; 1 << hash_log],
                short: vec![0; 1 << chain_log],
                tags: if compact {
                    Vec::new()
                } else {
                    vec![0; 1 << hash_log]
                },
            },
        };
        Self {
            hash_log,
            compact,
            chain_log,
            match_bytes: match_min.clamp(4, 7),
            distance_max,
            tables,
        }
    }

    pub(crate) fn prime(&mut self, data: &[u8], end: usize) {
        let last = end.min(data.len().saturating_sub(HASH_READ_SIZE));
        match &mut self.tables {
            Tables::Fast(table) => {
                if data.len() >= HASH_READ_SIZE {
                    table.fill(u64::from(read32(data, 0)));
                }
                for position in 0..last {
                    let word = read64(data, position);
                    let slot = hash_window(word, self.match_bytes, self.hash_log) & (table.len() - 1);
                    table[slot] = entry(position, word);
                }
            }
            Tables::DoubleFast { long, short, tags } => {
                if self.compact && data.len() >= HASH_READ_SIZE {
                    short.fill(short_entry(0, u64::from(read32(data, 0))));
                }
                for position in 0..last {
                    let word = read64(data, position);
                    let slot = hash(word, LONG_MATCH, self.hash_log);
                    let short_slot =
                        hash_window(word, self.match_bytes, self.chain_log) & (short.len() - 1);
                    if self.compact {
                        long[slot] = compact_entry(position, word);
                        short[short_slot] = short_entry(position, word);
                    } else {
                        long[slot] = position as u32;
                        tags[slot] = (word >> 56) as u8;
                        short[short_slot] = position as u32;
                    }
                }
            }
        }
    }

    pub(crate) fn block(&mut self, data: &[u8], start: usize, end: usize, emitter: &mut Emitter) {
        assert!(end <= data.len() && start <= end);
        assert!(
            data.len() < u32::MAX as usize,
            "positions fit the hash tables"
        );
        if end - start <= HASH_READ_SIZE + 1 {
            return emitter.tail(data, start, end);
        }
        match &mut self.tables {
            Tables::Fast(table) => fast(
                table,
                self.hash_log,
                self.match_bytes,
                self.distance_max,
                data,
                start,
                end,
                emitter,
            ),
            Tables::DoubleFast { long, short, tags } => {
                let compact = self.compact;
                let (hash_log, chain_log, match_bytes, distance_max) = (
                    self.hash_log,
                    self.chain_log,
                    self.match_bytes,
                    self.distance_max,
                );
                if compact {
                    double_fast::<true>(
                        long,
                        short,
                        tags,
                        hash_log,
                        chain_log,
                        match_bytes,
                        distance_max,
                        data,
                        start,
                        end,
                        emitter,
                    )
                } else {
                    double_fast::<false>(
                        long,
                        short,
                        tags,
                        hash_log,
                        chain_log,
                        match_bytes,
                        distance_max,
                        data,
                        start,
                        end,
                        emitter,
                    )
                }
            }
        }
    }
}

fn fast(
    long: &mut [u64],
    hash_log: u32,
    bytes: u32,
    distance_max: usize,
    data: &[u8],
    start: usize,
    end: usize,
    emitter: &mut Emitter,
) {
    let data = &data[..end];
    let end = data.len();
    let limit = end - HASH_READ_SIZE;
    assert!(long.len().is_power_of_two());
    assert_eq!(long.len(), 1 << hash_log);
    let mask = long.len() - 1;
    let (mut position, mut anchor) = (start, start);
    while position < limit {
        let searched = position;
        let word = read64(data, position);
        let slot = hash_window(word, bytes, hash_log) & mask;
        let stored = long[slot];
        let tag = stored as u32;
        long[slot] = entry(position, word);
        let first = emitter.repeats[0];
        if repeat_word(
            distance_max,
            data,
            position + 1,
            first,
            (word >> 8) as u32,
        ) {
            let at = position + 1;
            let earlier = at - first as usize;
            let length = 4 + common8(data, earlier + 4, at + 4, end);
            emitter.emit(data, anchor, at, first as usize, length);
            position = at + length;
        } else if tag == word as u32
            && reaches(distance_max, entry_position(stored), position)
        {
            let candidate = entry_position(stored);
            let mut length = 4 + common8(data, candidate + 4, position + 4, end);
            let (mut earlier, mut at) = (candidate, position);
            while at > anchor && earlier > 0 && data[at - 1] == data[earlier - 1] {
                at -= 1;
                earlier -= 1;
                length += 1;
            }
            emitter.emit(data, anchor, at, at - earlier, length);
            position = at + length;
        } else {
            position += (position.wrapping_sub(anchor) >> SEARCH_STRENGTH) + 1;
            continue;
        }
        anchor = position;
        if position <= limit {
            let inserted = searched + 2;
            let inserted_word = read64(data, inserted);
            long[hash_window(inserted_word, bytes, hash_log) & mask] = entry(inserted, inserted_word);
            let behind = position - 2;
            let behind_word = read64(data, behind);
            long[hash_window(behind_word, bytes, hash_log) & mask] = entry(behind, behind_word);
            while position <= limit {
                let word = read64(data, position);
                if !repeat_word(
                    distance_max,
                    data,
                    position,
                    emitter.repeats[1],
                    word as u32,
                ) {
                    break;
                }
                let offset = emitter.repeats[1] as usize;
                let length = 4 + common8(data, position - offset + 4, position + 4, end);
                long[hash_window(word, bytes, hash_log) & mask] = entry(position, word);
                emitter.emit(data, anchor, position, offset, length);
                position += length;
                anchor = position;
            }
        }
    }
    emitter.tail(data, anchor, end);
}

#[inline(always)]
fn long_get<const COMPACT: bool>(long: &[u32], tags: &[u8], slot: usize) -> (usize, u8) {
    if COMPACT {
        let entry = long[slot];
        (compact_position(entry), entry as u8)
    } else {
        (long[slot] as usize, tags[slot])
    }
}

#[inline(always)]
fn long_set<const COMPACT: bool>(
    long: &mut [u32],
    tags: &mut [u8],
    slot: usize,
    position: usize,
    word: u64,
) {
    if COMPACT {
        long[slot] = compact_entry(position, word);
    } else {
        long[slot] = position as u32;
        tags[slot] = (word >> 56) as u8;
    }
}

#[inline(always)]
fn short_get<const COMPACT: bool>(short: &[u32], slot: usize) -> (usize, u8) {
    let entry = short[slot];
    if COMPACT {
        (compact_position(entry), entry as u8)
    } else {
        (entry as usize, 0)
    }
}

#[inline(always)]
fn short_set<const COMPACT: bool>(
    short: &mut [u32],
    slot: usize,
    position: usize,
    word: u64,
) {
    short[slot] = if COMPACT {
        short_entry(position, word)
    } else {
        position as u32
    };
}

fn double_fast<const COMPACT: bool>(
    long: &mut [u32],
    short: &mut [u32],
    tags: &mut [u8],
    long_log: u32,
    short_log: u32,
    bytes: u32,
    distance_max: usize,
    data: &[u8],
    start: usize,
    end: usize,
    emitter: &mut Emitter,
) {
    let data = &data[..end];
    let end = data.len();
    let limit = end - HASH_READ_SIZE;
    let (mut position, mut anchor) = (start, start);
    assert!(long.len().is_power_of_two());
    assert!(short.len().is_power_of_two());
    assert_eq!(long.len(), 1 << long_log);
    assert_eq!(short.len(), 1 << short_log);
    let short_mask = short.len() - 1;
    while position < limit {
        let searched = position;
        let word = read64(data, position);
        let long_slot = hash(word, LONG_MATCH, long_log);
        let short_slot = hash_window(word, bytes, short_log) & short_mask;
        let first = emitter.repeats[0];
        let (at, earlier, length) = if repeat_word(
            distance_max,
            data,
            position + 1,
            first,
            (word >> 8) as u32,
        ) {
            long_set::<COMPACT>(long, tags, long_slot, position, word);
            short_set::<COMPACT>(short, short_slot, position, word);
            let at = position + 1;
            let earlier = at - first as usize;
            (at, earlier, 4 + common8(data, earlier + 4, at + 4, end))
        } else {
            let (long_candidate, long_tag) = long_get::<COMPACT>(long, tags, long_slot);
            long_set::<COMPACT>(long, tags, long_slot, position, word);
            if long_tag == (word >> 56) as u8
                && reaches(distance_max, long_candidate, position)
                && read64(data, long_candidate) == word
            {
                short_set::<COMPACT>(short, short_slot, position, word);
                (
                    position,
                    long_candidate,
                    8 + common(data, long_candidate + 8, position + 8, end),
                )
            } else {
                let (short_candidate, short_tag) = short_get::<COMPACT>(short, short_slot);
                short_set::<COMPACT>(short, short_slot, position, word);
                if (!COMPACT || short_tag == (word as u32 >> 24) as u8)
                    && reaches(distance_max, short_candidate, position)
                    && read32(data, short_candidate) == word as u32
                {
                    let next = position + 1;
                    let next_word = read64(data, next);
                    let next_slot = hash(next_word, LONG_MATCH, long_log);
                    let (next_candidate, next_tag) = long_get::<COMPACT>(long, tags, next_slot);
                    long_set::<COMPACT>(long, tags, next_slot, next, next_word);
                    if next_tag == (next_word >> 56) as u8
                        && reaches(distance_max, next_candidate, next)
                        && read64(data, next_candidate) == next_word
                    {
                        (
                            next,
                            next_candidate,
                            8 + common(data, next_candidate + 8, next + 8, end),
                        )
                    } else {
                        (
                            position,
                            short_candidate,
                            4 + common8(data, short_candidate + 4, position + 4, end),
                        )
                    }
                } else {
                    position += (position.wrapping_sub(anchor) >> SEARCH_STRENGTH) + 1;
                    continue;
                }
            }
        };
        let (mut at, mut earlier, mut length) = (at, earlier, length);
        while at > anchor && earlier > 0 && data[at - 1] == data[earlier - 1] {
            at -= 1;
            earlier -= 1;
            length += 1;
        }
        emitter.emit(data, anchor, at, at - earlier, length);
        position = at + length;
        anchor = position;
        if position <= limit {
            let inserted = searched + 2;
            let inserted_word = read64(data, inserted);
            let inserted_slot = hash(inserted_word, LONG_MATCH, long_log);
            long_set::<COMPACT>(long, tags, inserted_slot, inserted, inserted_word);
            short_set::<COMPACT>(
                short,
                hash_window(inserted_word, bytes, short_log) & short_mask,
                inserted,
                inserted_word,
            );
            let behind = position - 2;
            let behind_word = read64(data, behind);
            let behind_slot = hash(behind_word, LONG_MATCH, long_log);
            long_set::<COMPACT>(long, tags, behind_slot, behind, behind_word);
            let previous = position - 1;
            let previous_word = read64(data, previous);
            short_set::<COMPACT>(
                short,
                hash_window(previous_word, bytes, short_log) & short_mask,
                previous,
                previous_word,
            );
            while position <= limit {
                let word = read64(data, position);
                if !repeat_word(
                    distance_max,
                    data,
                    position,
                    emitter.repeats[1],
                    word as u32,
                ) {
                    break;
                }
                let offset = emitter.repeats[1] as usize;
                let length = 4 + common8(data, position - offset + 4, position + 4, end);
                let slot = hash(word, LONG_MATCH, long_log);
                long_set::<COMPACT>(long, tags, slot, position, word);
                short_set::<COMPACT>(
                    short,
                    hash_window(word, bytes, short_log) & short_mask,
                    position,
                    word,
                );
                emitter.emit(data, anchor, position, offset, length);
                position += length;
                anchor = position;
            }
        }
    }
    emitter.tail(data, anchor, end);
}
