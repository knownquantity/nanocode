# zstd hotspots

Current `mob/main` @ `4381fa0`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 94.2 ms | 56.9% | 218 |
| compress | 71.1 ms | 43.0% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 165.5 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 23.8 ms cum 28.8%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 20.1 ms cum 53.3%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 19.4 ms cum 76.8%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 18.8 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 22.5 ms cum 32.0%: `session.jsonl` 0..4000000, level 3, dict none
- compress 16.6 ms cum 55.5%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 16.4 ms cum 78.7%: `session.jsonl` 0..4000000, level 1, dict none
- compress 15.0 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 37.5 ms over 2, level 1 33.0 ms over 2.
Decode by drain: take each push 58.5 ms over 106, read each push 23.8 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 82.3 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 53.9 ms over 3, session2 16.6 ms over 1.

## targets, ranked by estimated gate ms

- 48.0 ms compress match search: Matcher::block 67.4% of compress; level 1 57.0%, level 3 68.9%
- 21.4 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 16.7 ms decode FSE/state: table reads and sequence state updates
- 12.6 ms compress sequence coding: FSE state transitions and bit writer
- 6.5 ms decode bitstream: look_bits_fast/reload and bit reads
- 3.6 ms decode Huff0 literals: literal table decode
- not a crate target: 21.8 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1600.9 ms, compress 269.8 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.7%, __memmove_evex_unaligned_erms 12.7%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.9%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.4%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.6%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.1%, __memmove_evex_unaligned_erms 3.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.9%
- decode top 5 inputs: 9.1% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.1% cumulative (gate sample is more concentrated).
- compress files: pages.txt 35%, session.jsonl 31%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.2% of decode; Huff0 literals 3.8%; libc memcpy/memset 19.8%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.2% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.4% `__memmove_evex_unaligned_erms`
- 4.6% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.2% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.8% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`
- 1.4% `__memset_evex_unaligned_erms`

Source lines (share of this role):

- 19.6% `sequence.rs:657` - `*dst[at..]`
- 17.2% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.5% `sequence.rs:0` - inlined sequence loop
- 4.2% `sequence.rs:480` - `lit_raw = ll_entries[next_lit_index & index_mask];`
- 3.8% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.7% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 2.7% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.4% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`

Inner-loop budget from attributed lines: chunk copies 22.7%, bitstream 6.9%, FSE/state 17.8%, Vec/alloc 5.0%; libc memcpy/memset 18.4% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 27.6%, nanocode_zstd::sequence::write_chunk::<32: usize> 15.1%, <usize>::wrapping_sub 2.5%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 2.5%, nanocode_zstd::sequence::copy_literals 1.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 1.4%.

Sample objects: nzstd.abi3.so 76.9%, libc.so.6 20.2%, python3.13 2.9%.

## compress

Ranked: match search in `Matcher::block` is 67.4% of compress; sequence coding 17.7%; Huffman encode 2.9%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 67.4% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 17.7% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.3% `__memmove_evex_unaligned_erms`
- 2.9% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.4% `nanocode_zstd::encode::literals::write`
- 0.7% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 5.9% `matcher.rs:66` - `(position as u32) << 8 | ((word >> 24) as u32 & 0xFF)`
- 5.5% `matcher.rs:56` - `(position as u32) << 8 | (word >> 56) as u32`
- 5.3% `matcher.rs:374` - `long[slot] = entry(position, word);`
- 4.2% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.1% `matcher.rs:0` - inlined matcher loop
- 2.6% `matcher.rs:25` - `u64::from_le_bytes(*word)`
- 2.5% `index.rs:549` - shared core/alloc line
- 2.4% `fse.rs:356` - `pub(crate) fn build_offset_sequence_dtable_from(`

Attributed budget: matcher 46.3%, FSE+bit-writer 6.1%, sequence coding 3.8%, literals 1.1%, Vec/alloc 7.0%.

Inlined self time: nanocode_zstd::encode::matcher::fast 15.8%, nanocode_zstd::encode::matcher::double_fast::<true: b... 11.5%, nanocode_zstd::encode::matcher::short_entry 8.1%, nanocode_zstd::encode::matcher::compact_entry 4.6%, <core::ops::range::RangeFrom<usize> as core::slice::i... 4.3%, nanocode_zstd::encode::matcher::common 3.1%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 57.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 17.7%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.8%, __memmove_evex_unaligned_erms 5.5%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 25.6%, <usize>::wrapping_sub 5.6%, nanocode_zstd::encode::matcher::read64 5.0%, nanocode_zstd::encode::matcher::common8 3.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 68.9%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.8%, __memmove_evex_unaligned_erms 1.5%, <alloc::vec::Vec<u8>>::reserve 0.9%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 12.9%, nanocode_zstd::encode::matcher::short_entry 12.4%, <core::ops::range::RangeFrom<usize> as core::slic... 7.2%, nanocode_zstd::encode::matcher::compact_entry 5.3%.

Sample objects: nzstd.abi3.so 92.9%, libc.so.6 4.9%, python3.13 2.1%.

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