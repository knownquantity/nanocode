# zstd hotspots

Current `mob/main` @ `f3306ad`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 92.4 ms | 55.5% | 218 |
| compress | 73.8 ms | 44.4% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 166.4 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 26.0 ms cum 29.9%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.9 ms cum 53.9%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 20.1 ms cum 77.1%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 19.7 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 23.9 ms cum 32.2%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.2 ms cum 55.4%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.7 ms cum 77.8%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.4 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 40.3 ms over 2, level 1 33.9 ms over 2.
Decode by drain: take each push 60.9 ms over 106, read each push 26.0 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 86.9 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 56.9 ms over 3, session2 17.2 ms over 1.

## targets, ranked by estimated gate ms

- 49.1 ms compress match search: Matcher::block 66.5% of compress; level 1 58.5%, level 3 69.7%
- 19.4 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 15.0 ms decode FSE/state: table reads and sequence state updates
- 14.7 ms compress sequence coding: FSE state transitions and bit writer
- 8.1 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.3 ms decode Huff0 literals: literal table decode
- not a crate target: 22.5 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1818.6 ms, compress 297.6 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 59.8%, __memmove_evex_unaligned_erms 14.4%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.4%, __memset_evex_unaligned_erms 2.5%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.8%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.8%, __memmove_evex_unaligned_erms 3.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.5%
- decode top 5 inputs: 9.6% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.9% cumulative (gate sample is more concentrated).
- compress files: pages.txt 37%, session.jsonl 29%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 63.4% of decode; Huff0 literals 4.7%; libc memcpy/memset 21.9%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 63.4% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.9% `__memmove_evex_unaligned_erms`
- 4.5% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.9% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.9% `__memset_evex_unaligned_erms`
- 1.5% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.9% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 18.5% `sequence.rs:665` - `*dst[at..]`
- 7.4% `sequence.rs:0` - inlined sequence loop
- 3.7% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.8% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.5% `bitstream.rs:0` - sequence bitstream look/read
- 2.3% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 1.8% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 21.0%, bitstream 8.7%, FSE/state 16.2%, Vec/alloc 3.5%; libc memcpy/memset 20.7% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 24.4%, nanocode_zstd::sequence::write_chunk::<32: usize> 19.2%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.8%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 2.3%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.0%, <usize>::wrapping_sub 1.5%.

Sample objects: nzstd.abi3.so 75.7%, libc.so.6 22.1%, python3.13 2.1%.

## compress

Ranked: match search in `Matcher::block` is 66.5% of compress; sequence coding 20.0%; Huffman encode 3.0%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.5% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.0% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.0% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.7% `__memmove_evex_unaligned_erms`
- 1.2% `nanocode_zstd::encode::literals::write`
- 1.0% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 6.0% `matcher.rs:0` - inlined matcher loop
- 4.7% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.7% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.5% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.0% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 2.9% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.6% `index.rs:549` - shared core/alloc line
- 2.5% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`

Attributed budget: matcher 46.1%, FSE+bit-writer 8.3%, sequence coding 4.7%, literals 0.8%, Vec/alloc 7.1%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.7%, nanocode_zstd::encode::matcher::fast 7.9%, nanocode_zstd::encode::matcher::entry 4.9%, <usize>::wrapping_sub 3.6%, <core::ops::range::RangeFrom<usize> as core::slice::i... 3.3%, nanocode_zstd::encode::matcher::compact_entry 3.3%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 58.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.9%, __memmove_evex_unaligned_erms 5.5%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.3%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 17.8%, nanocode_zstd::encode::matcher::entry 10.9%, nanocode_zstd::encode::matcher::read64 5.8%, nanocode_zstd::encode::matcher::common8 5.2%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.7%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.8%, <alloc::vec::Vec<u8>>::reserve 1.2%, __memmove_evex_unaligned_erms 1.2%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 27.0%, <core::ops::range::RangeFrom<usize> as core::slic... 9.0%, nanocode_zstd::encode::matcher::common 6.3%, nanocode_zstd::encode::matcher::compact_entry 5.8%.

Sample objects: nzstd.abi3.so 94.3%, libc.so.6 3.5%, python3.13 2.1%.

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