# zstd hotspots

Current `mob/main` @ `f2b9c4c`, gate timing sample (`inputs[::8]`, 492 inputs), best of 31 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 128.2 ms | 61.3% | 218 |
| compress | 80.6 ms | 38.6% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 208.9 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 36.8 ms cum 31.9%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 31.6 ms cum 59.2%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.9 ms cum 79.9%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 22.9 ms cum 99.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- compress 25.5 ms cum 32.2%: `session.jsonl` 0..4000000, level 3, dict none
- compress 18.9 ms cum 56.1%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.3 ms cum 79.2%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.5 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 42.0 ms over 2, level 1 37.2 ms over 2.
Decode by drain: take each push 91.4 ms over 106, read each push 23.9 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 115.3 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 60.3 ms over 3, session2 18.9 ms over 1.

## targets, ranked by estimated gate ms

- 51.6 ms compress match search: Matcher::block 64.0% of compress; level 1 52.9%, level 3 67.0%
- 29.3 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 20.3 ms decode FSE/state: table reads and sequence state updates
- 16.0 ms compress sequence coding: FSE state transitions and bit writer
- 13.7 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.6 ms decode Huff0 literals: literal table decode
- not a crate target: 31.4 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1900.7 ms, compress 299.0 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 62.3%, __memmove_evex_unaligned_erms 13.2%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.4%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 59.0%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.5%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.6%, __memmove_evex_unaligned_erms 3.4%
- decode top 5 inputs: 9.1% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.8% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 31%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 65.6% of decode; Huff0 literals 3.6%; libc memcpy/memset 21.2%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.6% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.1% `__memmove_evex_unaligned_erms`
- 3.2% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.9% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.1% `__memset_evex_unaligned_erms`
- 1.1% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.1% `sequence.rs:592` - `*dst[at..]`
- 18.0% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 5.8% `sequence.rs:0` - inlined sequence loop
- 4.2% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.2% `bitstream.rs:0` - sequence bitstream look/read
- 2.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.5% `index.rs:544` - slice bounds/pointer work in chunk copy
- 1.8% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 22.8%, bitstream 10.7%, FSE/state 15.9%, Vec/alloc 4.1%; libc memcpy/memset 19.8% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::write_chunk::<32: usize> 20.1%, nanocode_zstd::sequence::execute_sequences 19.1%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.8%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.9%, nanocode_zstd::sequence::ensure_decode_output_room 1.9%, nanocode_zstd::sequence::copy_match 1.9%.

Sample objects: nzstd.abi3.so 75.5%, libc.so.6 21.7%, python3.13 2.7%.

## compress

Ranked: match search in `Matcher::block` is 64.0% of compress; sequence coding 19.9%; Huffman encode 4.9%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 64.0% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 19.9% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.9% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.5% `__memmove_evex_unaligned_erms`
- 2.3% `<alloc::vec::Vec<u8>>::reserve`
- 1.3% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 6.8% `matcher.rs:0` - inlined matcher loop
- 4.9% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.7% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.5% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.3% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.1% `index.rs:544` - slice bounds/pointer work in chunk copy
- 3.0% `index.rs:549` - shared core/alloc line
- 2.4% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 42.8%, FSE+bit-writer 7.4%, sequence coding 4.6%, literals 1.0%, Vec/alloc 8.2%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.9%, nanocode_zstd::encode::matcher::fast 9.4%, <core::ops::range::RangeFrom<usize> as core::slice::i... 6.3%, nanocode_zstd::encode::matcher::entry 4.4%, nanocode_zstd::encode::matcher::compact_entry 2.8%, nanocode_zstd::encode::matcher::common 2.5%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 52.9%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 9.1%, __memmove_evex_unaligned_erms 4.0%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 21.1%, nanocode_zstd::encode::matcher::entry 9.7%, nanocode_zstd::encode::matcher::common8 5.4%, <nanocode_zstd::encode::matcher::Emitter>::offset... 3.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 67.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.9%, <alloc::vec::Vec<u8>>::reserve 1.9%, __memmove_evex_unaligned_erms 1.5%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 28.2%, nanocode_zstd::encode::matcher::common 5.6%, <core::ops::range::RangeFrom<usize> as core::slic... 3.8%, nanocode_zstd::encode::matcher::compact_entry 3.3%.

Sample objects: nzstd.abi3.so 95.3%, libc.so.6 2.7%, python3.13 1.9%.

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