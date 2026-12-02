# zstd hotspots

Current `mob/main` @ `703fc2e`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 88.6 ms | 55.7% | 218 |
| compress | 70.3 ms | 44.2% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 159.1 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 26.2 ms cum 31.3%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 19.4 ms cum 54.6%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 19.2 ms cum 77.5%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 18.5 ms cum 99.6%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 22.1 ms cum 31.6%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.0 ms cum 55.8%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.4 ms cum 79.2%: `session.jsonl` 0..4000000, level 1, dict none
- compress 14.6 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 36.7 ms over 2, level 1 33.4 ms over 2.
Decode by drain: take each push 57.3 ms over 106, read each push 26.3 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 83.5 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 53.1 ms over 3, session2 17.0 ms over 1.

## targets, ranked by estimated gate ms

- 46.4 ms compress match search: Matcher::block 66.0% of compress; level 1 58.0%, level 3 70.5%
- 19.9 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 17.1 ms decode FSE/state: table reads and sequence state updates
- 13.9 ms compress sequence coding: FSE state transitions and bit writer
- 6.4 ms decode bitstream: look_bits_fast/reload and bit reads
- 3.8 ms decode Huff0 literals: literal table decode
- not a crate target: 21.4 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1581.9 ms, compress 264.4 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.7%, __memmove_evex_unaligned_erms 13.9%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.8%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.3%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 63.1%, <nanocode_zstd::encode::sequences::SequenceCoder>... 19.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.2%, __memmove_evex_unaligned_erms 3.1%
- decode top 5 inputs: 9.7% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 32.6% cumulative (gate sample is more concentrated).
- compress files: pages.txt 36%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 63.5% of decode; Huff0 literals 4.3%; libc memcpy/memset 21.2%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 63.5% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 19.4% `__memmove_evex_unaligned_erms`
- 4.5% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 4.0% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.9% `__memset_evex_unaligned_erms`
- 1.4% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 19.8% `sequence.rs:657` - `*dst[at..]`
- 18.4% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 5.3% `sequence.rs:0` - inlined sequence loop
- 4.9% `sequence.rs:480` - `lit_raw = ll_entries[next_lit_index & index_mask];`
- 3.9% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.6% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.2% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 1.9% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`

Inner-loop budget from attributed lines: chunk copies 22.5%, bitstream 7.3%, FSE/state 19.3%, Vec/alloc 5.0%; libc memcpy/memset 20.2% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 23.3%, nanocode_zstd::sequence::write_chunk::<32: usize> 20.1%, <usize>::wrapping_sub 3.0%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 2.5%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.5%, <nanocode_zstd::entropy::bitstream::BitDStream>::reload 1.9%.

Sample objects: nzstd.abi3.so 75.8%, libc.so.6 21.4%, python3.13 2.7%.

## compress

Ranked: match search in `Matcher::block` is 66.0% of compress; sequence coding 19.7%; Huffman encode 3.7%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.0% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 19.7% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.7% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 3.3% `__memmove_evex_unaligned_erms`
- 0.8% `nanocode_zstd::encode::literals::write`
- 0.7% `<nanocode_zstd::encode::fse::CTable>::build`

Source lines (share of this role):

- 6.9% `matcher.rs:56` - `(position as u32) << 8 | (word >> 56) as u32`
- 6.3% `matcher.rs:66` - `(position as u32) << 8 | ((word >> 24) as u32 & 0xFF)`
- 5.0% `matcher.rs:374` - `long[slot] = entry(position, word);`
- 4.1% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.9% `matcher.rs:0` - inlined matcher loop
- 3.1% `index.rs:549` - shared core/alloc line
- 2.1% `fse.rs:355` - shared core/alloc line
- 1.9% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 46.3%, FSE+bit-writer 8.6%, sequence coding 4.0%, literals 0.5%, Vec/alloc 5.5%.

Inlined self time: nanocode_zstd::encode::matcher::fast 9.3%, <core::ops::range::RangeFrom<usize> as core::slice::i... 7.7%, nanocode_zstd::encode::matcher::double_fast::<true: b... 6.8%, nanocode_zstd::encode::matcher::compact_entry 5.9%, nanocode_zstd::encode::matcher::short_entry 5.9%, <usize>::wrapping_sub 3.4%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 58.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.4%, __memmove_evex_unaligned_erms 3.9%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 23.9%, nanocode_zstd::encode::matcher::read64 4.9%, <usize>::wrapping_sub 4.3%, core::ptr::write::<nanocode_zstd::encode::sequenc... 3.1%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 70.5%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.1%, __memmove_evex_unaligned_erms 1.9%, <alloc::vec::Vec<u8>>::reserve 0.7%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 15.0%, nanocode_zstd::encode::matcher::short_entry 12.5%, <core::ops::range::RangeFrom<usize> as core::slic... 7.0%, nanocode_zstd::encode::matcher::compact_entry 7.0%.

Sample objects: nzstd.abi3.so 93.2%, libc.so.6 3.9%, python3.13 2.7%.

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