# zstd hotspots

Current `mob/main` @ `b3c4263`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 92.5 ms | 56.2% | 218 |
| compress | 72.0 ms | 43.7% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 164.7 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 28.6 ms cum 32.3%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.8 ms cum 55.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 19.5 ms cum 77.8%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 19.4 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 23.0 ms cum 32.2%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.0 ms cum 56.0%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.5 ms cum 79.1%: `session.jsonl` 0..4000000, level 1, dict none
- compress 14.9 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 37.9 ms over 2, level 1 33.5 ms over 2.
Decode by drain: take each push 59.8 ms over 106, read each push 28.6 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 88.4 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 54.4 ms over 3, session2 17.0 ms over 1.

## targets, ranked by estimated gate ms

- 47.6 ms compress match search: Matcher::block 66.0% of compress; level 1 58.2%, level 3 70.8%
- 20.3 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 18.6 ms decode FSE/state: table reads and sequence state updates
- 14.7 ms compress sequence coding: FSE state transitions and bit writer
- 7.7 ms decode bitstream: look_bits_fast/reload and bit reads
- 3.6 ms decode Huff0 literals: literal table decode
- not a crate target: 21.7 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1660.4 ms, compress 266.1 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.4%, __memmove_evex_unaligned_erms 12.4%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.9%, __memset_evex_unaligned_erms 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 63.7%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.0%, __memmove_evex_unaligned_erms 2.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.6%
- decode top 5 inputs: 9.7% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.9% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 31%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.3% of decode; Huff0 literals 3.8%; libc memcpy/memset 20.6%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.3% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.7% `__memmove_evex_unaligned_erms`
- 4.6% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.4% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.9% `__memset_evex_unaligned_erms`
- 1.6% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.9% `sequence.rs:665` - `*dst[at..]`
- 17.7% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 7.0% `sequence.rs:0` - inlined sequence loop
- 3.9% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.7% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.0% `sequence.rs:522` - `&& literal_length == 0`
- 1.8% `mod.rs:330` - Vec/allocator internals
- 1.8% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 21.9%, bitstream 8.3%, FSE/state 20.1%, Vec/alloc 3.1%; libc memcpy/memset 19.5% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 27.2%, nanocode_zstd::sequence::write_chunk::<32: usize> 18.9%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.2%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.9%, <usize>::wrapping_sub 1.4%.

Sample objects: nzstd.abi3.so 76.5%, libc.so.6 20.9%, python3.13 2.6%.

## compress

Ranked: match search in `Matcher::block` is 66.0% of compress; sequence coding 20.4%; Huffman encode 3.0%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.0% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.4% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.1% `__memmove_evex_unaligned_erms`
- 3.0% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.8% `nanocode_zstd::encode::literals::write`
- 0.9% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.9% `matcher.rs:0` - inlined matcher loop
- 5.5% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.5% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.3% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.0% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 3.0% `index.rs:549` - shared core/alloc line
- 2.9% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.5% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`

Attributed budget: matcher 44.3%, FSE+bit-writer 8.8%, sequence coding 4.5%, literals 1.2%, Vec/alloc 4.8%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.4%, nanocode_zstd::encode::matcher::fast 7.8%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.4%, nanocode_zstd::encode::matcher::entry 4.6%, <usize>::wrapping_sub 3.8%, nanocode_zstd::encode::matcher::common 3.2%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 58.2%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.3%, __memmove_evex_unaligned_erms 5.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.9%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 12.3%, nanocode_zstd::encode::matcher::entry 10.8%, nanocode_zstd::encode::matcher::read64 7.2%, <core::ops::range::RangeFrom<usize> as core::slic... 4.6%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 70.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.0%, __memmove_evex_unaligned_erms 1.5%, <alloc::vec::Vec<u8>>::reserve 1.1%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 22.8%, nanocode_zstd::encode::matcher::common 8.1%, nanocode_zstd::encode::matcher::compact_entry 6.1%, <core::ops::range::RangeFrom<usize> as core::slic... 3.5%.

Sample objects: nzstd.abi3.so 94.2%, libc.so.6 3.6%, python3.13 2.2%.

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