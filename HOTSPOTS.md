# zstd hotspots

Current `mob/main` @ `06ec3e2`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 91.3 ms | 56.4% | 218 |
| compress | 70.5 ms | 43.5% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 162.0 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 25.0 ms cum 29.7%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.2 ms cum 53.7%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 20.0 ms cum 77.4%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 18.7 ms cum 99.6%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 22.0 ms cum 31.5%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.0 ms cum 55.9%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.4 ms cum 79.4%: `session.jsonl` 0..4000000, level 1, dict none
- compress 14.3 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 36.3 ms over 2, level 1 33.4 ms over 2.
Decode by drain: take each push 59.0 ms over 106, read each push 25.0 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 84.0 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 52.7 ms over 3, session2 17.0 ms over 1.

## targets, ranked by estimated gate ms

- 46.1 ms compress match search: Matcher::block 65.4% of compress; level 1 59.2%, level 3 69.0%
- 20.6 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 17.2 ms decode FSE/state: table reads and sequence state updates
- 14.5 ms compress sequence coding: FSE state transitions and bit writer
- 8.0 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.8 ms decode Huff0 literals: literal table decode
- not a crate target: 20.4 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1581.9 ms, compress 253.0 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.3%, __memmove_evex_unaligned_erms 13.7%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.1%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.4%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 61.0%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.6%, __memmove_evex_unaligned_erms 3.2%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.1%
- decode top 5 inputs: 10.0% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.4% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 65.4% of decode; Huff0 literals 5.3%; libc memcpy/memset 19.4%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.4% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 17.7% `__memmove_evex_unaligned_erms`
- 4.3% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 3.6% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 1.9% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`
- 1.7% `__memset_evex_unaligned_erms`

Source lines (share of this role):

- 20.1% `sequence.rs:657` - `*dst[at..]`
- 16.8% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.4% `sequence.rs:0` - inlined sequence loop
- 3.9% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.7% `sequence.rs:480` - `lit_raw = ll_entries[next_lit_index & index_mask];`
- 3.1% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.0% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 2.6% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`

Inner-loop budget from attributed lines: chunk copies 22.6%, bitstream 8.7%, FSE/state 18.8%, Vec/alloc 4.4%; libc memcpy/memset 18.2% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 26.5%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.5%, <nanocode_zstd::entropy::bitstream::BitDStream>::reload 3.4%, <usize>::wrapping_sub 2.0%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 1.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 1.7%.

Sample objects: nzstd.abi3.so 77.6%, libc.so.6 19.6%, python3.13 2.8%.

## compress

Ranked: match search in `Matcher::block` is 65.4% of compress; sequence coding 20.6%; Huffman encode 2.8%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 65.4% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.6% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.0% `__memmove_evex_unaligned_erms`
- 2.8% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.5% `nanocode_zstd::encode::literals::write`
- 0.7% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.5% `matcher.rs:56` - `(position as u32) << 8 | (word >> 56) as u32`
- 5.4% `matcher.rs:66` - `(position as u32) << 8 | ((word >> 24) as u32 & 0xFF)`
- 5.2% `matcher.rs:374` - `long[slot] = entry(position, word);`
- 3.9% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.1% `matcher.rs:0` - inlined matcher loop
- 2.7% `num.rs:154` - shared core/alloc line
- 2.6% `fse.rs:356` - `pub(crate) fn build_offset_sequence_dtable_from(`
- 2.6% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 46.1%, FSE+bit-writer 6.1%, sequence coding 4.5%, literals 0.9%, Vec/alloc 7.5%.

Inlined self time: nanocode_zstd::encode::matcher::fast 13.4%, nanocode_zstd::encode::matcher::double_fast::<true: b... 10.8%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.1%, nanocode_zstd::encode::matcher::short_entry 5.1%, nanocode_zstd::encode::matcher::common 4.5%, <usize>::wrapping_sub 4.5%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 59.2%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.4%, __memmove_evex_unaligned_erms 5.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.7%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 23.4%, nanocode_zstd::encode::matcher::read64 4.7%, nanocode_zstd::encode::matcher::common8 4.1%, nanocode_zstd::encode::matcher::entry_position 4.1%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.9%, __memmove_evex_unaligned_erms 1.6%, <alloc::vec::Vec<u8>>::reserve 0.7%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 14.6%, nanocode_zstd::encode::matcher::short_entry 13.0%, nanocode_zstd::encode::matcher::compact_entry 11.5%, <core::ops::range::RangeFrom<usize> as core::slic... 7.3%.

Sample objects: nzstd.abi3.so 94.0%, libc.so.6 3.4%, python3.13 2.3%, libm.so.6 0.3%.

## header

0.2 ms over 270 inputs; Python-call and allocation noise, not a crate hotspot.

## method

`output/profile.py` times each role on the gate sample using a fresh native build
(`output/native`) and runs the same inputs under `perf record -F 1999` against a
symbol-preserving build (`output/target`). Both rebuild from source when it changes.
Percentages are self time within a role, so they exclude the other roles' work.
`libc.so.6[172b09]` is memcpy and `[173353]` is memset. The outside-crate lines
attribute those samples to `take_output`, `read`, PyBytes and wrapper appends from
the folded DWARF call stacks.
If perf is unavailable, the same refresh still renders the role and input timings.
`uint_macros.rs` lines are shared integer primitives and inherit their caller's share.
The cross-check comes from `output/profile-full.json`, regenerated for the same SHA with
`python3 output/profile.py --all --rounds=1 --each=1 --perf --perf-reps=3
--perf-sample=all --prefix full --out output/profile-full.json`.

Refresh: `git pull --rebase mob main`, `sh build.sh`,
`python3 output/profile.py --rounds=7 --each=2 --perf --perf-reps=10`,
`python3 output/refresh_hotspots.py`.