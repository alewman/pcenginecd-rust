<!-- SPDX-License-Identifier: MIT -->
# Status

The gate is `scripts/ladder.sh` (added 2026-12-02), wrapping [ladder.md](ladder.md)'s rungs:
`scripts/check.sh` (`cargo fmt --check`, clippy `-D warnings`, the library for wasm32, with the
1.93.1 toolchain), `cargo test --release` (rung 1), the lockstep of the probe card's cases and the
System Card (rungs 2 to 4) and then of the six discs one at a time (rung 5), as
`scripts/lockstep_cd.py` from `external/refcache`, `scripts/switch_effect_cd.py` (rung 3), the
save-state unit tests, round trip and run-ahead pass (rung 6), and with `--faults` the seeded
faults (rung 7), which pass when every fault is caught. It stops at the first failure. It needs
the reference (`scripts/fetch_reference.sh`), a checkout of pcengine-rust at the revision
`Cargo.toml` names, `SYSCARD` (the System Card image), `LIBCD` (the directory of the discs' CHDs)
and `chdman`.

## Where it stands (2026-12-22, `e9282cb`)

The Rust transcription of pcenginecd-python, an add-on crate to pcengine-rust. Every check here
compares it with the Python reference: none is evidence about the hardware, and nothing ran on a
real console. Main is `e9282cb`, the commit of the last full run, and equals GitHub's main. The
rows of 2026-12-22 were run that day in a worktree of this commit plus this documentation pass
(documents only); the others are quoted from the dated sections below and were not rerun.

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| Unit tests and the README's example | `cargo test --release` | 124 pass (122 tests and the 2 documentation examples; the README's is the new one) | `e9282cb` + this pass, 2026-12-22, rustc 1.93.1 |
| The README's example on a real card and disc | the example as `src/main.rs` of a scratch crate, on the Super CD-ROM² System v3.0 card (read in place) and the cue/BIN of Insanity (USA) (Unl) | exit 0 in under a second; `frame.ppm`, 341 x 242, is byte for byte the picture pcenginecd-python's README example wrote at `d554885` on the same inputs, 60 frames | `e9282cb` + this pass, 2026-12-22 |
| Format, lint, the wasm32 library | `scripts/check.sh` | PASS | `e9282cb`, 2026-12-07 |
| Lockstep with the reference | `scripts/ladder.sh --faults`, rungs 2 to 5 | 56 of 56 cases identical: 50 probe and System Card cases, 6 discs of 3,000 frames with audio | `e9282cb`, 2026-12-07 |
| Every switch changes the trace | rung 3 | 48 cases checked | `e9282cb`, 2026-12-07 |
| Save states | rung 6 | 10 unit tests; 5 of 5 runs | `e9282cb`, 2026-12-07 |
| Seeded faults | rung 7 | 72 caught, 0 missed | `e9282cb`, 2026-12-07 |
| Continuous integration on GitHub | `.github/workflows/ci.yml`: fmt, clippy, `cargo test`, wasm32 | success | `e9282cb`, run of 2026-12-08 |

The last disc results are the six discs of rung 5 (Ryuuko no Ken, Mad Stalker and Ginga Fukei
Densetsu Sapphire with the Arcade Card, and three more: [ladder.md](ladder.md)), 6 of 6
identical to the reference on 2026-12-07. No collection of discs has been run.

**Not rerun on 2026-12-22, and why that is safe.** The ladder takes hours and needs the six
discs. `git diff e9282cb docs-2026-12-22 --stat` is Markdown files only; the one of them that
is compiled is the README (its example is a documentation test, which `cargo test` ran above).
The speed table in [manual.md](manual.md) is from the build (2026-11-12 or 13, undated there,
before the base board's later changes): not remeasured, so read it as scale only.

### Upstream and downstream

| What | Commit | Read from |
| --- | --- | --- |
| pcengine-rust, the base board (and through it huc6280-rust, huc6270-rust) | `2dc5e94` | `Cargo.toml` |
| pcenginecd-python, the reference | `ee2fa66` | `scripts/fetch_reference.sh` |
| pcengine-python, huc6280-python, 6502-python, what the reference runs on in the gate | `4fd534c`, `03d1247`, `58d6d32` | `scripts/fetch_reference.sh` |
| play-pce, the browser player, depends on this crate at | `8209126` | its manifest |

**Waiting to travel.** pcenginecd-python's main is `d554885`. Since `ee2fa66` it gained CHD
reading (`14f0af8`, 2026-12-07) and two repins of its base board (to the video chip in its own
core; its record says no output changed). This crate does not read CHDs on main: the local
branch `chd` does. The gate's pcengine-python pin (`4fd534c`) is behind the reference's own
(`b1e02a0`), and pcengine-rust's main has moved past `2dc5e94`: a repin with a full ladder run
is owed when those are wanted. play-pce's pin is three commits behind main (`188ec73`,
`f70879c`, `e9282cb`).

