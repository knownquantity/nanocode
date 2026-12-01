# zstd hotspots

Current `mob/main` @ `c3575d7`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 115.2 ms | 60.5% | 218 |
| compress | 75.1 ms | 39.4% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 190.6 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 30.0 ms cum 29.0%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 29.9 ms cum 58.0%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 22.5 ms cum 79.9%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 20.4 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 23.3 ms cum 31.7%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.3 ms cum 55.1%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.9 ms cum 78.1%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.1 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 39.4 ms over 2, level 1 34.2 ms over 2.
Decode by drain: take each push 82.5 ms over 106, read each push 20.5 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 103.0 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 56.3 ms over 3, session2 17.3 ms over 1.

## targets, ranked by estimated gate ms

- 49.8 ms compress match search: Matcher::block 66.2% of compress; level 1 55.8%, level 3 69.5%
- 26.9 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 15.0 ms compress sequence coding: FSE state transitions and bit writer
- 14.7 ms decode bitstream: look_bits_fast/reload and bit reads
- 13.4 ms decode FSE/state: table reads and sequence state updates
- 4.9 ms decode Huff0 literals: literal table decode
- not a crate target: 31.0 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1755.8 ms, compress 270.8 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.1%, __memmove_evex_unaligned_erms 13.9%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.1%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.1%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.3%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.9%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.0%, __memmove_evex_unaligned_erms 2.9%
- decode top 5 inputs: 10.3% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.1% cumulative (gate sample is more concentrated).
- compress files: pages.txt 36%, session.jsonl 29%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 62.5% of decode; Huff0 literals 4.3%; libc memcpy/memset 24.2%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 62.5% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 22.4% `__memmove_evex_unaligned_erms`
- 3.9% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.7% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.8% `__memset_evex_unaligned_erms`
- 1.2% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 21.4% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 18.7% `sequence.rs:649` - `*dst[at..]`
- 6.5% `sequence.rs:0` - inlined sequence loop
- 6.5% `bitstream.rs:0` - sequence bitstream look/read
- 3.4% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.2% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.2% `sequence.rs:488` - `off_raw = of_entries[next_off_index];`

Inner-loop budget from attributed lines: chunk copies 23.4%, bitstream 12.7%, FSE/state 11.6%, Vec/alloc 1.5%; libc memcpy/memset 23.2% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 25.5%, nanocode_zstd::sequence::write_chunk::<32: usize> 15.3%, nanocode_zstd::sequence::copy_match 3.6%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.5%, <usize>::wrapping_sub 2.3%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 2.1%.

Sample objects: nzstd.abi3.so 73.1%, libc.so.6 24.5%, python3.13 2.2%.

## compress

Ranked: match search in `Matcher::block` is 66.2% of compress; sequence coding 20.0%; Huffman encode 2.9%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.2% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.0% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 2.9% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.5% `__memmove_evex_unaligned_erms`
- 1.2% `nanocode_zstd::encode::literals::write`
- 1.1% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.5% `matcher.rs:46` - `position as u64 | (word << 32)`
- 5.3% `matcher.rs:0` - inlined matcher loop
- 5.0% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.4% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 3.9% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.2% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.9% `index.rs:549` - shared core/alloc line
- 2.5% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 45.4%, FSE+bit-writer 7.2%, sequence coding 3.6%, literals 0.6%, Vec/alloc 8.1%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 17.2%, nanocode_zstd::encode::matcher::fast 8.9%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.5%, nanocode_zstd::encode::matcher::compact_entry 3.1%, <usize>::wrapping_sub 3.1%, nanocode_zstd::encode::matcher::entry 2.6%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 55.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.5%, <nanocode_zstd::encode::huffman::Huffman>::encode 6.3%, __memmove_evex_unaligned_erms 4.7%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 18.7%, nanocode_zstd::encode::matcher::entry 14.6%, nanocode_zstd::encode::matcher::read64 5.8%, <core::ops::range::RangeFrom<usize> as core::slic... 2.3%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.1%, <alloc::vec::Vec<u8>>::reserve 1.1%, __memmove_evex_unaligned_erms 0.9%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 30.1%, <core::ops::range::RangeFrom<usize> as core::slic... 8.0%, nanocode_zstd::encode::matcher::common 5.6%, nanocode_zstd::encode::matcher::compact_entry 5.2%.

Sample objects: nzstd.abi3.so 94.2%, libc.so.6 2.9%, python3.13 2.4%, libm.so.6 0.3%.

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