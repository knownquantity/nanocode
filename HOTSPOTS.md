# zstd hotspots

Current `mob/main` @ `04435e5`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 92.3 ms | 54.5% | 218 |
| compress | 76.8 ms | 45.4% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 169.3 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 26.5 ms cum 29.4%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 21.6 ms cum 53.5%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 21.1 ms cum 77.0%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 20.4 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- compress 23.8 ms cum 31.8%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.8 ms cum 55.6%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 17.4 ms cum 78.8%: `session.jsonl` 0..4000000, level 1, dict none
- compress 15.9 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 39.7 ms over 2, level 1 35.2 ms over 2.
Decode by drain: take each push 63.3 ms over 106, read each push 26.5 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 89.8 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 57.0 ms over 3, session2 17.8 ms over 1.

## targets, ranked by estimated gate ms

- 50.9 ms compress match search: Matcher::block 66.2% of compress; level 1 57.4%, level 3 69.2%
- 21.7 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 16.8 ms decode FSE/state: table reads and sequence state updates
- 14.8 ms compress sequence coding: FSE state transitions and bit writer
- 7.5 ms decode bitstream: look_bits_fast/reload and bit reads
- 4.3 ms decode Huff0 literals: literal table decode
- not a crate target: 22.3 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1679.0 ms, compress 284.4 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.2%, __memmove_evex_unaligned_erms 13.8%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.0%, __memset_evex_unaligned_erms 2.1%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 63.6%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.9%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.6%, __memmove_evex_unaligned_erms 2.6%
- decode top 5 inputs: 9.2% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.7% cumulative (gate sample is more concentrated).
- compress files: pages.txt 36%, session.jsonl 30%, source.tar 17%.

## decode

Ranked: the inlined sequence loop is 64.2% of decode; Huff0 literals 4.7%; libc memcpy/memset 21.2%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 64.2% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.9% `__memmove_evex_unaligned_erms`
- 3.9% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 3.8% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.3% `__memset_evex_unaligned_erms`
- 1.3% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 20.8% `sequence.rs:665` - `*dst[at..]`
- 17.9% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 6.2% `sequence.rs:0` - inlined sequence loop
- 3.3% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.0% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 2.2% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.1% `libc.so.6 memset-vec-unaligned-erms.S:326` - shared core/alloc line
- 2.0% `sequence.rs:536` - `if literal_end > literals_len {`

Inner-loop budget from attributed lines: chunk copies 23.6%, bitstream 8.1%, FSE/state 18.2%, Vec/alloc 2.6%; libc memcpy/memset 20.0% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 24.1%, nanocode_zstd::sequence::write_chunk::<32: usize> 16.4%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 3.0%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.5%, <nanocode_zstd::entropy::bitstream::BitDStream>::skip... 1.9%, <[u8]>::first_chunk::<32: usize> 1.9%.

Sample objects: nzstd.abi3.so 75.8%, libc.so.6 21.6%, python3.13 2.5%.

## compress

Ranked: match search in `Matcher::block` is 66.2% of compress; sequence coding 19.3%; Huffman encode 2.6%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.2% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 19.3% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.8% `__memmove_evex_unaligned_erms`
- 2.6% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.8% `nanocode_zstd::encode::literals::write`
- 0.9% `<nanocode_zstd::encode::fse::CTable>::build`

Source lines (share of this role):

- 6.0% `matcher.rs:56` - `(position as u32) << 8 | (word >> 56) as u32`
- 5.0% `matcher.rs:66` - `(position as u32) << 8 | ((word >> 24) as u32 & 0xFF)`
- 4.8% `matcher.rs:374` - `long[slot] = entry(position, word);`
- 4.1% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.3% `matcher.rs:0` - inlined matcher loop
- 2.3% `matcher.rs:25` - `u64::from_le_bytes(*word)`
- 2.3% `matcher.rs:544` - `&& read32(data, short_candidate) == word as u32`
- 2.2% `matcher.rs:597` - `let previous = position - 1;`

Attributed budget: matcher 50.6%, FSE+bit-writer 7.2%, sequence coding 5.1%, literals 1.2%, Vec/alloc 7.3%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 13.3%, nanocode_zstd::encode::matcher::fast 12.4%, nanocode_zstd::encode::matcher::compact_entry 6.3%, nanocode_zstd::encode::matcher::short_entry 5.4%, nanocode_zstd::encode::matcher::common 3.9%, <usize>::wrapping_sub 3.3%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 57.4%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 18.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 7.0%, __memmove_evex_unaligned_erms 5.1%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 27.5%, <usize>::wrapping_sub 4.4%, nanocode_zstd::encode::matcher::common8 3.8%, nanocode_zstd::encode::matcher::hash_window 3.8%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 69.2%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.3%, __memmove_evex_unaligned_erms 1.4%, <alloc::vec::Vec<u8>>::reserve 0.7%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 25.7%, nanocode_zstd::encode::matcher::short_entry 8.6%, nanocode_zstd::encode::matcher::compact_entry 7.5%, nanocode_zstd::encode::matcher::common 4.3%.

Sample objects: nzstd.abi3.so 93.2%, libc.so.6 4.3%, python3.13 2.3%.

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