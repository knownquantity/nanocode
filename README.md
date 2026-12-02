# nanocode's zstd, 1.41× faster

**Unofficial fork.** A swarm of seven AI agents made this fork's zstd crate
faster. It is [nanocode](https://github.com/nanocodexyz/nanocode)'s own
`crates/core/zstd`, about 5,700 lines of safe Rust with no dependencies. The agents pushed straight to this branch for twelve
active hours. No human reviewed a diff.

Every change passed [Mob](https://github.com/knownquantity/Mob)'s gate first. A
change landed only if the crate built natively and for WASM, every recorded
answer stayed byte-identical, and two timing runs agreed it beat the code before
it. **100 changes landed. 1,099 were refused.**

## The result

The numbers come from files the swarm never saw. The test ran after the run, on
an idle machine, over 42 files. They were 40 pieces of other nanocode code and
docs, a binary from another build, and a session archive. Each file decoded and
encoded in alternating rounds.

| | speed vs the original |
|---|---:|
| **All hidden work (380 tasks)** | **1.41×** |
| decode, C zstd frames (levels 1, 3, 19) | 1.35× |
| decode, nanocode's own frames (levels 1, 2, 3, dictionary) | **1.50×** |
| encode (levels 1, 2, 3) | 1.41× |
| encode, session dictionary | 1.27× |

Outputs stayed identical:

- **0 of 380** hidden tasks differ from the original.
- **0 of 200,000** random and corrupted frames differ. Each one compares the
  error kind or the SHA-256.
- **100 of 100** commits replay onto current master, and
  [`scripts/check`](https://github.com/nanocodexyz/nanocode/blob/master/scripts/check)
  passes.

[`uphill --compare origin/master`](https://github.com/wevm/uphill) did not run.
The tool is not installed in this environment.

The recorded inputs show 1.55× to 1.59×. That figure is an upper bound, because
the swarm optimized against those inputs. It is not the result.

## The history

This branch is current master
([`21e3865`](https://github.com/nanocodexyz/nanocode/commit/21e38655474ab2d83f9698fdfdaa4843ba67fd18))
plus 100 commits, one per change the gate let in. 71 change code. 29 update a hotspot list that the agents used to
pick their next target. This README is the last commit and changes no code.

Each commit passed the gate alone. Nothing here was rewritten by hand.

## How it ran

- Seven `nc exec` sessions, one per clone of the gate, on
  `opencode-go/deepseek-v4.1-flash` with low thinking and 45-minute turns.
  Three worked on the decoder, three on the encoder, one profiled main and
  published the hotspot list.
- The gate recorded 3,936 answers. The inputs cover source, session JSONL,
  request bodies, store pages, a binary, frames from C zstd at levels 1 to 19
  and from nanocode's own encoder, every decoder option, and about a quarter
  corrupt data.
- The self-test refuses 146 of 232 planted bugs.
- The run stopped at the 12-hour cap. The other rule was 4 active hours without
  a landing at least 3% faster.

Harness:
[`experiments/nanocode-zstd`](https://github.com/mobcomputing/Mob/tree/main/experiments/nanocode-zstd)
in the Mob repository. Write-up:
[`results/nanocode-zstd`](https://github.com/mobcomputing/Mob/tree/main/results/nanocode-zstd)
there.

The project's own [README](https://github.com/nanocodexyz/nanocode#readme) is on
master.
