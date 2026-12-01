# zstd hotspots

Current `mob/main` @ `1c55fef`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 123.5 ms | 59.3% | 218 |
| compress | 84.7 ms | 40.6% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 208.4 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 36.3 ms cum 31.5%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 32.3 ms cum 59.5%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 23.5 ms cum 79.9%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 22.9 ms cum 99.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- compress 26.2 ms cum 32.1%: `session.jsonl` 0..4000000, level 3, dict none
- compress 19.7 ms cum 56.3%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 18.8 ms cum 79.3%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.8 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 43.0 ms over 2, level 1 38.5 ms over 2.
Decode by drain: take each push 91.6 ms over 106, read each push 23.5 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 115.1 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 61.8 ms over 3, session2 19.7 ms over 1.

## targets, ranked by estimated gate ms

- 51.3 ms compress match search: Matcher::block 60.6% of compress; level 1 50.5%, level 3 71.4%
- 26.1 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 21.4 ms decode FSE/state: table reads and sequence state updates
- 16.6 ms compress sequence coding: FSE state transitions and bit writer
- 14.3 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.9 ms decode Huff0 literals: literal table decode
- not a crate target: 29.1 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1901.0 ms, compress 319.1 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.7%, __memmove_evex_unaligned_erms 13.9%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.4%, __memset_evex_unaligned_erms 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 57.3%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.4%, __memmove_evex_unaligned_erms 5.3%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.2%
- decode top 5 inputs: 9.1% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 32.8% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 65.1% of decode; Huff0 literals 3.9%; libc memcpy/memset 21.1%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.1% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.0% `__memmove_evex_unaligned_erms`
- 3.9% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.6% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.1% `__memset_evex_unaligned_erms`
- 1.4% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 18.0% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.1% `sequence.rs:592` - `*dst[at..]`
- 6.4% `sequence.rs:0` - inlined sequence loop
- 4.4% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.6% `bitstream.rs:0` - sequence bitstream look/read
- 3.1% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.1% `index.rs:544` - slice bounds/pointer work in chunk copy
- 1.9% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line

Inner-loop budget from attributed lines: chunk copies 21.2%, bitstream 11.6%, FSE/state 17.4%, Vec/alloc 4.4%; libc memcpy/memset 19.9% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 23.9%, nanocode_zstd::sequence::write_chunk::<32: usize> 17.7%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.0%, nanocode_zstd::sequence::copy_match 2.0%, nanocode_zstd::sequence::copy_literals 1.8%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.2%.

Sample objects: nzstd.abi3.so 76.4%, libc.so.6 21.3%, python3.13 2.3%.

## compress

Ranked: match search in `Matcher::block` is 60.6% of compress; sequence coding 19.6%; Huffman encode 3.7%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 60.6% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 19.6% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 5.0% `__memmove_evex_unaligned_erms`
- 3.7% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.3% `<nanocode_zstd::encode::bits::BitWriter>::push`
- 1.7% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.4% `matcher.rs:0` - inlined matcher loop
- 4.7% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.4% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.4% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.1% `matcher.rs:46` - `position as u64 | (word << 32)`
- 3.0% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.8% `fse.rs:357` - FSE encoder state transition
- 2.6% `index.rs:549` - shared core/alloc line

Attributed budget: matcher 40.7%, FSE+bit-writer 8.1%, sequence coding 4.5%, literals 0.8%, Vec/alloc 8.7%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 13.6%, nanocode_zstd::encode::matcher::fast 8.1%, nanocode_zstd::encode::matcher::entry 5.5%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.2%, nanocode_zstd::encode::matcher::common 3.4%, <usize>::wrapping_sub 3.1%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 50.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 17.8%, __memmove_evex_unaligned_erms 8.9%, <nanocode_zstd::encode::huffman::Huffman>::encode 7.8%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 17.4%, nanocode_zstd::encode::matcher::entry 7.4%, nanocode_zstd::encode::matcher::common8 4.7%, nanocode_zstd::encode::matcher::read64 4.2%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 71.4%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 16.1%, __memmove_evex_unaligned_erms 2.2%, <nanocode_zstd::encode::bits::BitWriter>::push 1.7%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 31.0%, nanocode_zstd::encode::matcher::common 5.4%, <core::ops::range::RangeFrom<usize> as core::slic... 3.1%, <nanocode_zstd::encode::matcher::Emitter>::offset... 2.3%.

Sample objects: nzstd.abi3.so 92.4%, libc.so.6 5.5%, python3.13 2.0%.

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