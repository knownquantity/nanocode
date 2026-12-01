# zstd hotspots

Current `mob/main` @ `80fca15`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 96.1 ms | 55.7% | 218 |
| compress | 76.2 ms | 44.2% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 172.4 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 25.2 ms cum 29.4%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.3 ms cum 53.2%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 20.0 ms cum 76.6%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 19.7 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 24.1 ms cum 32.2%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.9 ms cum 56.3%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 17.3 ms cum 79.4%: `session.jsonl` 0..4000000, level 1, dict none
- compress 15.3 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 39.4 ms over 2, level 1 35.2 ms over 2.
Decode by drain: take each push 60.2 ms over 106, read each push 25.2 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 85.4 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 56.7 ms over 3, session2 17.9 ms over 1.

## targets, ranked by estimated gate ms

- 48.2 ms compress match search: Matcher::block 63.2% of compress; level 1 58.3%, level 3 69.5%
- 20.2 ms decode FSE/state: table reads and sequence state updates
- 19.5 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 16.7 ms compress sequence coding: FSE state transitions and bit writer
- 9.2 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.4 ms decode Huff0 literals: literal table decode
- not a crate target: 20.1 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1647.6 ms, compress 275.7 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.5%, __memmove_evex_unaligned_erms 12.4%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.9%, __memset_evex_unaligned_erms 2.6%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 61.4%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.7%, __memmove_evex_unaligned_erms 3.0%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.8%
- decode top 5 inputs: 9.2% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.8% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 30%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 66.3% of decode; Huff0 literals 4.6%; libc memcpy/memset 18.1%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 66.3% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 16.4% `__memmove_evex_unaligned_erms`
- 4.7% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.7% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.7% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`
- 1.7% `__memset_evex_unaligned_erms`

Source lines (share of this role):

- 17.6% `sequence.rs:665` - `*dst[at..]`
- 15.3% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.8% `sequence.rs:0` - inlined sequence loop
- 3.9% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.9% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.9% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 2.1% `sequence.rs:536` - `if literal_end > literals_len {`

Inner-loop budget from attributed lines: chunk copies 20.3%, bitstream 9.6%, FSE/state 21.1%, Vec/alloc 4.0%; libc memcpy/memset 16.8% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 27.3%, nanocode_zstd::sequence::write_chunk::<32: usize> 16.0%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.4%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 1.8%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.6%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.6%.

Sample objects: nzstd.abi3.so 79.1%, libc.so.6 18.4%, python3.13 2.4%.

## compress

Ranked: match search in `Matcher::block` is 63.2% of compress; sequence coding 22.0%; Huffman encode 3.6%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.2% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 22.0% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.6% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.6% `__memmove_evex_unaligned_erms`
- 2.2% `<alloc::vec::Vec<u8>>::reserve`
- 1.5% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 6.4% `matcher.rs:0` - inlined matcher loop
- 4.5% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.4% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.3% `matcher.rs:46` - `position as u64 | (word << 32)`
- 3.1% `index.rs:549` - shared core/alloc line
- 2.5% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.2% `fse.rs:355` - shared core/alloc line

Attributed budget: matcher 41.2%, FSE+bit-writer 7.4%, sequence coding 4.6%, literals 0.9%, Vec/alloc 8.4%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.3%, nanocode_zstd::encode::matcher::fast 11.1%, <core::ops::range::RangeFrom<usize> as core::slice::i... 5.4%, <usize>::wrapping_sub 3.4%, nanocode_zstd::encode::matcher::entry 3.1%, nanocode_zstd::encode::matcher::common 2.3%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 58.3%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.7%, <nanocode_zstd::encode::huffman::Huffman>::encode 4.8%, __memmove_evex_unaligned_erms 4.8%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 16.7%, nanocode_zstd::encode::matcher::entry 8.1%, nanocode_zstd::encode::matcher::read64 6.3%, <usize>::wrapping_sub 5.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.1%, <alloc::vec::Vec<u8>>::reserve 1.1%, __memmove_evex_unaligned_erms 1.1%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 33.6%, nanocode_zstd::encode::matcher::compact_entry 4.7%, <core::ops::range::RangeFrom<usize> as core::slic... 4.3%, nanocode_zstd::encode::matcher::common 4.3%.

Sample objects: nzstd.abi3.so 95.0%, libc.so.6 2.9%, python3.13 2.0%.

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