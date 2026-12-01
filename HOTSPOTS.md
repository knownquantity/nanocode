# zstd hotspots

Current `mob/main` @ `d1b6fc5`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 123.6 ms | 61.3% | 218 |
| compress | 77.8 ms | 38.6% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 201.6 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 38.0 ms cum 33.5%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 30.4 ms cum 60.4%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.0 ms cum 80.7%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 21.7 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 24.7 ms cum 31.7%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.8 ms cum 55.9%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.1 ms cum 79.1%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.3 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 41.0 ms over 2, level 1 36.9 ms over 2.
Decode by drain: take each push 91.5 ms over 106, read each push 21.7 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 113.2 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 59.1 ms over 3, session2 18.8 ms over 1.

## targets, ranked by estimated gate ms

- 49.4 ms compress match search: Matcher::block 63.5% of compress; level 1 53.8%, level 3 67.8%
- 26.7 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 20.1 ms decode FSE/state: table reads and sequence state updates
- 15.7 ms compress sequence coding: FSE state transitions and bit writer
- 13.8 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.6 ms decode Huff0 literals: literal table decode
- not a crate target: 29.3 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1817.4 ms, compress 282.1 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.4%, __memmove_evex_unaligned_erms 14.6%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.2%, __memset_evex_unaligned_erms 2.5%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 60.3%, <nanocode_zstd::encode::sequences::SequenceCoder>... 19.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.6%, __memmove_evex_unaligned_erms 2.8%
- decode top 5 inputs: 10.4% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 32.8% cumulative (gate sample is more concentrated).
- compress files: pages.txt 34%, session.jsonl 29%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 65.3% of decode; Huff0 literals 3.7%; libc memcpy/memset 21.1%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.3% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.8% `__memmove_evex_unaligned_erms`
- 3.9% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.1% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.2% `__memset_evex_unaligned_erms`
- 1.4% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 17.8% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.6% `sequence.rs:592` - `*dst[at..]`
- 6.3% `sequence.rs:0` - inlined sequence loop
- 4.3% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.7% `bitstream.rs:0` - sequence bitstream look/read
- 3.1% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.3% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.0% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 21.6%, bitstream 11.2%, FSE/state 16.3%, Vec/alloc 4.5%; libc memcpy/memset 19.8% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 24.7%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.4%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.8%, nanocode_zstd::sequence::copy_match 2.4%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.2%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 2.2%.

Sample objects: nzstd.abi3.so 76.3%, libc.so.6 21.4%, python3.13 2.3%.

## compress

Ranked: match search in `Matcher::block` is 63.5% of compress; sequence coding 20.1%; Huffman encode 4.6%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.5% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.1% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.6% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 3.0% `__memmove_evex_unaligned_erms`
- 1.9% `<alloc::vec::Vec<u8>>::reserve`
- 1.0% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.8% `matcher.rs:0` - inlined matcher loop
- 4.9% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.1% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.8% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 3.4% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.6% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`
- 2.4% `sequences.rs:189` - `counts[1][usize::from(offset)] += 1;`

Attributed budget: matcher 43.2%, FSE+bit-writer 6.8%, sequence coding 5.3%, literals 0.8%, Vec/alloc 7.2%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 14.5%, nanocode_zstd::encode::matcher::fast 6.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.7%, nanocode_zstd::encode::matcher::entry 4.0%, nanocode_zstd::encode::matcher::common8 2.4%, nanocode_zstd::encode::matcher::read64 2.4%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 53.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 9.4%, __memmove_evex_unaligned_erms 4.3%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 20.2%, nanocode_zstd::encode::matcher::entry 9.6%, nanocode_zstd::encode::matcher::common8 2.8%, nanocode_zstd::encode::matcher::read64 2.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 67.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.8%, __memmove_evex_unaligned_erms 1.4%, <alloc::vec::Vec<u8>>::reserve 1.2%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 26.9%, <core::ops::range::RangeFrom<usize> as core::slic... 7.2%, nanocode_zstd::encode::matcher::common 6.2%, nanocode_zstd::encode::matcher::compact_entry 3.9%.

Sample objects: nzstd.abi3.so 94.5%, libc.so.6 3.2%, python3.13 2.2%.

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