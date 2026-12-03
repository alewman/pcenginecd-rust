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
