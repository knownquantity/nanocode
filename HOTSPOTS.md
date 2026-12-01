# zstd hotspots

Current `mob/main` @ `7417e2c`, gate timing sample (`inputs[::8]`, 492 inputs), best of 21 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 135.8 ms | 60.4% | 218 |
| compress | 89.0 ms | 39.6% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 224.9 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 37.0 ms cum 29.2%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 35.3 ms cum 57.1%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 31.0 ms cum 81.6%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- decode 23.0 ms cum 99.8%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- compress 27.8 ms cum 32.5%: `session.jsonl` 0..4000000, level 3, dict none
- compress 20.3 ms cum 56.2%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 19.6 ms cum 79.1%: `session.jsonl` 0..4000000, level 1, dict none
- compress 17.8 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 45.7 ms over 2, level 1 39.8 ms over 2.
Decode by drain: take each push 95.4 ms over 106, read each push 31.0 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 126.4 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 65.2 ms over 3, session2 20.3 ms over 1.

## targets, ranked by estimated gate ms

- 55.1 ms compress match search: Matcher::block 61.9% of compress; level 1 54.3%, level 3 65.4%
- 29.4 ms decode chunk copies: write_chunk/read_chunk, slice indexing and copy loops
- 22.8 ms decode FSE/state: table reads and sequence state updates
- 18.1 ms compress sequence coding: FSE state transitions and bit writer
- 14.8 ms decode bitstream: look_bits_fast/reload and bit reads
- 5.6 ms decode Huff0 literals: literal table decode
- not a crate target: 31.7 ms decode wrapper/PyBytes copies outside the crate.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 2144.8 ms, compress 331.7 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 61.2%, __memmove_evex_unaligned_erms 14.0%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 7.8%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.1%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 58.2%, <nanocode_zstd::encode::sequences::SequenceCoder>... 21.4%, __memmove_evex_unaligned_erms 4.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 3.2%
- decode top 5 inputs: 9.8% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 32.3% cumulative (gate sample is more concentrated).
- compress files: pages.txt 37%, session.jsonl 30%, source.tar 16%.

## decode

Ranked: the inlined sequence loop is 65.8% of decode; Huff0 literals 4.1%; libc memcpy/memset 20.8%, mostly wrapper output copies.
The chunk copy in `write_chunk` is the largest single source line.

Functions (self time, share of this role):

- 65.8% `nanocode_zstd::sequence::decode_and_execute_sequences_unified`
- 18.9% `__memmove_evex_unaligned_erms`
- 3.3% `<nanocode_zstd::xxhash::Xxh64State>::update`
- 3.1% `nanocode_zstd::entropy::huff0::decompress_4x_using_dtable`
- 1.9% `__memset_evex_unaligned_erms`
- 1.2% `nanocode_zstd::entropy::fse::build_sequence_dtable_direct`

Source lines (share of this role):

- 17.8% `libc.so.6 memmove-vec-unaligned-erms.S:660` - shared core/alloc line
- 17.0% `sequence.rs:592` - `*dst[at..]`
- 6.2% `sequence.rs:0` - inlined sequence loop
- 4.0% `bitstream.rs:75` - `(self.bit_container << (self.bits_consumed & reg_mask))`
- 3.5% `bitstream.rs:0` - sequence bitstream look/read
- 3.0% `index.rs:544` - slice bounds/pointer work in chunk copy
- 2.6% `uint_macros.rs:2758` - integer primitive, caller-attributed
- 1.8% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)

Inner-loop budget from attributed lines: chunk copies 21.7%, bitstream 10.9%, FSE/state 16.8%, Vec/alloc 4.5%; libc memcpy/memset 19.4% (mostly wrapper).

Inlined self time: nanocode_zstd::sequence::execute_sequences 26.1%, nanocode_zstd::sequence::write_chunk::<32: usize> 14.4%, <nanocode_zstd::entropy::bitstream::BitDStream>::look... 4.7%, <usize>::wrapping_sub 3.1%, <core::ops::range::RangeFrom<usize> as core::slice::i... 2.3%, nanocode_zstd::entropy::fse::raw_entry_nb_bits 1.9%.

Sample objects: nzstd.abi3.so 76.7%, libc.so.6 21.1%, python3.13 2.2%.

## compress

Ranked: match search in `Matcher::block` is 61.9% of compress; sequence coding 20.4%; Huffman encode 4.0%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 61.9% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.4% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 4.1% `__memmove_evex_unaligned_erms`
- 4.0% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 1.6% `<nanocode_zstd::encode::bits::BitWriter>::push`
- 1.3% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.0% `matcher.rs:0` - inlined matcher loop
- 4.6% `matcher.rs:71` - `if difference != 0 {`
- 4.5% `matcher.rs:477` - `let short_slot = hash(word, bytes, short_log) & short_mask;`
- 4.4% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 3.9% `matcher.rs:500` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.8% `matcher.rs:41` - `position as u64 | ((word as u32 as u64) << 32)`
- 2.6% `fse.rs:357` - FSE encoder state transition
- 2.5% `matcher.rs:36` - `((word << (64 - 8 * bytes)).wrapping_mul(HASH_MULTIPLIER) >> (64 - lo...`

Attributed budget: matcher 42.6%, FSE+bit-writer 8.2%, sequence coding 4.5%, literals 0.8%, Vec/alloc 7.9%.

Inlined self time: nanocode_zstd::encode::matcher::double_fast::<true: b... 13.7%, nanocode_zstd::encode::matcher::fast 9.3%, nanocode_zstd::encode::matcher::common 7.0%, <core::ops::range::RangeFrom<usize> as core::slice::i... 3.9%, nanocode_zstd::encode::matcher::entry 3.4%, nanocode_zstd::encode::matcher::hash 2.3%.

Level 1 self time: <nanocode_zstd::encode::matcher::Matcher>::block 54.3%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 17.0%, <nanocode_zstd::encode::huffman::Huffman>::encode 7.2%, __memmove_evex_unaligned_erms 7.1%.
Level 1 inline: nanocode_zstd::encode::matcher::fast 12.9%, nanocode_zstd::encode::matcher::common 7.2%, nanocode_zstd::encode::matcher::entry 6.8%, <core::ops::range::RangeFrom<usize> as core::slic... 4.2%.

Level 3 self time: <nanocode_zstd::encode::matcher::Matcher>::block 65.4%, <nanocode_zstd::encode::sequences::SequenceCoder>::write 20.1%, __memmove_evex_unaligned_erms 2.6%, <nanocode_zstd::encode::bits::BitWriter>::push 1.7%.
Level 3 inline: nanocode_zstd::encode::matcher::double_fast::<tru... 27.1%, <core::ops::range::RangeFrom<usize> as core::slic... 6.7%, nanocode_zstd::encode::matcher::common 5.7%, nanocode_zstd::encode::matcher::hash 4.0%.

Sample objects: nzstd.abi3.so 93.3%, libc.so.6 4.4%, python3.13 2.1%.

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