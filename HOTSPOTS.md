# zstd hotspots

Current `mob/main` @ `3100e04`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 93.0 ms | 56.5% | 218 |
| compress | 71.3 ms | 43.4% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 164.6 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 26.0 ms cum 30.4%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.5 ms cum 54.3%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 19.5 ms cum 77.1%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 19.2 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- compress 23.5 ms cum 32.7%: `session.jsonl` 0..4000000, level 3, dict none
- compress 16.9 ms cum 56.2%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.2 ms cum 78.9%: `session.jsonl` 0..4000000, level 1, dict none
- compress 15.2 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 38.7 ms over 2, level 1 33.1 ms over 2.
Decode by drain: take each push 59.3 ms over 106, read each push 26.0 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 85.3 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 54.9 ms over 3, session2 16.9 ms over 1.

## targets, ranked by estimated gate ms

- 47.6 ms compress match search: Matcher::block 66.8% of compress; level 1 59.2%, level 3 70.0%
- 19.2 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 17.6 ms decode FSE/state: table reads and sequence state updates
- 13.3 ms compress sequence coding: FSE state transitions and bit writer
- 6.8 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.2 ms decode Huff0 literals: literal table decode
- not a crate target: 23.2 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1594.7 ms, compress 260.0 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.2%, __memmove_evex_unaligned_erms 14.9%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.5%, <nanocode_zstd::xxhash::Xxh64State>::update 1.9%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.5%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.7%, __memmove_evex_unaligned_erms 3.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.0%
- decode top 5 inputs: 9.4% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 31.9% cumulative (gate sample is more concentrated).
- compress files: pages.txt 37%, session.jsonl 29%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 63.3% of decode; Huff0 literals 4.5%; libc memcpy/memset 22.0%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 63.3% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 20.5% `__memmove_evex_unaligned_erms`
- 3.8% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 3.6% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 1.7% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`
- 1.5% `__memset_evex_unaligned_erms`

Source lines (share of this role):

- 19.4% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 18.0% `sequence.rs:657` - `*dst[at..]`
- 5.5% `sequence.rs:0` - inlined sequence loop
- 4.0% `sequence.rs:480` - `lit_raw = ll_entries[next_lit_index & index_mask];`
- 3.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.2% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.1% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.6% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`

Inner-loop budget from attributed lines: chunk copies 20.6%, bitstream 7.3%, FSE/state 19.0%, Vec/alloc 5.4%; libc memcpy/memset 20.6% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 23.7%, nanocode_zstd::sequence::write_chunk::<32: usize> 18.0%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.4%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.7%, <usize>::wrapping_sub 1.7%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 1.4%.

Sample objects: nzstd.abi3.so 75.1%, libc.so.6 22.5%, python3.13 2.4%.

## compress

Ranked: match search in `Matcher::block` is 66.8% of compress; sequence coding 18.6%; Huffman encode 3.0%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.8% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 18.6% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.0% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.6% `__memmove_evex_unaligned_erms`
- 1.8% `nanocode_zstd::encode::literals::write`
- 1.0% `<nanocode_zstd::encode::fse::CTable>::build`

Source lines (share of this role):

- 5.9% `matcher.rs:66` - `(position as u32) << 8 | ((word >> 24) as u32 & 0xFF)`
- 5.5% `matcher.rs:56` - `(position as u32) << 8 | (word >> 56) as u32`
- 4.9% `matcher.rs:374` - `long[slot] = entry(position, word);`
- 4.1% `matcher.rs:0` - inlined matcher loop
- 3.9% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 2.9% `index.rs:549` - shared core/alloc line
- 2.5% `matcher.rs:25` - `u64::from_le_bytes(*word)`
- 2.3% `fse.rs:356` - `pub(crate) fn build_offset_sequence_dtable_from(`

Attributed budget: matcher 46.1%, FSE+bit-writer 5.5%, sequence coding 4.6%, literals 1.4%, Vec/alloc 6.2%.

Inlined self time: nanocode_zstd::encode::matcher::fast 13.0%, nanocode_zstd::encode::matcher::double_fast::<true: b... 7.6%, nanocode_zstd::encode::matcher::short_entry 7.3%, <core::ops::range::RangeFrom<usize> as core::slice::i... 4.8%, nanocode_zstd::encode::matcher::compact_entry 4.2%, <usize>::wrapping_sub 3.0%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 59.2%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 16.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 6.2%, __memmove_evex_unaligned_erms 5.9%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 26.8%, nanocode_zstd::encode::matcher::read64 4.8%, <usize>::wrapping_sub 3.6%, <u64>::wrapping_mul 3.0%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 70.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 19.4%, __memmove_evex_unaligned_erms 1.6%, <nanocode_zstd::encode::fse::CTable>::build 0.8%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 13.7%, nanocode_zstd::encode::matcher::short_entry 10.8%, <core::ops::range::RangeFrom<usize> as core::slic... 9.3%, nanocode_zstd::encode::matcher::compact_entry 6.4%.

Sample objects: nzstd.abi3.so 94.4%, libc.so.6 2.9%, python3.13 2.5%, libm.so.6 0.2%.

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