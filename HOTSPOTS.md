# zstd hotspots

Current `mob/main` @ `3caa26e`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 125.0 ms | 60.6% | 218 |
| compress | 80.8 ms | 39.2% | 4 |
| header | 0.3 ms | 0.1% | 270 |
| total | 206.2 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 36.6 ms cum 32.0%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 30.7 ms cum 58.8%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.4 ms cum 79.3%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 23.3 ms cum 99.7%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- compress 27.3 ms cum 33.5%: `session.jsonl` 0..4000000, level 3, dict none
- compress 19.0 ms cum 56.7%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.6 ms cum 79.4%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.8 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 44.1 ms over 2, level 1 37.5 ms over 2.
Decode by drain: take each push 90.7 ms over 106, read each push 23.5 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 114.2 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 62.7 ms over 3, session2 19.0 ms over 1.

## targets, ranked by estimated gate ms

- 51.7 ms compress match search: Matcher::block 63.9% of compress; level 1 54.5%, level 3 69.5%
- 28.2 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 19.5 ms decode FSE/state: table reads and sequence state updates
- 16.6 ms compress sequence coding: FSE state transitions and bit writer
- 12.5 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.7 ms decode Huff0 literals: literal table decode
- not a crate target: 29.4 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1830.5 ms, compress 289.7 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 62.2%, __memmove_evex_unaligned_erms 13.8%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.4%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.2%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 59.9%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.0%, __memmove_evex_unaligned_erms 3.2%
- decode top 5 inputs: 9.3% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 36.6% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 31%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 65.5% of decode; Huff0 literals 3.8%; libc memcpy/memset 21.0%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.5% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.3% `__memmove_evex_unaligned_erms`
- 4.0% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.7% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.7% `__memset_evex_unaligned_erms`
- 1.2% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.1% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.4% `sequence.rs:592` - `*dst[at..]`
- 6.2% `sequence.rs:0` - inlined sequence loop
- 3.9% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.1% `bitstream.rs:0` - sequence bitstream look/read
- 2.8% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.7% `index.rs:544` - slice bounds/pointer work in chunk copy
- 1.9% `sequence.rs:530` - `+ ((state_val >> of_bits) & ((1usize << ml_bits).wrapping_sub(1)));`

Inner-loop budget from attributed lines: chunk copies 22.6%, bitstream 10.0%, FSE/state 15.6%, Vec/alloc 4.5%; libc memcpy/memset 19.6% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 23.6%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.0%, <core::ops::range::RangeFrom<usize> as core::slice::i... 4.3%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.8%, nanocode_zstd::sequence::copy_match 3.0%, nanocode_zstd::sequence::ensure_decode_output_room 2.0%.

Sample objects: nzstd.abi3.so 76.5%, libc.so.6 21.3%, python3.13 2.2%.

## compress

Ranked: match search in `Matcher::block` is 63.9% of compress; sequence coding 20.6%; Huffman encode 5.1%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.9% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.6% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 5.1% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.9% `__memmove_evex_unaligned_erms`
- 1.6% `<alloc::vec::Vec<u8>>::reserve`
- 1.1% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 6.7% `matcher.rs:0` - inlined matcher loop
- 5.2% `matcher.rs:46` - `position as u64 | (word << 32)`
- 4.9% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.6% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.9% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.0% `index.rs:549` - shared core/alloc line
- 2.2% `fse.rs:355` - shared core/alloc line
- 2.1% `matcher.rs:76` - `if difference != 0 {`

Attributed budget: matcher 43.2%, FSE+bit-writer 8.8%, sequence coding 4.3%, literals 0.8%, Vec/alloc 6.5%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 13.3%, nanocode_zstd::encode::matcher::fast 8.6%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.4%, nanocode_zstd::encode::matcher::common8 3.0%, nanocode_zstd::encode::matcher::common 3.0%, nanocode_zstd::encode::matcher::entry 2.7%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.0%, <nanocode_zstd::encode::huffman::Huffman>::encode 9.8%, __memmove_evex_unaligned_erms 4.5%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 16.9%, nanocode_zstd::encode::matcher::entry 6.3%, nanocode_zstd::encode::matcher::read64 4.3%, nanocode_zstd::encode::matcher::common8 3.9%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.4%, <alloc::vec::Vec<u8>>::reserve 1.0%, <nanocode_zstd::encode::huffman::Huffman>::encode 1.0%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 31.4%, <core::ops::range::RangeFrom<usize> as core::slic... 6.1%, nanocode_zstd::encode::matcher::compact_entry 6.1%, nanocode_zstd::encode::matcher::common 3.1%.

Sample objects: nzstd.abi3.so 94.6%, libc.so.6 3.4%, python3.13 1.8%.

## header

0.3 ms over 270 inputs; Python-call and allocation noise, not a crate hotspot.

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