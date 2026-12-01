# zstd hotspots

Current `mob/main` @ `fb2ca7f`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 118.5 ms | 60.8% | 218 |
| compress | 76.4 ms | 39.2% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 195.1 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 32.1 ms cum 29.4%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 31.8 ms cum 58.6%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 22.5 ms cum 79.2%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 22.3 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 25.6 ms cum 33.3%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.9 ms cum 56.5%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 17.2 ms cum 79.0%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.2 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 41.8 ms over 2, level 1 35.1 ms over 2.
Decode by drain: take each push 86.5 ms over 106, read each push 22.4 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 108.8 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 59.0 ms over 3, session2 17.9 ms over 1.

## targets, ranked by estimated gate ms

- 50.9 ms compress match search: Matcher::block 66.6% of compress; level 1 55.0%, level 3 68.1%
- 27.2 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 15.7 ms compress sequence coding: FSE state transitions and bit writer
- 15.0 ms decode bitstream: look_bits_fast/reload and bit reads
- 13.7 ms decode FSE/state: table reads and sequence state updates
- 3.6 ms decode Huff0 literals: literal table decode
- not a crate target: 33.2 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1897.7 ms, compress 281.2 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 59.2%, __memmove_evex_unaligned_erms 14.9%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.6%, __memset_evex_unaligned_erms 2.4%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 60.9%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.8%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.8%, __memmove_evex_unaligned_erms 2.7%
- decode top 5 inputs: 9.3% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 34.1% cumulative (gate sample is more concentrated).
- compress files: pages.txt 34%, session.jsonl 31%, source.tar 18%.

## decode

Ranked: the inlined sequence loop is 61.8% of decode; Huff0 literals 3.0%; libc memcpy/memset 25.4%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 61.8% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 23.4% `__memmove_evex_unaligned_erms`
- 4.0% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 2.8% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 2.0% `__memset_evex_unaligned_erms`
- 1.4% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 22.2% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 18.1% `sequence.rs:649` - `*dst[at..]`
- 8.0% `sequence.rs:0` - inlined sequence loop
- 5.8% `bitstream.rs:0` - sequence bitstream look/read
- 3.7% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 3.5% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 2.2% `bitstream.rs:86` - `self.bits_consumed += nb_bits;`
- 2.2% `sequence.rs:488` - `off_raw = of_entries[next_off_index];`

Inner-loop budget from attributed lines: chunk copies 23.0%, bitstream 12.6%, FSE/state 11.6%, Vec/alloc 0.8%; libc memcpy/memset 24.1% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences::<false: b... 19.7%, nanocode_zstd::sequence::write_chunk::<32: usize> 17.8%, nanocode_zstd::sequence::copy_match 3.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.1%, <nanocode_zstd::entropy::bitstream::BitDStream>::reload 2.1%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 1.6%.

Sample objects: nzstd.abi3.so 72.0%, libc.so.6 25.7%, python3.13 2.3%.

## compress

Ranked: match search in `Matcher::block` is 66.6% of compress; sequence coding 20.5%; Huffman encode 2.5%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 66.6% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.5% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 2.5% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.5% `__memmove_evex_unaligned_erms`
- 1.3% `nanocode_zstd::encode::literals::write`
- 1.0% `<alloc::vec::Vec<u8>>::reserve`

Source lines (share of this role):

- 6.2% `matcher.rs:0` - inlined matcher loop
- 5.0% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 4.8% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 4.0% `matcher.rs:46` - `position as u64 | (word << 32)`
- 3.9% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 2.8% `index.rs:549` - shared core/alloc line
- 2.5% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.4% `matcher.rs:25` - `u64::from_le_bytes(*word)`

Attributed budget: matcher 46.2%, FSE+bit-writer 6.3%, sequence coding 4.7%, literals 0.8%, Vec/alloc 8.8%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 16.8%, nanocode_zstd::encode::matcher::fast 9.7%, <core::ops::range::RangeFrom<usize> as core::slice::i... 6.3%, <usize>::wrapping_sub 3.4%, nanocode_zstd::encode::matcher::read64 3.1%, <nanocode_zstd::encode::matcher::Emitter>::offset_base 3.1%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 55.0%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.6%, <nanocode_zstd::encode::huffman::Huffman>::encode 5.8%, __memmove_evex_unaligned_erms 4.4%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 22.5%, nanocode_zstd::encode::matcher::entry 9.6%, <usize>::wrapping_sub 5.0%, nanocode_zstd::encode::matcher::read64 4.6%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 68.1%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 21.9%, __memmove_evex_unaligned_erms 1.4%, <nanocode_zstd::encode::huffman::Huffman>::encode 0.6%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 24.7%, <core::ops::range::RangeFrom<usize> as core::slic... 7.1%, nanocode_zstd::encode::matcher::common 4.7%, nanocode_zstd::encode::matcher::compact_entry 4.7%.

Sample objects: nzstd.abi3.so 95.0%, libc.so.6 2.8%, python3.13 2.2%.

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