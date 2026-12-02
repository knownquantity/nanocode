# zstd hotspots

Current `mob/main` @ `cfbe11c`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 96.9 ms | 57.2% | 218 |
| compress | 72.5 ms | 42.7% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 169.5 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 25.9 ms cum 29.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.9 ms cum 53.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 20.2 ms cum 77.0%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 19.7 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 22.5 ms cum 32.0%: `session.jsonl` 0..4000000, level 3, dict none
- compress 16.8 ms cum 55.9%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.2 ms cum 78.9%: `session.jsonl` 0..4000000, level 1, dict none
- compress 14.8 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 37.3 ms over 2, level 1 33.0 ms over 2.
Decode by drain: take each push 60.8 ms over 106, read each push 25.9 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 86.8 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 53.5 ms over 3, session2 16.8 ms over 1.

## targets, ranked by estimated gate ms

- 48.9 ms compress match search: Matcher::block 67.5% of compress; level 1 59.0%, level 3 69.7%
- 22.8 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 14.4 ms decode FSE/state: table reads and sequence state updates
- 13.1 ms compress sequence coding: FSE state transitions and bit writer
- 7.4 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.1 ms decode Huff0 literals: literal table decode
- not a crate target: 24.7 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1669.5 ms, compress 274.6 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.2%, __memmove_evex_unaligned_erms 14.8%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.9%, <nanocode_zstd::xxhash::Xxh64State>::update 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 63.7%, <nanocode_zstd::encode::sequences::SequenceCoder>... 18.3%, __memmove_evex_unaligned_erms 4.2%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.1%
- decode top 5 inputs: 9.3% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.1% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 31%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 62.9% of decode; Huff0 literals 4.2%; libc memcpy/memset 22.7%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 62.9% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 21.1% `__memmove_evex_unaligned_erms`
- 4.0% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.3% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.6% `__memset_evex_unaligned_erms`
- 1.3% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.9% `sequence.rs:657` - `*dst[at..]`
- 19.5% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.3% `sequence.rs:0` - inlined sequence loop
- 4.2% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 4.1% `sequence.rs:480` - `lit_raw = ll_entries[next_lit_index & index_mask];`
- 3.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.9% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 2.1% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`

Inner-loop budget from attributed lines: chunk copies 23.5%, bitstream 7.7%, FSE/state 14.9%, Vec/alloc 4.8%; libc memcpy/memset 21.3% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 23.6%, nanocode_zstd::sequence::write_chunk::<32: usize> 22.2%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 2.4%, <nanocode_zstd::entropy::bitstream::BitDStream>::reload 2.2%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.2%, <usize>::wrapping_sub 1.7%.

Sample objects: nzstd.abi3.so 74.5%, libc.so.6 23.0%, python3.13 2.5%.

## compress

Ranked: match search in `Matcher::block` is 67.5% of compress; sequence coding 18.1%; Huffman encode 2.9%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 67.5% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 18.1% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.3% `__memmove_evex_unaligned_erms`
- 2.9% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.8% `nanocode_zstd::encode::literals::write`
- 0.7% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 6.0% `matcher.rs:66` - `(position as u32) << 8 | ((word >> 24) as u32 & 0xFF)`
- 5.5% `matcher.rs:56` - `(position as u32) << 8 | (word >> 56) as u32`
- 4.6% `matcher.rs:374` - `long[slot] = entry(position, word);`
- 4.5% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.3% `matcher.rs:0` - inlined matcher loop
- 2.9% `index.rs:549` - shared core/alloc line
- 2.5% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.2% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 45.8%, FSE+bit-writer 4.8%, sequence coding 3.1%, literals 1.2%, Vec/alloc 6.2%.

Inlined self time: nanocode_zstd::encode::matcher::fast 11.1%, nanocode_zstd::encode::matcher::short_entry 7.6%, nanocode_zstd::encode::matcher::double_fast::<true: b... 6.7%, nanocode_zstd::encode::matcher::common 4.7%, nanocode_zstd::encode::matcher::compact_entry 4.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.9%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 59.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 17.7%, __memmove_evex_unaligned_erms 5.9%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.4%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 24.2%, <usize>::wrapping_sub 5.1%, nanocode_zstd::encode::matcher::common8 2.8%, nanocode_zstd::encode::matcher::read64 2.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.7%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.8%, __memmove_evex_unaligned_erms 2.3%, <alloc::vec::Vec<u8>>::reserve 0.6%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 12.3%, nanocode_zstd::encode::matcher::compact_entry 11.8%, nanocode_zstd::encode::matcher::short_entry 11.8%, <core::ops::range::RangeFrom<usize> as core::slic... 10.0%.

Sample objects: nzstd.abi3.so 93.7%, libc.so.6 3.7%, python3.13 2.5%.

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