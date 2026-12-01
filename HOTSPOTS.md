# zstd hotspots

Current `mob/main` @ `42aec87`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 126.4 ms | 59.8% | 218 |
| compress | 84.7 ms | 40.1% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 211.2 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 36.4 ms cum 32.0%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 31.2 ms cum 59.4%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.1 ms cum 79.6%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 23.0 ms cum 99.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 27.1 ms cum 31.6%: `session.jsonl` 0..4000000, level 3, dict none
- compress 20.5 ms cum 55.5%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 19.7 ms cum 78.6%: `session.jsonl` 0..4000000, level 1, dict none
- compress 18.4 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 45.5 ms over 2, level 1 40.2 ms over 2.
Decode by drain: take each push 90.8 ms over 106, read each push 23.0 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 113.7 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 65.2 ms over 3, session2 20.5 ms over 1.

## targets, ranked by estimated gate ms

- 52.2 ms compress match search: Matcher::block 61.6% of compress; level 1 54.5%, level 3 63.8%
- 28.2 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 19.1 ms decode FSE/state: table reads and sequence state updates
- 17.5 ms compress sequence coding: FSE state transitions and bit writer
- 12.5 ms decode bitstream: look_bits_fast/reload and bit reads
- 5.6 ms decode Huff0 literals: literal table decode
- not a crate target: 30.6 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1917.0 ms, compress 324.5 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.6%, __memmove_evex_unaligned_erms 14.2%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.3%, __memset_evex_unaligned_erms 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 57.3%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.6%, __memmove_evex_unaligned_erms 4.0%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.8%
- decode top 5 inputs: 10.6% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.1% cumulative (gate sample is more concentrated).
- compress files: pages.txt 37%, session.jsonl 30%, source.tar 16%.

## decode

Ranked: the inlined sequence loop is 64.4% of decode; Huff0 literals 4.4%; libc memcpy/memset 21.3%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.4% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.8% `__memmove_evex_unaligned_erms`
- 3.9% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.9% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.5% `__memset_evex_unaligned_erms`
- 1.3% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.4% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 16.9% `sequence.rs:592` - `*dst[at..]`
- 6.4% `sequence.rs:0` - inlined sequence loop
- 3.8% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.5% `bitstream.rs:0` - sequence bitstream look/read
- 2.8% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.8% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.6% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)

Inner-loop budget from attributed lines: chunk copies 22.3%, bitstream 9.9%, FSE/state 15.1%, Vec/alloc 4.1%; libc memcpy/memset 19.7% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 24.3%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.9%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.4%, nanocode_zstd::sequence::ensure_decode_output_room 2.0%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 1.8%.

Sample objects: nzstd.abi3.so 75.8%, libc.so.6 21.7%, python3.13 2.5%.

## compress

Ranked: match search in `Matcher::block` is 61.6% of compress; sequence coding 20.6%; Huffman encode 4.1%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 61.6% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.6% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.4% `__memmove_evex_unaligned_erms`
- 4.1% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.6% `<nanocode_zstd::encode::bits::BitWriter>::push`
- 1.0% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.2% `matcher.rs:0` - inlined matcher loop
- 5.1% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.9% `matcher.rs:71` - `if difference != 0 {`
- 4.0% `matcher.rs:41` - `position as u64 | ((word as u32 as u64) << 32)`
- 3.8% `matcher.rs:500` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.6% `matcher.rs:477` - `let short_slot = hash(word, bytes, short_log) & short_mask;`
- 3.0% `index.rs:549` - shared core/alloc line
- 2.7% `fse.rs:357` - FSE encoder state transition

Attributed budget: matcher 41.0%, FSE+bit-writer 7.7%, sequence coding 5.3%, literals 0.7%, Vec/alloc 6.9%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.4%, nanocode_zstd::encode::matcher::fast 7.0%, nanocode_zstd::encode::matcher::entry 4.7%, nanocode_zstd::encode::matcher::common 4.5%, <core::ops::range::RangeFrom<usize> as core::slice::i... 3.6%, <u64>::wrapping_mul 2.9%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 7.6%, __memmove_evex_unaligned_erms 6.5%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 14.8%, nanocode_zstd::encode::matcher::entry 8.1%, <usize>::wrapping_sub 5.7%, nanocode_zstd::encode::matcher::common 5.2%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 63.8%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 22.3%, __memmove_evex_unaligned_erms 3.3%, <nanocode_zstd::encode::bits::BitWriter>::push 1.7%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 20.7%, <core::ops::range::RangeFrom<usize> as core::slic... 7.2%, nanocode_zstd::encode::matcher::common 5.0%, nanocode_zstd::encode::matcher::compact_entry 3.6%.

Sample objects: nzstd.abi3.so 93.4%, libc.so.6 4.7%, python3.13 1.8%.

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