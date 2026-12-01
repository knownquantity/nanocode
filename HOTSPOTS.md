# zstd hotspots

Current `mob/main` @ `b4c2b96`, gate timing sample (`inputs[::8]`, 492 inputs), best of 15 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 147.3 ms | 63.6% | 218 |
| compress | 84.3 ms | 36.4% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 231.7 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 42.8 ms cum 32.0%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 36.8 ms cum 59.5%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 30.6 ms cum 82.4%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 23.3 ms cum 99.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- compress 26.3 ms cum 31.3%: `session.jsonl` 0..4000000, level 3, dict none
- compress 20.7 ms cum 55.9%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 19.6 ms cum 79.2%: `session.jsonl` 0..4000000, level 1, dict none
- compress 17.5 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 43.7 ms over 2, level 1 40.3 ms over 2.
Decode by drain: take each push 103.0 ms over 106, read each push 30.7 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 133.7 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 63.3 ms over 3, session2 20.7 ms over 1.

## targets, ranked by estimated gate ms

- 52.0 ms compress match search: Matcher::block 61.7% of compress; level 1 52.6%, level 3 70.3%
- 31.8 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 23.8 ms decode FSE/state: table reads and sequence state updates
- 17.7 ms compress sequence coding: FSE state transitions and bit writer
- 15.6 ms decode bitstream: look_bits_fast/reload and bit reads
- 5.9 ms decode Huff0 literals: literal table decode
- not a crate target: 34.0 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 1 round: decode 1864.8 ms, compress 341.3 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.7%, __memmove_evex_unaligned_erms 13.8%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.6%, __memset_evex_unaligned_erms 2.2%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 58.1%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.7%, __memmove_evex_unaligned_erms 3.9%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.8%
- decode top 5 inputs: 10.1% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 32.6% cumulative (gate sample is more concentrated).
- compress files: pages.txt 37%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 66.0% of decode; Huff0 literals 4.0%; libc memcpy/memset 20.4%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 66.0% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.9% `__memmove_evex_unaligned_erms`
- 3.5% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 3.2% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 1.6% `__memset_evex_unaligned_erms`
- 1.4% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.3% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 16.8% `sequence.rs:592` - `*dst[at..]`
- 6.8% `sequence.rs:0` - inlined sequence loop
- 4.9% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.9% `bitstream.rs:0` - sequence bitstream look/read
- 2.6% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.6% `sequence.rs:530` - `+ ((state_val >> of_bits) & ((1usize << ml_bits).wrapping_sub(1)));`

Inner-loop budget from attributed lines: chunk copies 21.6%, bitstream 10.6%, FSE/state 16.1%, Vec/alloc 4.2%; libc memcpy/memset 19.7% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 24.6%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 4.5%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.5%, <usize>::wrapping_sub 2.0%, nanocode_zstd::sequence::ensure_decode_output_room 1.8%.

Sample objects: nzstd.abi3.so 76.9%, libc.so.6 20.8%, python3.13 2.3%.

## compress

Ranked: match search in `Matcher::block` is 61.7% of compress; sequence coding 21.0%; Huffman encode 3.9%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 61.7% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 21.0% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.0% `__memmove_evex_unaligned_erms`
- 3.9% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.6% `<nanocode_zstd::encode::bits::BitWriter>::push`
- 0.9% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.4% `matcher.rs:71` - `if difference != 0 {`
- 4.9% `matcher.rs:0` - inlined matcher loop
- 4.6% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.1% `matcher.rs:477` - `let short_slot = hash(word, bytes, short_log) & short_mask;`
- 3.7% `fse.rs:357` - FSE encoder state transition
- 3.6% `matcher.rs:41` - `position as u64 | ((word as u32 as u64) << 32)`
- 3.2% `matcher.rs:500` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 2.9% `index.rs:544` - slice bounds/pointer work in chunk copy

Attributed budget: matcher 40.4%, FSE+bit-writer 8.9%, sequence coding 4.8%, literals 0.7%, Vec/alloc 6.8%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 13.6%, nanocode_zstd::encode::matcher::common 7.7%, nanocode_zstd::encode::matcher::fast 7.2%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.3%, nanocode_zstd::encode::matcher::entry 3.5%, <usize>::wrapping_sub 3.5%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 52.6%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 17.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 8.4%, __memmove_evex_unaligned_erms 5.7%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 19.8%, nanocode_zstd::encode::matcher::common 7.8%, nanocode_zstd::encode::matcher::entry 7.3%, nanocode_zstd::encode::matcher::read128 3.6%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 70.3%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.6%, __memmove_evex_unaligned_erms 1.3%, <alloc::vec::Vec<u8>>::reserve 1.2%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 24.5%, <core::ops::range::RangeFrom<usize> as core::slic... 7.5%, nanocode_zstd::encode::matcher::compact_entry 3.8%, <nanocode_zstd::encode::matcher::Emitter>::offset... 2.6%.

Sample objects: nzstd.abi3.so 93.4%, libc.so.6 4.2%, python3.13 2.0%, libm.so.6 0.3%.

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