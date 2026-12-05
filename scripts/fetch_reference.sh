#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# The reference at its pins into external/: pcenginecd-python 5c06d1b (v0.2.0, the clean rewrite of
# its drive's bus 4abb3f5 and the repin to the clean base board), the base board it pins
# (pcengine-python 03ac699: its clean rewrite and the early display start crop), the core
# (huc6280-python 6ce348e, its clean rewrite) and the frame the core pins (6502-python 2146eba).
# Since 2026-12-02: pcenginecd-python 0b55419 (54b3446 with a script path and the repin of
# pcengine-python to 2a3768f) and the frame it pins (pcengine-python 2a3768f, huc6280-python
# 03d1247, 6502-python 58d6d32): the same src/ trees as above.
# Since 2026-12-04: pcenginecd-python ee2fa66 (CdUnit.next_due, a5ebf53, and its status rows) on
# pcengine-python 4fd534c (socket 5's PortDevice.next_due, 7b17f76); huc6280-python and
# 6502-python as before. Those two are local until Aubrey pushes them (set PCENGINECD_PYTHON
# and PCENGINE_PYTHON to the local clones).
# The other two are on GitHub. No venv and nothing installed (so no stale install of the same version number can
# shadow a checkout):
# the gate runs PyPy with PYTHONPATH over the four src/ directories (scripts/pcecd_trace.py).
# Usage: scripts/fetch_reference.sh   (sources default to GitHub; set PCENGINECD_PYTHON,
# PCENGINE_PYTHON, HUC6280_PYTHON, SIXFIVEOHTWO_PYTHON to another git URL or a local clone, e.g.
# PCENGINE_PYTHON=../pcengine-python). Each commit is fetched from its source, so a local clone
# that has it works too.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
fetch() { # name pin commit source
    local dest="$ROOT/external/$1"
    if [ ! -d "$dest/.git" ]; then
        git clone -q "$4" "$dest"
    fi
    git -C "$dest" fetch -q --tags "$4" "$3" 2>/dev/null || true
    git -C "$dest" checkout -q "$3"
    [ "$(git -C "$dest" rev-parse HEAD)" = "$3" ] || { echo "$1: not at $3" >&2; exit 1; }
    echo "$1 $2 ($(git -C "$dest" rev-parse --short HEAD)) in $dest"
}
fetch pcenginecd-python ee2fa66 ee2fa66aa88af70a48f5d7b6801d622224ce7c0a "${PCENGINECD_PYTHON:-https://github.com/alewman/pcenginecd-python}"
fetch pcengine-python 4fd534c 4fd534c44da13acea08e688fd1a6b2049d2ccfcf "${PCENGINE_PYTHON:-https://github.com/alewman/pcengine-python}"
fetch huc6280-python 03d1247 03d1247660aeb50086240abd88ee2cb4b90f5d4e "${HUC6280_PYTHON:-https://github.com/alewman/huc6280-python}"
fetch 6502-python 58d6d32 58d6d32d2cea5749134885be0c6eff7eed29cb41 "${SIXFIVEOHTWO_PYTHON:-https://github.com/alewman/6502-python}"  # 2146eba after the history rewrite of 2026-11-21 (same tree)
