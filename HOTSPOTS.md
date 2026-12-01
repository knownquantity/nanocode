# zstd hotspots

Current `mob/main` @ `89752f4`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 122.8 ms | 61.2% | 218 |
| compress | 77.7 ms | 38.7% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 200.7 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 34.8 ms cum 31.9%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 30.0 ms cum 59.4%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 22.2 ms cum 79.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 21.8 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 24.2 ms cum 31.4%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.6 ms cum 55.5%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 17.9 ms cum 78.7%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.4 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 40.6 ms over 2, level 1 36.5 ms over 2.
Decode by drain: take each push 87.1 ms over 106, read each push 21.8 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 108.8 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 58.5 ms over 3, session2 18.6 ms over 1.

## targets, ranked by estimated gate ms

- 49.1 ms compress match search: Matcher::block 63.2% of compress; level 1 54.1%, level 3 68.4%
- 25.9 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 21.3 ms decode FSE/state: table reads and sequence state updates
- 15.6 ms compress sequence coding: FSE state transitions and bit writer
- 15.1 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.9 ms decode Huff0 literals: literal table decode
- not a crate target: 31.5 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1760.2 ms, compress 315.4 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.2%, __memmove_evex_unaligned_erms 14.2%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.2%, __memset_evex_unaligned_erms 2.4%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 59.2%, <nanocode_zstd::encode::sequences::SequenceCoder>... 22.5%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.9%, __memmove_evex_unaligned_erms 3.5%
- decode top 5 inputs: 9.8% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.3% cumulative (gate sample is more concentrated).
- compress files: pages.txt 36%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.0% of decode; Huff0 literals 4.0%; libc memcpy/memset 23.3%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.0% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 20.9% `__memmove_evex_unaligned_erms`
- 3.5% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.2% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.4% `__memset_evex_unaligned_erms`
- 1.1% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.6% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.1% `sequence.rs:649` - `*dst[at..]`
- 6.5% `sequence.rs:0` - inlined sequence loop
- 4.5% `bitstream.rs:0` - sequence bitstream look/read
- 3.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.9% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.5% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.5% `sequence.rs:488` - `off_raw = of_entries[next_off_index];`

Inner-loop budget from attributed lines: chunk copies 21.1%, bitstream 12.3%, FSE/state 17.3%, Vec/alloc 2.1%; libc memcpy/memset 21.8% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 23.5%, nanocode_zstd::sequence::write_chunk::<32: usize> 15.7%, nanocode_zstd::sequence::copy_match 2.3%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 2.0%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.0%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.8%.

Sample objects: nzstd.abi3.so 74.3%, libc.so.6 23.5%, python3.13 2.1%.

## compress

Ranked: match search in `Matcher::block` is 63.2% of compress; sequence coding 20.1%; Huffman encode 4.7%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.2% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.1% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.7% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.8% `__memmove_evex_unaligned_erms`
- 1.5% `<alloc::vec::Vec<u8>>::reserve`
- 1.3% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.3% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 5.3% `matcher.rs:0` - inlined matcher loop
- 4.6% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.1% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.9% `matcher.rs:46` - `position as u64 | (word << 32)`
- 2.8% `index.rs:549` - shared core/alloc line
- 2.8% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`
- 2.3% `index.rs:544` - slice bounds/pointer work in chunk copy

Attributed budget: matcher 43.5%, FSE+bit-writer 7.7%, sequence coding 4.0%, literals 0.9%, Vec/alloc 7.5%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 18.4%, nanocode_zstd::encode::matcher::fast 8.0%, <core::ops::range::RangeFrom<usize> as core::slice::i... 4.5%, nanocode_zstd::encode::matcher::entry 4.5%, nanocode_zstd::encode::matcher::compact_entry 3.5%, nanocode_zstd::encode::matcher::read64 3.3%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.1%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 10.0%, __memmove_evex_unaligned_erms 4.0%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 16.8%, nanocode_zstd::encode::matcher::entry 9.2%, nanocode_zstd::encode::matcher::common8 5.2%, nanocode_zstd::encode::matcher::read64 5.2%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 68.4%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 22.4%, __memmove_evex_unaligned_erms 1.0%, <alloc::vec::Vec<u8>>::reserve 0.9%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 23.2%, <core::ops::range::RangeFrom<usize> as core::slic... 8.7%, nanocode_zstd::encode::matcher::compact_entry 6.8%, nanocode_zstd::encode::matcher::common 5.3%.

Sample objects: nzstd.abi3.so 93.9%, libc.so.6 3.2%, python3.13 2.6%, libm.so.6 0.3%.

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