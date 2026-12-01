# zstd hotspots

Current `mob/main` @ `409eda7`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 123.8 ms | 60.8% | 218 |
| compress | 79.5 ms | 39.1% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 203.4 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 38.2 ms cum 31.9%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 32.8 ms cum 59.3%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 24.3 ms cum 79.6%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 24.1 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 25.8 ms cum 31.1%: `session.jsonl` 0..4000000, level 3, dict none
- compress 19.8 ms cum 54.9%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 19.6 ms cum 78.6%: `session.jsonl` 0..4000000, level 1, dict none
- compress 17.8 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 43.5 ms over 2, level 1 39.4 ms over 2.
Decode by drain: take each push 95.4 ms over 106, read each push 24.2 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 119.5 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 63.1 ms over 3, session2 19.8 ms over 1.

## targets, ranked by estimated gate ms

- 49.3 ms compress match search: Matcher::block 62.0% of compress; level 1 55.8%, level 3 66.0%
- 26.9 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 17.4 ms decode FSE/state: table reads and sequence state updates
- 16.6 ms compress sequence coding: FSE state transitions and bit writer
- 13.2 ms decode bitstream: look_bits_fast/reload and bit reads
- 5.6 ms decode Huff0 literals: literal table decode
- not a crate target: 31.9 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1868.6 ms, compress 288.6 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.8%, __memmove_evex_unaligned_erms 13.7%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.5%, __memset_evex_unaligned_erms 2.5%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 58.8%, <nanocode_zstd::encode::sequences::SequenceCoder>... 22.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.2%, __memmove_evex_unaligned_erms 2.8%
- decode top 5 inputs: 10.0% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 31.8% cumulative (gate sample is more concentrated).
- compress files: pages.txt 36%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 62.8% of decode; Huff0 literals 4.5%; libc memcpy/memset 23.3%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 62.8% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 20.6% `__memmove_evex_unaligned_erms`
- 3.8% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 3.4% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.7% `__memset_evex_unaligned_erms`
- 1.6% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.4% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.6% `sequence.rs:592` - `*dst[at..]`
- 5.7% `sequence.rs:0` - inlined sequence loop
- 4.1% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.9% `bitstream.rs:0` - sequence bitstream look/read
- 2.8% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.6% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line
- 2.5% `index.rs:544` - slice bounds/pointer work in chunk copy

Inner-loop budget from attributed lines: chunk copies 21.8%, bitstream 10.6%, FSE/state 14.1%, Vec/alloc 5.1%; libc memcpy/memset 22.0% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 24.4%, nanocode_zstd::sequence::write_chunk::<32: usize> 16.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 4.6%, nanocode_zstd::sequence::copy_match 1.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.4%.

Sample objects: nzstd.abi3.so 74.2%, libc.so.6 23.6%, python3.13 2.0%.

## compress

Ranked: match search in `Matcher::block` is 62.0% of compress; sequence coding 20.8%; Huffman encode 5.1%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 62.0% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.8% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 5.1% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 3.7% `__memmove_evex_unaligned_erms`
- 1.6% `<alloc::vec::Vec<u8>>::reserve`
- 1.3% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.7% `matcher.rs:0` - inlined matcher loop
- 5.5% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.8% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.5% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.3% `index.rs:549` - shared core/alloc line
- 2.6% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.4% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 41.5%, FSE+bit-writer 8.0%, sequence coding 4.5%, literals 1.0%, Vec/alloc 7.2%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 15.4%, nanocode_zstd::encode::matcher::entry 7.0%, nanocode_zstd::encode::matcher::fast 6.5%, <core::ops::range::RangeFrom<usize> as core::slice::i... 3.8%, nanocode_zstd::encode::matcher::common 3.5%, <usize>::wrapping_sub 3.2%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 55.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 8.5%, __memmove_evex_unaligned_erms 5.3%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 19.4%, nanocode_zstd::encode::matcher::read64 8.9%, nanocode_zstd::encode::matcher::entry 7.2%, nanocode_zstd::encode::matcher::hash_window 2.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 66.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 23.0%, <alloc::vec::Vec<u8>>::reserve 1.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 1.1%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 31.3%, <core::ops::range::RangeFrom<usize> as core::slic... 5.5%, nanocode_zstd::encode::matcher::compact_entry 5.5%, nanocode_zstd::encode::matcher::common 3.0%.

Sample objects: nzstd.abi3.so 93.7%, libc.so.6 4.0%, python3.13 2.1%.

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