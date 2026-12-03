#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# The gate: the rungs of docs/ladder.md in order, stopping at the first failure (README "How it
# is proven" and docs/status.md have the counts).
#
#   scripts/ladder.sh            # fmt, clippy, the library for wasm32 (scripts/check.sh); cargo
#                                # test (rung 1); the lockstep of all 56 cases of
#                                # scripts/cases_cd.tsv (rungs 2-5: the probe cases, the System
#                                # Card, then the six discs one at a time); every switch changes
#                                # the trace (rung 3); save states (rung 6)
#   scripts/ladder.sh --faults   # and rung 7, the seeded faults (each must be caught)
#
# Needs: the reference (scripts/fetch_reference.sh), a checkout of pcengine-rust at the revision
# Cargo.toml names ($PCENGINE_RUST, default ../pcengine-rust: the gate imports its scripts/),
# SYSCARD (the System Card image) and LIBCD (the directory of the discs' CHDs, by the names in
# scripts/cases_cd.tsv), chdman. The reference's traces are kept in external/refcache, keyed by
# the four reference commits, so after a repin the first run regenerates them (the six discs
# alone take 5 to 21 minutes each).
# Everything niced; JOBS parallel processes (default 6, at most 8).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
export PYPY_GC_NURSERY="${PYPY_GC_NURSERY:-1M}"
JOBS=${JOBS:-6}
NICE="nice -n 19"
step() { printf '\n== %s\n' "$*"; }
[ -n "${SYSCARD:-}" ] && [ -f "$SYSCARD" ] || { echo "SYSCARD must name the System Card image" >&2; exit 1; }
[ -n "${LIBCD:-}" ] && [ -d "$LIBCD" ] || { echo "LIBCD must name the directory of the discs' CHDs" >&2; exit 1; }

step "0. format, clippy -D warnings, the library for wasm32 (scripts/check.sh); cargo test --release (rung 1)"
$NICE scripts/check.sh | tail -1
$NICE cargo build --release -q
TESTS=$($NICE cargo test --release 2>&1) || { printf '%s\n' "$TESTS" | tail -30; echo "cargo test: FAILED"; exit 1; }
echo "cargo test: $(printf '%s\n' "$TESTS" | grep -o '[0-9]* passed' | awk '{ n += $1 } END { print n }') tests pass"

step "2-4. the lockstep gate: the probe card's cases and the System Card"
$NICE python3 scripts/lockstep_cd.py --only '^(probe|sw|syscard)-' --jobs "$JOBS" --quiet | tail -3

step "5. the six discs, one at a time"
$NICE python3 scripts/lockstep_cd.py --only '^disc-' --jobs 1 --quiet | tail -3

step "3. every switch changes the trace"
$NICE python3 scripts/switch_effect_cd.py | tail -1

step "6. save states: the unit tests, the round trip and the run-ahead pass"
$NICE cargo test --release -q --test state 2>&1 | grep -E '^test result' | tail -1
$NICE python3 scripts/state_roundtrip_cd.py | tail -1

if [ "${1:-}" = "--faults" ]; then
    step "7. seeded faults (each caught)"
    FAULTS=$($NICE python3 scripts/seeded_faults_cd.py --jobs "$JOBS") || true
    printf '%s\n' "$FAULTS" | tail -1
    if printf '%s\n' "$FAULTS" | grep -q 'MISSED'; then
        printf '%s\n' "$FAULTS" | grep MISSED
        echo "rung 7: FAIL"
        exit 1
    fi
    printf '%s\n' "$FAULTS" | tail -1 | grep -q ' 0 missed' || { echo "rung 7: FAIL (no tally)"; exit 1; }
    echo "rung 7: every fault caught"
fi
step "ladder passed"
