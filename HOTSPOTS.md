# zstd hotspots

Current `mob/main` @ `35777ba`, gate timing sample (`inputs[::8]`, 492 inputs), best of 41 rounds.

| role | time | share | inputs |
| --- | ---: | ---: | ---: |
| decode | 117.7 ms | 61.2% | 218 |
| compress | 74.5 ms | 38.7% | 4 |
| header | 0.2 ms | 0.1% | 270 |
| total | 192.3 ms | | 492 |

## input concentration

Cumulative share is of each role's summed per-input best times.

- decode 30.7 ms cum 29.9%: `frames.bin` 23365257..25836664, chunk 1000, drain 0
- decode 28.9 ms cum 58.1%: `frames.bin` 23365257..25836664, chunk 131075, drain 0
- decode 21.4 ms cum 79.0%: `frames.bin` 20655864..23365257, chunk 131075, drain 0
- decode 21.3 ms cum 99.7%: `frames.bin` 23365257..25836664, chunk 65536, drain 8192
- compress 24.4 ms cum 32.3%: `session.jsonl` 0..4000000, level 3, dict none
- compress 17.4 ms cum 55.4%: `session.jsonl` 0..4000000, level 1, dict session2
- compress 17.0 ms cum 77.9%: `session.jsonl` 0..4000000, level 1, dict none
- compress 16.7 ms cum 100.0%: `source.tar` 0..4000000, level 3, dict none

Compress by level: level 3 41.1 ms over 2, level 1 34.4 ms over 2.
Decode by drain: take each push 81.2 ms over 106, read each push 21.3 ms over 23, take at end 0.1 ms over 89.
Decode by input chunk: bounded chunks 102.5 ms over 118, whole input 0.1 ms over 89, single byte 0.0 ms over 11.
Compress by dictionary: none 58.1 ms over 3, session2 17.4 ms over 1.

## targets, ranked by estimated gate ms

No perf attribution available; only role and input timings are shown.

## full corpus cross-check

All 3936 inputs, best of 2 round: decode 1839.7 ms, compress 279.5 ms.
- decode: nanocode_zstd::sequence::decode_and_execute_seque... 60.4%, __memmove_evex_unaligned_erms 14.1%, nanocode_zstd::entropy::huff0::decompress_4x_usin... 8.3%, <nanocode_zstd::streaming::StreamingDecoder>::read 2.0%
- compress: <nanocode_zstd::encode::matcher::Matcher>::block 62.6%, <nanocode_zstd::encode::sequences::SequenceCoder>... 20.1%, __memmove_evex_unaligned_erms 3.1%, <nanocode_zstd::encode::huffman::Huffman>::encode 2.9%
- decode top 5 inputs: 9.1% cumulative (gate sample is more concentrated).
- decode files: frames.bin 100%, random.bin 0%.
- compress top 5 inputs: 33.3% cumulative (gate sample is more concentrated).
- compress files: pages.txt 37%, session.jsonl 29%, source.tar 17%.

## decode

No perf attribution available; timing-only profile.

## compress

Ranked: match search in `Matcher::block` is 63.3% of compress; sequence coding 20.9%; Huffman encode 3.6%.
Within the matcher, `common()` byte comparison, wide reads, hash/tag
updates and table probes are the repeated work.

Functions (self time, share of this role):

- 63.3% `<nanocode_zstd::encode::matcher::Matcher>::block`
- 20.9% `<nanocode_zstd::encode::sequences::SequenceCoder>::write`
- 3.6% `<nanocode_zstd::encode::huffman::Huffman>::encode`
- 2.7% `__memmove_evex_unaligned_erms`
- 1.8% `<alloc::vec::Vec<u8>>::reserve`
- 1.4% `nanocode_zstd::encode::literals::write`

Source lines (share of this role):

- 5.6% `matcher.rs:0` - inlined matcher loop
- 5.3% `uint_macros.rs:2719` - integer primitive, caller-attributed (hash/mul)
- 4.5% `matcher.rs:514` - `let short_slot = hash_window(word, bytes, short_log) & short_mask;`
- 3.8% `matcher.rs:46` - `position as u64 | (word << 32)`
- 3.6% `matcher.rs:537` - `8 + common(data, long_candidate + 8, position + 8, end),`
- 3.1% `matcher.rs:58` - `position as u32 | ((word >> 32) as u32 & 0xFF00_0000)`
- 3.0% `index.rs:544` - slice bounds/pointer work in chunk copy
- 3.0% `index.rs:549` - shared core/alloc line

Attributed budget: matcher 39.9%, FSE+bit-writer 7.3%, sequence coding 2.7%, literals 1.0%, Vec/alloc 9.6%.

Sample objects: nzstd.abi3.so 94.4%, libc.so.6 3.1%, python3.13 2.3%.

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