### Branches

`main`; `docs-2026-12-22` (this documentation pass, local); `chd` (local, two commits on
`f70879c`, so before the repin `e9282cb`: `126d1e3`, a CHD read in place through chd-rust, `Disc::from_chd_path`; `e52bf57`,
its status note recording rung 5's six discs read from their CHDs, 6 of 6 identical). Not
merged: it is not described further here because it is not on main.

### Owed

- The `chd` branch: merge or record why not (chd-rust would have to be public for a reader).
- The repins above, with a ladder run.
- Comments that point at README sections which moved to [manual.md](manual.md) on 2026-12-22:
  `scripts/ladder.sh` line 3 (README "How it is proven") and `.github/workflows/ci.yml` line 6
  ("runs by hand (README)"). Still true in substance; a code pass should repoint them.
- `scripts/fetch_reference.sh`'s header still says two reference commits "are local until"
  pushed; both are on GitHub.
- The subchannel Q stream waits for the reference.

## 2026-12-07: repinned to pcengine-rust `2dc5e94` (the VDC in its own crate, huc6270-rust)

**The base board** moved from pcengine-rust `81a742b` to `2dc5e94`: the HuC6270 moved to its own
crate huc6270-rust `c9370fc` with its history (Aubrey 2026-12-07: "extract the HuC6270"),
re-exported as `pcengine_rust::vdc`; nothing else in the base changed (`scripts/pce_trace.py`, part
of the cache key, is the same). **The reference is unchanged** (pcenginecd-python `ee2fa66` on
pcengine-python `4fd534c`), so every case reads from the 2026-12-04 cache: the gate shows the Rust
side alone. The run was made in a worktree holding that cache and its reference checkouts (the
main checkout's `external/` still holds the 2026-12-02 ones), with the probe card and synthetic
discs the gate's scripts made there.

`source ../pcengine-rust/scratch/local-github.env; SYSCARD=... LIBCD=... PCENGINE_RUST=../pcengine-rust
JOBS=2 nice taskset -c 0-19,21-31 scripts/ladder.sh --faults` (the Super CD-ROM² System v3.0 card,
SHA-1 `79f5ff55…`), 2026-12-07: check PASS (fmt, clippy, wasm32); `cargo test` 124 tests pass;
**50 of 50** probe and System Card cases and **6 of 6 discs identical** (3,000 frames each, audio
included); 48 cases checked by the switch rung; save states 10 unit tests and 5 of 5 runs;
**72 faults caught, 0 missed**.

## 2026-12-04: socket 5's `next_due`, repinned to pcengine-rust `81a742b` and pcenginecd-python `ee2fa66`

**The base board** moved from pcengine-rust `d37a0fb` to `81a742b` (`8cd7a58`: socket 5's
`PortDevice::next_due`, transcribed from pcengine-python `7b17f76`; the board catches a port
device up at the first advance that reaches its answer, before an access to its pages and before
a reset; `None`, the default, keeps every cycle). **The reference** moved from pcenginecd-python
`0b55419` to `ee2fa66` (`a5ebf53`: `CdUnit.next_due`, the unit's soonest event, `NEVER` when none)
on pcengine-python `4fd534c`; huc6280-python `03d1247` and 6502-python `58d6d32` as before.
`188ec73` transcribes `CdUnit::next_due` and the reference's test (`tests/next_due.rs`: a
scripted drive, DMA, ADPCM and CD-DA session through the board, honoured against the unit
wrapped to answer `None`), with four seeded faults. Until the new commits are on GitHub, cargo
and `scripts/fetch_reference.sh` take them from the sibling clones
(`../pcengine-rust/scratch/local-github.env`; `PCENGINECD_PYTHON` and `PCENGINE_PYTHON` set to
the local clones).

**The reference cache** was rebuilt in a fresh `external/refcache` (in a worktree; the 2026-12-02
cache stays in the main checkout). All 56 new traces, the six discs included, are byte-identical
to the 2026-12-02 ones: the reference with the unit's answer honoured gives the traces the
every-cycle reference gave. (The discs' CHDs were made again with chdman 0.285 from the Redump
images; their traces being identical says they hold the same data.)

`source ../pcengine-rust/scratch/local-github.env; SYSCARD=... LIBCD=... JOBS=8 nice taskset -c
0-19,21-31 scripts/ladder.sh --faults` (the Super CD-ROM² System v3.0 card, SHA-1
`79f5ff55…bd1f56a2c`; rustc 1.93.1, the reference on PyPy 7.3.20), 2026-12-04, at `188ec73`, log
`external/logs/ladder-2026-12-04.log` (not committed; the first run's, which missed one fault, is
`ladder-2026-12-04-first.log`):

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings`, the wasm32 library | clean, built |
| `cargo test --release` (rung 1) | 124 tests pass |
| 2-4 | 50 of 50 cases identical |
| 5 | 6 of 6 discs identical (3,000 frames each, audio included) |
| 3 | 48 cases checked; every switch changes the trace |
| 6 | `tests/state.rs` 10 pass; 5 of 5 runs: a loaded run continues the same, run-ahead equal |
| 7 | 72 caught, 0 missed ([seeded-faults.md](seeded-faults.md)) |

Ladder passed (exit 0). In all **56 of 56 cases identical**. Execution fidelity only: nothing ran
on a real console.

## 2026-12-02: repinned to pcengine-rust `d37a0fb` and pcenginecd-python `0b55419`

**The base board** moved from pcengine-rust `655c479` to `d37a0fb` (its repin to
pcengine-python `62d878c` and huc6280-rust `4e6747d`, and its new `scripts/ladder.sh`):
`git diff 655c479 d37a0fb -- src` is empty, and its `scripts/pce_trace.py` and `lockstep.py`,
which the gate imports, are unchanged. The core under it moved from huc6280-rust `1bb840d` to
`4e6747d` (a doc comment). Until those commits are on GitHub, cargo fetches them from the sibling
clones with `../pcengine-rust/scratch/local-github.env` sourced (git's `insteadOf`; the pins are
tested exactly as written).

**The reference** moved from pcenginecd-python `54b3446` to `0b55419` (a script path in
`beetle_press.py`, an issue note, and the repin of its pcengine-python to `2a3768f`; no `src`
change), and the gate's frame with it: pcengine-python `2a3768f`, huc6280-python `03d1247`,
6502-python `58d6d32`. `git diff -- src` between the old and new pins is empty for all four.

**The reference cache** is keyed by the four reference commits, so the repin needs new traces.
The old cache was moved aside to `external/refcache-54b3446` (not deleted) and the run
regenerated `external/refcache` (two of the six discs' traces were filled beforehand by a second
`lockstep_cd.py --reference-only` process, log `external/logs/fill-discs-2026-12-02.log`). All 56
new traces are byte-identical to traces in the old cache (case by case, the key suffix aside):
the reference's behaviour did not move. (The old cache holds two traces for each of the seven
System Card cases, of 2026-11-19 and 2026-11-21 under different keys; the new ones equal the
2026-11-19 ones. The other set was made with inputs this run did not use; not looked into.)

`source ../pcengine-rust/scratch/local-github.env; SYSCARD=... LIBCD=... JOBS=3 nice taskset -c
24-31 scripts/ladder.sh --faults` (the System Card: Super CD-ROM² System v3.0 (Japan), SHA-1
`79f5ff55…bd1f56a2c`, as before; the discs as CHDs, extracted with chdman; rustc 1.93.1, the
reference on PyPy 7.3.23), 2026-12-02, log `external/logs/ladder-2026-12-02.log` (not
committed):

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings`, the wasm32 library | clean, built |
| `cargo test --release` (rung 1) | 122 tests pass |
| 2-4 | 50 of 50 cases identical (the probe card's 49 and the System Card's) |
| 5 | 6 of 6 discs identical (3,000 frames each, audio included) |
| 3 | 48 cases checked; every switch changes the trace |
| 6 | `tests/state.rs` 10 pass; 5 of 5 runs: a loaded run continues the same, run-ahead equal |
| 7 | 68 caught, 0 missed (no exclusions) |

Ladder passed (exit 0); about 2 h 45 min on eight shared cores (load 40-77), most of it the
reference cache's regeneration and the seeded faults. In all **56 of 56 cases identical**. (The
work queue's brief says 52 cases, 5 round trips and 45 faults: the case table has had 56 cases
and the seeder 68 faults since 2026-11-19.)

Nothing here was run on a real console: every count is equivalence with the reference
(execution fidelity), not hardware accuracy.
