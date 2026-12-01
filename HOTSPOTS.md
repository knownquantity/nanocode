# zstd hotspots

Current `mob/main` @ `e4ebfc1`, gate timing sample (`inputs[::8]`, 492 inputs), best of 15 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 141.1 ms | 62.1% | 218 |
| compress | 85.9 ms | 37.8% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 227.2 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 38.0 ms cum 28.3%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 36.9 ms cum 55.8%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 35.9 ms cum 82.5%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 23.2 ms cum 99.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- compress 27.4 ms cum 32.1%: `session.jsonl` 0..4000000, level 3, dict none
- compress 20.5 ms cum 56.2%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 19.9 ms cum 79.5%: `session.jsonl` 0..4000000, level 1, dict none
- compress 17.4 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 44.8 ms over 2, level 1 40.4 ms over 2.
Decode by drain: take each push 98.2 ms over 106, read each push 35.9 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 134.1 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 64.7 ms over 3, session2 20.5 ms over 1.

## targets, ranked by estimated gate ms

- 52.7 ms compress match search: Matcher::block 61.4% of compress; level 1 53.6%, level 3 65.6%
- 29.8 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 22.1 ms decode FSE/state: table reads and sequence state updates
- 18.2 ms compress sequence coding: FSE state transitions and bit writer
- 14.8 ms decode bitstream: look_bits_fast/reload and bit reads
- 5.9 ms decode Huff0 literals: literal table decode
- not a crate target: 34.9 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 1 round: decode 2128.7 ms, compress 370.2 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 62.6%, __memmove_evex_unaligned_erms 13.8%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.5%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.0%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 58.7%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.8%, __memmove_evex_unaligned_erms 2.8%
- decode top 5 inputs: 9.4% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.0% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.2% of decode; Huff0 literals 4.2%; libc memcpy/memset 22.0%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.2% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 20.4% `__memmove_evex_unaligned_erms`
- 3.6% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.2% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.6% `__memset_evex_unaligned_erms`
- 1.4% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.3% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.2% `sequence.rs:592` - `*dst[at..]`
- 5.7% `sequence.rs:0` - inlined sequence loop
- 4.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.9% `bitstream.rs:0` - sequence bitstream look/read
- 2.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.9% `index.rs:544` - slice bounds/pointer work in chunk copy
- 1.8% `mod.rs:0` - Vec/allocator internals

Inner-loop budget from attributed lines: chunk copies 21.1%, bitstream 10.5%, FSE/state 15.6%, Vec/alloc 5.7%; libc memcpy/memset 20.7% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 22.7%, nanocode_zstd::sequence::write_chunk::<32: usize> 17.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.7%, nanocode_zstd::sequence::copy_match 1.8%, <usize>::wrapping_sub 1.8%.

Sample objects: nzstd.abi3.so 75.2%, libc.so.6 22.3%, python3.13 2.4%.

## compress

Ranked: match search in `Matcher::block` is 61.4% of compress; sequence coding 21.2%; Huffman encode 3.7%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 61.4% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 21.2% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.8% `__memmove_evex_unaligned_erms`
- 3.7% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.8% `<nanocode_zstd::encode::bits::BitWriter>::push`
- 1.1% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.3% `matcher.rs:0` - inlined matcher loop
- 4.5% `matcher.rs:477` - `let short_slot = hash(word, bytes, short_log) & short_mask;`
- 4.2% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.0% `matcher.rs:71` - `if difference != 0 {`
- 3.8% `matcher.rs:41` - `position as u64 | ((word as u32 as u64) << 32)`
- 3.7% `matcher.rs:500` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.2% `fse.rs:357` - FSE encoder state transition
- 3.1% `matcher.rs:36` - `((word << (64 - 8 * bytes)).wrapping_mul(HASH_MULTIPLIER) >> (64 - lo...`

Attributed budget: matcher 40.8%, FSE+bit-writer 7.6%, sequence coding 4.2%, literals 0.8%, Vec/alloc 8.5%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.9%, nanocode_zstd::encode::matcher::fast 7.1%, nanocode_zstd::encode::matcher::common 6.4%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.5%, nanocode_zstd::encode::matcher::entry 3.9%, <usize>::wrapping_sub 2.5%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 53.6%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 6.9%, __memmove_evex_unaligned_erms 6.5%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 22.5%, nanocode_zstd::encode::matcher::entry 7.2%, nanocode_zstd::encode::matcher::common 5.9%, <usize>::wrapping_sub 4.0%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 65.6%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.9%, __memmove_evex_unaligned_erms 2.0%, <nanocode_zstd::encode::bits::BitWriter>::push 1.5%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 29.8%, <core::ops::range::RangeFrom<usize> as core::slic... 6.1%, nanocode_zstd::encode::matcher::common 4.0%, nanocode_zstd::encode::matcher::hash 3.5%.

Sample objects: nzstd.abi3.so 93.8%, libc.so.6 4.0%, python3.13 2.0%.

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