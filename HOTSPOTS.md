# zstd hotspots

Current `mob/main` @ `f7f34bc`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 90.6 ms | 54.7% | 218 |
| compress | 75.0 ms | 45.2% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 165.8 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 25.5 ms cum 29.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.4 ms cum 53.7%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 19.9 ms cum 77.0%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 19.3 ms cum 99.6%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 23.7 ms cum 32.2%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.3 ms cum 55.7%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.9 ms cum 78.7%: `session.jsonl` 0..4000000, level 1, dict none
- compress 15.7 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 39.4 ms over 2, level 1 34.2 ms over 2.
Decode by drain: take each push 59.8 ms over 106, read each push 25.5 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 85.2 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 56.3 ms over 3, session2 17.3 ms over 1.

## targets, ranked by estimated gate ms

- 49.0 ms compress match search: Matcher::block 65.4% of compress; level 1 55.7%, level 3 67.7%
- 19.1 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 17.2 ms decode FSE/state: table reads and sequence state updates
- 15.0 ms compress sequence coding: FSE state transitions and bit writer
- 8.0 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.0 ms decode Huff0 literals: literal table decode
- not a crate target: 20.9 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1590.5 ms, compress 271.2 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.8%, __memmove_evex_unaligned_erms 12.5%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.0%, __memset_evex_unaligned_erms 2.4%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.0%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.5%, __memmove_evex_unaligned_erms 2.5%
- decode top 5 inputs: 9.4% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.6% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 63.5% of decode; Huff0 literals 4.4%; libc memcpy/memset 20.4%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 63.5% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.9% `__memmove_evex_unaligned_erms`
- 4.2% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.6% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.9% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`
- 1.5% `__memset_evex_unaligned_erms`

Source lines (share of this role):

- 17.8% `sequence.rs:665` - `*dst[at..]`
- 17.6% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.2% `sequence.rs:0` - inlined sequence loop
- 3.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.5% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.2% `bitstream.rs:0` - sequence bitstream look/read
- 1.7% `sequence.rs:536` - `if literal_end > literals_len {`

Inner-loop budget from attributed lines: chunk copies 21.1%, bitstream 8.8%, FSE/state 19.0%, Vec/alloc 3.1%; libc memcpy/memset 19.0% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 26.8%, nanocode_zstd::sequence::write_chunk::<32: usize> 16.4%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 2.4%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.9%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.9%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 1.9%.

Sample objects: nzstd.abi3.so 77.0%, libc.so.6 20.6%, python3.13 2.4%.

## compress

Ranked: match search in `Matcher::block` is 65.4% of compress; sequence coding 20.0%; Huffman encode 3.5%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 65.4% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.0% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.5% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 3.2% `__memmove_evex_unaligned_erms`
- 1.4% `<alloc::vec::Vec<u8>>::reserve`
- 1.2% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.9% `matcher.rs:0` - inlined matcher loop
- 4.8% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.7% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.4% `matcher.rs:46` - `position as u64 | (word << 32)`
- 3.8% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 2.9% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.8% `index.rs:549` - shared core/alloc line
- 2.5% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`

Attributed budget: matcher 44.9%, FSE+bit-writer 6.8%, sequence coding 3.2%, literals 0.8%, Vec/alloc 7.5%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 17.4%, nanocode_zstd::encode::matcher::fast 8.9%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.8%, nanocode_zstd::encode::matcher::common 4.0%, nanocode_zstd::encode::matcher::entry 4.0%, <usize>::wrapping_sub 2.8%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 55.7%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.7%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.1%, __memmove_evex_unaligned_erms 4.1%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 20.7%, nanocode_zstd::encode::matcher::read64 7.9%, nanocode_zstd::encode::matcher::entry 7.4%, <usize>::wrapping_sub 3.5%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 67.7%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 21.6%, __memmove_evex_unaligned_erms 1.5%, <alloc::vec::Vec<u8>>::reserve 0.9%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 30.5%, <core::ops::range::RangeFrom<usize> as core::slic... 6.5%, nanocode_zstd::encode::matcher::common 6.0%, nanocode_zstd::encode::matcher::compact_entry 3.5%.

Sample objects: nzstd.abi3.so 94.1%, libc.so.6 3.4%, python3.13 2.4%.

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