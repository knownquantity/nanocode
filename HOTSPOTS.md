# zstd hotspots

Current `mob/main` @ `78e39ee`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 124.4 ms | 61.1% | 218 |
| compress | 79.0 ms | 38.8% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 203.7 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 36.7 ms cum 32.4%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 30.4 ms cum 59.3%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.3 ms cum 79.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 22.5 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 25.1 ms cum 31.8%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.9 ms cum 55.7%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.3 ms cum 78.9%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.6 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 41.7 ms over 2, level 1 37.2 ms over 2.
Decode by drain: take each push 90.6 ms over 106, read each push 22.6 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 113.1 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 60.0 ms over 3, session2 18.9 ms over 1.

## targets, ranked by estimated gate ms

- 49.8 ms compress match search: Matcher::block 63.1% of compress; level 1 54.0%, level 3 71.4%
- 26.6 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 18.7 ms decode FSE/state: table reads and sequence state updates
- 16.7 ms compress sequence coding: FSE state transitions and bit writer
- 13.5 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.5 ms decode Huff0 literals: literal table decode
- not a crate target: 30.6 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1839.0 ms, compress 285.2 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 62.1%, __memmove_evex_unaligned_erms 13.3%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.3%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 61.2%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.6%, __memmove_evex_unaligned_erms 3.0%
- decode top 5 inputs: 9.4% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.9% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.3% of decode; Huff0 literals 3.6%; libc memcpy/memset 21.9%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.3% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 20.0% `__memmove_evex_unaligned_erms`
- 3.5% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.3% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.0% `__memset_evex_unaligned_erms`
- 1.7% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.6% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.1% `sequence.rs:592` - `*dst[at..]`
- 6.5% `sequence.rs:0` - inlined sequence loop
- 4.0% `bitstream.rs:0` - sequence bitstream look/read
- 4.0% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.9% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.7% `index.rs:544` - slice bounds/pointer work in chunk copy
- 1.8% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 21.4%, bitstream 10.8%, FSE/state 15.0%, Vec/alloc 4.5%; libc memcpy/memset 20.4% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 23.4%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 4.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 3.1%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 2.5%, nanocode_zstd::sequence::copy_literals 1.8%.

Sample objects: nzstd.abi3.so 75.4%, libc.so.6 22.2%, python3.13 2.2%.

## compress

Ranked: match search in `Matcher::block` is 63.1% of compress; sequence coding 21.1%; Huffman encode 4.4%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.1% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 21.1% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.4% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.9% `__memmove_evex_unaligned_erms`
- 1.5% `nanocode_zstd::encode::literals::write`
- 1.3% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.8% `matcher.rs:0` - inlined matcher loop
- 5.3% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.5% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.4% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.1% `index.rs:549` - shared core/alloc line
- 2.5% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`
- 2.3% `matcher.rs:76` - `if difference != 0 {`

Attributed budget: matcher 43.0%, FSE+bit-writer 8.6%, sequence coding 4.9%, literals 0.9%, Vec/alloc 8.2%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.1%, nanocode_zstd::encode::matcher::fast 9.5%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.0%, nanocode_zstd::encode::matcher::entry 4.7%, nanocode_zstd::encode::matcher::common 3.2%, nanocode_zstd::encode::matcher::compact_entry 2.4%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 9.0%, __memmove_evex_unaligned_erms 4.6%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 17.0%, nanocode_zstd::encode::matcher::entry 6.6%, nanocode_zstd::encode::matcher::common8 3.9%, <usize>::wrapping_sub 3.3%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 71.4%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 1.4%, <alloc::vec::Vec<u8>>::reserve 0.9%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 32.2%, nanocode_zstd::encode::matcher::common 8.3%, <core::ops::range::RangeFrom<usize> as core::slic... 7.6%, nanocode_zstd::encode::matcher::compact_entry 4.7%.

Sample objects: nzstd.abi3.so 94.3%, libc.so.6 3.4%, python3.13 2.2%.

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