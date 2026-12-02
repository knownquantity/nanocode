# zstd hotspots

Current `mob/main` @ `c4f7387`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 97.0 ms | 56.5% | 218 |
| compress | 74.4 ms | 43.4% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 171.6 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 25.1 ms cum 29.6%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.4 ms cum 53.6%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 19.9 ms cum 77.0%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 19.2 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 23.5 ms cum 31.5%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.9 ms cum 55.6%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 17.3 ms cum 78.8%: `session.jsonl` 0..4000000, level 1, dict none
- compress 15.8 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 39.3 ms over 2, level 1 35.2 ms over 2.
Decode by drain: take each push 59.6 ms over 106, read each push 25.1 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 84.8 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 56.6 ms over 3, session2 17.9 ms over 1.

## targets, ranked by estimated gate ms

- 47.9 ms compress match search: Matcher::block 64.4% of compress; level 1 55.6%, level 3 67.8%
- 20.4 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 15.7 ms compress sequence coding: FSE state transitions and bit writer
- 15.3 ms decode FSE/state: table reads and sequence state updates
- 8.5 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.7 ms decode Huff0 literals: literal table decode
- not a crate target: 25.5 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1723.8 ms, compress 284.4 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 59.8%, __memmove_evex_unaligned_erms 13.8%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.2%, __memset_evex_unaligned_erms 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.2%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.4%, __memmove_evex_unaligned_erms 2.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.5%
- decode top 5 inputs: 10.2% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 32.0% cumulative (gate sample is more concentrated).
- compress files: pages.txt 34%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 60.6% of decode; Huff0 literals 4.8%; libc memcpy/memset 23.8%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 60.6% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 21.0% `__memmove_evex_unaligned_erms`
- 4.5% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 4.1% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.8% `__memset_evex_unaligned_erms`
- 1.5% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.7% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 18.7% `sequence.rs:665` - `*dst[at..]`
- 6.2% `sequence.rs:0` - inlined sequence loop
- 3.8% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.0% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.6% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.6% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line
- 2.1% `bitstream.rs:0` - sequence bitstream look/read

Inner-loop budget from attributed lines: chunk copies 21.0%, bitstream 8.7%, FSE/state 15.8%, Vec/alloc 3.3%; libc memcpy/memset 22.3% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 29.6%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.8%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.4%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.9%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.9%, nanocode_zstd::sequence::copy_literals 1.6%.

Sample objects: nzstd.abi3.so 73.7%, libc.so.6 24.0%, python3.13 2.2%.

## compress

Ranked: match search in `Matcher::block` is 64.4% of compress; sequence coding 21.2%; Huffman encode 2.6%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 64.4% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 21.2% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.4% `__memmove_evex_unaligned_erms`
- 2.6% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.8% `<alloc::vec::Vec<u8>>::reserve`
- 1.1% `<alloc::vec::Vec<u8>>::truncate`

Source lines (share of this role):

- 5.8% `matcher.rs:0` - inlined matcher loop
- 5.5% `matcher.rs:46` - `position as u64 | (word << 32)`
- 5.5% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.7% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.0% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.8% `index.rs:549` - shared core/alloc line
- 2.1% `mod.rs:1966` - Vec append

Attributed budget: matcher 43.7%, FSE+bit-writer 5.6%, sequence coding 4.6%, literals 0.7%, Vec/alloc 8.6%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 14.2%, nanocode_zstd::encode::matcher::fast 8.8%, <core::ops::range::RangeFrom<usize> as core::slice::i... 6.6%, nanocode_zstd::encode::matcher::entry 5.2%, nanocode_zstd::encode::matcher::common 3.0%, nanocode_zstd::encode::matcher::read64 2.7%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 55.6%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.2%, <nanocode_zstd::encode::huffman::Huffman>::encode 6.2%, __memmove_evex_unaligned_erms 6.1%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 14.4%, nanocode_zstd::encode::matcher::entry 11.4%, <usize>::wrapping_sub 7.8%, <core::ops::range::RangeFrom<usize> as core::slic... 3.6%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 67.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 21.4%, __memmove_evex_unaligned_erms 1.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 1.0%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 28.6%, <core::ops::range::RangeFrom<usize> as core::slic... 6.9%, nanocode_zstd::encode::matcher::common 6.9%, nanocode_zstd::encode::matcher::compact_entry 4.4%.

Sample objects: nzstd.abi3.so 93.8%, libc.so.6 3.8%, python3.13 2.2%.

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