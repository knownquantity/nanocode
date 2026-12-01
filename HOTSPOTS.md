# zstd hotspots

Current `mob/main` @ `4d3ac02`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 122.2 ms | 60.8% | 218 |
| compress | 78.6 ms | 39.1% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 201.0 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 37.0 ms cum 32.8%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 30.5 ms cum 59.9%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 22.9 ms cum 80.3%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 22.0 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 24.5 ms cum 31.7%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.5 ms cum 55.6%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.0 ms cum 78.8%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.5 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 41.0 ms over 2, level 1 36.5 ms over 2.
Decode by drain: take each push 90.6 ms over 106, read each push 22.0 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 112.6 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 59.0 ms over 3, session2 18.5 ms over 1.

## targets, ranked by estimated gate ms

- 49.4 ms compress match search: Matcher::block 62.8% of compress; level 1 53.8%, level 3 67.5%
- 28.8 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 17.7 ms decode FSE/state: table reads and sequence state updates
- 16.8 ms compress sequence coding: FSE state transitions and bit writer
- 11.9 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.4 ms decode Huff0 literals: literal table decode
- not a crate target: 29.6 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1872.0 ms, compress 300.4 ms.
- decode top 5 inputs: 9.7% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.9% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 65.7% of decode; Huff0 literals 3.6%; libc memcpy/memset 21.3%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.7% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.7% `__memmove_evex_unaligned_erms`
- 3.5% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.9% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.8% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`
- 1.6% `__memset_evex_unaligned_erms`

Source lines (share of this role):

- 18.6% `sequence.rs:592` - `*dst[at..]`
- 18.2% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.5% `sequence.rs:0` - inlined sequence loop
- 4.2% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.2% `bitstream.rs:0` - sequence bitstream look/read
- 3.0% `index.rs:544` - slice bounds/pointer work in chunk copy
- 3.0% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.6% `sequence.rs:530` - `+ ((state_val >> of_bits) & ((1usize << ml_bits).wrapping_sub(1)));`

Inner-loop budget from attributed lines: chunk copies 23.6%, bitstream 9.7%, FSE/state 14.5%, Vec/alloc 4.2%; libc memcpy/memset 19.7% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 20.6%, nanocode_zstd::sequence::write_chunk::<32: usize> 15.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 5.1%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.1%, nanocode_zstd::sequence::ensure_decode_output_room 2.1%, nanocode_zstd::sequence::copy_match 1.6%.

Sample objects: nzstd.abi3.so 75.8%, libc.so.6 21.6%, python3.13 2.5%.

## compress

Ranked: match search in `Matcher::block` is 62.5% of compress; sequence coding 21.4%; Huffman encode 5.0%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 62.5% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 21.4% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 5.0% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 3.0% `__memmove_evex_unaligned_erms`
- 1.4% `nanocode_zstd::encode::literals::write`
- 1.3% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.3% `matcher.rs:0` - inlined matcher loop
- 5.1% `matcher.rs:46` - `position as u64 | (word << 32)`
- 5.0% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.0% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.0% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.4% `index.rs:549` - shared core/alloc line
- 3.0% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.2% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 40.5%, FSE+bit-writer 7.9%, sequence coding 5.9%, literals 0.8%, Vec/alloc 8.1%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 53.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.7%, <nanocode_zstd::encode::huffman::Huffman>::encode 9.1%, __memmove_evex_unaligned_erms 5.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 67.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 21.7%, __memmove_evex_unaligned_erms 1.5%, <nanocode_zstd::encode::huffman::Huffman>::encode 0.8%.

Sample objects: nzstd.abi3.so 94.5%, libc.so.6 3.1%, python3.13 2.1%, libm.so.6 0.2%.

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