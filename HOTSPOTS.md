# zstd hotspots

Current `mob/main` @ `d2843bc`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 121.1 ms | 60.3% | 218 |
| compress | 79.6 ms | 39.6% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 200.9 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 36.9 ms cum 31.6%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 33.8 ms cum 60.6%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.3 ms cum 80.6%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 22.4 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 25.0 ms cum 31.6%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.8 ms cum 55.4%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.1 ms cum 78.3%: `session.jsonl` 0..4000000, level 1, dict none
- compress 17.2 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 42.2 ms over 2, level 1 36.9 ms over 2.
Decode by drain: take each push 94.1 ms over 106, read each push 22.4 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 116.5 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 60.3 ms over 3, session2 18.8 ms over 1.

## targets, ranked by estimated gate ms

- 50.2 ms compress match search: Matcher::block 63.0% of compress; level 1 54.2%, level 3 69.9%
- 25.4 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 16.9 ms decode FSE/state: table reads and sequence state updates
- 16.3 ms compress sequence coding: FSE state transitions and bit writer
- 13.4 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.1 ms decode Huff0 literals: literal table decode
- not a crate target: 30.4 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1772.8 ms, compress 280.3 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.6%, __memmove_evex_unaligned_erms 13.6%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.5%, <nanocode_zstd::xxhash::Xxh64State>::update 2.2%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 60.3%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.7%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.1%, __memmove_evex_unaligned_erms 2.4%
- decode top 5 inputs: 10.3% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 35.8% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 32%, source.tar 16%.

## decode

Ranked: the inlined sequence loop is 62.9% of decode; Huff0 literals 3.4%; libc memcpy/memset 22.6%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 62.9% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 20.2% `__memmove_evex_unaligned_erms`
- 4.7% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.0% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.4% `__memset_evex_unaligned_erms`
- 1.7% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.2% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 16.4% `sequence.rs:592` - `*dst[at..]`
- 6.1% `sequence.rs:0` - inlined sequence loop
- 4.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 4.2% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.1% `bitstream.rs:0` - sequence bitstream look/read
- 2.6% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.3% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 21.0%, bitstream 11.1%, FSE/state 13.9%, Vec/alloc 4.1%; libc memcpy/memset 21.6% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 25.2%, nanocode_zstd::sequence::write_chunk::<32: usize> 17.0%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.9%, nanocode_zstd::sequence::copy_match 2.2%, nanocode_zstd::sequence::ensure_decode_output_room 1.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.5%.

Sample objects: nzstd.abi3.so 74.9%, libc.so.6 23.0%, python3.13 2.1%.

## compress

Ranked: match search in `Matcher::block` is 63.0% of compress; sequence coding 20.5%; Huffman encode 5.0%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.0% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.5% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 5.0% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 3.0% `__memmove_evex_unaligned_erms`
- 1.8% `<alloc::vec::Vec<u8>>::reserve`
- 1.3% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.1% `matcher.rs:0` - inlined matcher loop
- 4.4% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.2% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.2% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.2% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 2.9% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.8% `index.rs:549` - shared core/alloc line
- 2.7% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`

Attributed budget: matcher 41.7%, FSE+bit-writer 8.2%, sequence coding 3.6%, literals 0.9%, Vec/alloc 7.1%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 17.1%, nanocode_zstd::encode::matcher::fast 9.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 4.8%, nanocode_zstd::encode::matcher::entry 4.3%, <nanocode_zstd::encode::matcher::Emitter>::offset_base 3.3%, nanocode_zstd::encode::matcher::common 3.0%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.2%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 8.9%, __memmove_evex_unaligned_erms 5.4%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 15.8%, nanocode_zstd::encode::matcher::entry 11.4%, nanocode_zstd::encode::matcher::common8 3.5%, <nanocode_zstd::encode::matcher::Emitter>::offset... 3.5%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.9%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.0%, <alloc::vec::Vec<u8>>::reserve 1.2%, __memmove_evex_unaligned_erms 1.1%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 22.6%, <core::ops::range::RangeFrom<usize> as core::slic... 7.3%, nanocode_zstd::encode::matcher::common 7.3%, nanocode_zstd::encode::matcher::compact_position 2.9%.

Sample objects: nzstd.abi3.so 94.2%, libc.so.6 3.4%, python3.13 2.2%, libm.so.6 0.2%.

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