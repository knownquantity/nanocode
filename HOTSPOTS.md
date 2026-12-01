# zstd hotspots

Current `mob/main` @ `71b7e79`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 123.7 ms | 61.3% | 218 |
| compress | 78.0 ms | 38.7% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 201.8 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 35.1 ms cum 32.1%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 30.6 ms cum 60.1%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 22.0 ms cum 80.2%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 21.4 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 25.2 ms cum 32.2%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.5 ms cum 55.9%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.1 ms cum 79.2%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.3 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 41.5 ms over 2, level 1 36.6 ms over 2.
Decode by drain: take each push 87.8 ms over 106, read each push 21.4 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 109.3 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 59.6 ms over 3, session2 18.5 ms over 1.

## targets, ranked by estimated gate ms

- 49.7 ms compress match search: Matcher::block 63.7% of compress; level 1 54.0%, level 3 66.6%
- 28.9 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 21.1 ms decode FSE/state: table reads and sequence state updates
- 16.1 ms compress sequence coding: FSE state transitions and bit writer
- 13.1 ms decode bitstream: look_bits_fast/reload and bit reads
- 6.0 ms decode Huff0 literals: literal table decode
- not a crate target: 30.0 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1824.1 ms, compress 313.4 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 62.6%, __memmove_evex_unaligned_erms 13.0%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.5%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 60.2%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.2%, __memmove_evex_unaligned_erms 3.4%
- decode top 5 inputs: 9.3% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.3% cumulative (gate sample is more concentrated).
- compress files: pages.txt 36%, session.jsonl 31%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.2% of decode; Huff0 literals 4.8%; libc memcpy/memset 21.6%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.2% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.6% `__memmove_evex_unaligned_erms`
- 3.8% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 3.3% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.0% `__memset_evex_unaligned_erms`
- 1.9% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.9% `sequence.rs:592` - `*dst[at..]`
- 18.6% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 4.8% `sequence.rs:0` - inlined sequence loop
- 3.6% `bitstream.rs:0` - sequence bitstream look/read
- 3.6% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.9% `index.rs:544` - slice bounds/pointer work in chunk copy
- 1.8% `sequence.rs:422` - `if offset_code + match_extra_bits + literal_extra_bits >= 31 {`

Inner-loop budget from attributed lines: chunk copies 23.4%, bitstream 10.6%, FSE/state 17.0%, Vec/alloc 4.3%; libc memcpy/memset 20.4% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 22.2%, nanocode_zstd::sequence::write_chunk::<32: usize> 16.2%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.9%, <usize>::wrapping_sub 1.9%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 1.9%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.4%.

Sample objects: nzstd.abi3.so 75.7%, libc.so.6 21.8%, python3.13 2.3%.

## compress

Ranked: match search in `Matcher::block` is 63.7% of compress; sequence coding 20.7%; Huffman encode 4.5%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.7% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.7% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.5% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.9% `__memmove_evex_unaligned_erms`
- 1.3% `nanocode_zstd::encode::literals::write`
- 1.1% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 6.1% `matcher.rs:0` - inlined matcher loop
- 4.7% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.5% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.3% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.2% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.1% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.6% `mod.rs:1966` - Vec append
- 2.3% `index.rs:549` - shared core/alloc line

Attributed budget: matcher 41.6%, FSE+bit-writer 7.2%, sequence coding 3.9%, literals 1.0%, Vec/alloc 6.6%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.9%, <core::ops::range::RangeFrom<usize> as core::slice::i... 7.5%, nanocode_zstd::encode::matcher::fast 7.5%, nanocode_zstd::encode::matcher::entry 4.0%, nanocode_zstd::encode::matcher::common8 3.1%, <usize>::wrapping_sub 2.3%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.0%, <nanocode_zstd::encode::huffman::Huffman>::encode 9.9%, __memmove_evex_unaligned_erms 4.8%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 15.7%, nanocode_zstd::encode::matcher::entry 8.1%, nanocode_zstd::encode::matcher::read64 7.6%, nanocode_zstd::encode::matcher::common8 3.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 66.6%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 22.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 1.5%, __memmove_evex_unaligned_erms 1.4%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 28.6%, nanocode_zstd::encode::matcher::common 8.9%, <core::ops::range::RangeFrom<usize> as core::slic... 4.9%, nanocode_zstd::encode::matcher::compact_position 3.5%.

Sample objects: nzstd.abi3.so 94.2%, libc.so.6 3.4%, python3.13 2.1%, libm.so.6 0.2%.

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