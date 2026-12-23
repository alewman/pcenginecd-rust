<!-- SPDX-License-Identifier: MIT -->
# pcenginecd-rust

> **Lineage:** pcenginecd-python → **pcenginecd-rust** (on pcengine-rust) → play-pce ·
> fixes start in pcenginecd-python and flow down by merges ·
> [family charter](https://github.com/alewman/emulator-lineage/blob/main/docs/charter.md)

[![CI](https://github.com/alewman/pcenginecd-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/alewman/pcenginecd-rust/actions/workflows/ci.yml)

The CD-ROM² is the CD drive NEC sold for its PC Engine console from 1988 (the TurboGrafx-CD in
North America); the Super CD-ROM² of 1991 and the later Arcade Card added memory to it. This
repository is that drive as a Rust library: the family's Python reference for it,
[pcenginecd-python](https://github.com/alewman/pcenginecd-python), transcribed module by module
as an add-on crate to the Rust console, [pcengine-rust](https://github.com/alewman/pcengine-rust).
It adds and tunes nothing: it does what the Python does, on every bus cycle, picture and sample.

**You supply two things, and neither is included or fetched.** A **System Card**: the CD
unit's firmware, which came on a HuCard, as the bytes of a `.pce` image you own. Only the
Super CD-ROM² System v3.0 card has been run; a 128 KiB image is taken as an older System Card,
untested. And a **disc** you own, as a cue sheet with its BIN files (a CHD must be extracted
first, with `chdman extractcd`). The Arcade Card needs no image: it is memory, switched on
with `arcade_card = true`, and its games boot on the v3.0 card. The full checks read the card
from `SYSCARD` and six discs, as CHDs, from the directory `LIBCD`.

**Choose this repository** for a Rust program, or a web page, that needs a PC Engine with its
CD drive: it runs at about three times real speed and builds for the browser, where a page
answers the disc's reads from a file the user chose. To learn how the drive works, or where a
rule came from, read pcenginecd-python. For HuCard games alone, pcengine-rust is enough.

## What works, and what does not

**Works.** Everything the reference does: the Super System Card boots and reads discs (data
sectors, CD audio with its fader, ADPCM sound), backup memory a host can keep, the Arcade
Card, save states and snapshots (the disc is named in a state, never stored). Six discs run
side by side with the reference for 3,000 frames each, three of them with the Arcade Card.

**Not here.** The subchannel Q stream (the reference has not built it). CHD images: the
reference reads them since 2026-12-07 and this crate does not yet. A window or sound output:
this is a library. The console itself and HuCard games are pcengine-rust's.

**Not known.** Anything about the real drive. This crate is as right as pcenginecd-python and
no more: every check here compares it with the Python, so passing adds no evidence about the
hardware. The Python's own record is first screens and openings compared with other emulators,
mostly by eye, and one published set of seek-time measurements; no disc was played through,
there or here. Faults put in on purpose are caught: the checks can fail, the Python can be wrong.

## A short example

```rust
use pcenginecd_rust::{board::PcEngineCd, disc::Disc};

fn main() -> Result<(), String> {
    // Arguments: your System Card image, your disc's cue sheet. `cargo test` runs it with none.
    let mut args = std::env::args().skip(1);
    let (card, disc) = match (args.next(), args.next()) {
        (Some(card), Some(cue)) => {
            (std::fs::read(card).map_err(|e| e.to_string())?, Some(Disc::from_cue_path(cue)?))
        }
        _ => (vec![0u8; 0x40000], None), // an empty card and no disc
    };
    let yours = disc.is_some();
    let mut machine = PcEngineCd::new(&card, disc);
    machine.arcade_card = false; // true fits an Arcade Card
    let mut system = machine.build()?; // the base board with this unit on its expansion port
    (0..60).for_each(|_| system.run_frame()); // one second: the System Card draws its screen
    let board = system.board();
    let frame = board.capture.last_frame.as_ref().ok_or("no frame")?;
    assert_eq!(frame.rows.len(), 242); // rows of 9-bit colour values
    let width = frame.rows.iter().map(Vec::len).max().unwrap();
    let mut picture = format!("P6 {width} 242 255\n").into_bytes(); // a PPM file
    for row in &frame.rows {
        for x in 0..width {
            let (r, g, b) = board.vce.rgb_table[row[x.min(row.len() - 1)] as usize];
            picture.extend([r, g, b]);
        }
    }
    match yours {
        true => std::fs::write("frame.ppm", picture).map_err(|e| e.to_string()),
        false => Ok(()),
    }
}
```

As `src/main.rs` of a new project with the dependency
`pcenginecd-rust = { git = "https://github.com/alewman/pcenginecd-rust" }`,
`cargo run --release -- your-system-card.pce your-disc.cue` writes `frame.ppm`, the System
Card's screen. Rust 1.85 or newer; not on crates.io, so pin the commit you have checked. The
firmware starts the disc when RUN is pressed: pads, sound, backup memory and a disc without a
filesystem (for a web page) are in [docs/manual.md](docs/manual.md).

## How it is tested, and what each test proves

| Check | What runs | Passing shows |
| --- | --- | --- |
| Side by side with the reference, 56 cases | both sides run the same input: a self-made probe card that drives every register of the unit, on every machine and disc kind and with each switch off its default (49 cases); the real System Card on a made-up disc; six real discs for 3,000 frames | identical on every frame: the CPU's bus log, the picture, the mixed sound, the CPU's state and the drive's commands. No case has ever differed |
| Every switch has an effect | each switch must change the probe card's trace | all do (48 cases checked) |
| Save states | the System Card's boot, the probe card and two real discs saved, loaded, continued; snapshots used to run ahead | 5 of 5 runs continue exactly as the uninterrupted run |
| Faults put in on purpose | 72 one-line faults, each run through the checks | 72 caught, 0 missed: the checks can fail |
| `cargo test` | 124 tests: the reference's unit tests transcribed, on made-up discs, and this README's example | the drive, ADPCM, CD audio, Arcade Card and state code behave as the reference's tests say |

Every row compares this crate with the Python reference; none is evidence about the hardware.
All of it was last run in full on 2026-12-07 at `e9282cb`, which is still the code of main.
Speed, for scale: 210 to 247 frames a second on two discs against the console's 59.8, as the
build recorded it ([docs/manual.md](docs/manual.md), "Speed"). Continuous integration runs the
format and lint checks, `cargo test` and the browser build; [docs/status.md](docs/status.md)
has every command, count, commit and date. The example above, run on 2026-12-22 on the v3.0
card and one disc, wrote the same picture, byte for byte, as pcenginecd-python's example.

```console
cargo test --release           # the unit tests and this README's example: needs no card or disc
scripts/fetch_reference.sh     # the reference and what it runs on, at their fixed commits
SYSCARD=your-card.pce LIBCD=/your/discs scripts/ladder.sh --faults   # everything: hours; needs
# PyPy 3.11, chdman, pcengine-rust checked out beside this, the discs of scripts/cases_cd.tsv
```

## Where it sits in the family

This is one of a family of emulators that keeps three versions of each part. The Python one is
the specification, where hardware behaviour is defined and corrected; the Rust one (this)
transcribes it line by line and must match it on every bus cycle; the fast one makes that faster
without changing a cycle (this add-on has none). A bug found here is fixed in pcenginecd-python
and carried down by merges. This crate follows pcenginecd-python at `ee2fa66`. It is an add-on,
not a whole machine: it depends on pcengine-rust at a fixed commit (`2dc5e94`).

## More to read

- [docs/manual.md](docs/manual.md): the API, the disc as a trait for the browser, the proof in
  detail, speed, layout. [docs/status.md](docs/status.md): every run of the checks.
- [ladder.md](docs/ladder.md), [seeded-faults.md](docs/seeded-faults.md): the cases, discs and
  faults. [rust-differences.md](docs/rust-differences.md),
  [notes-on-the-reference.md](docs/notes-on-the-reference.md): what differs from the Python.
- [restart.md](docs/restart.md), [provenance.md](docs/provenance.md): the drive bus's rewrite
  and where everything came from. [handoff-brief.md](docs/handoff-brief.md): history.

## Licence and credits

MIT; see [LICENSE](LICENSE), with the notices in [NOTICE.md](NOTICE.md). No System Card, disc
or other firmware is committed or fetched; the reference is fetched by script.

The only source transcribed is pcenginecd-python, the family's own MIT repository; no GPL or
LGPL code was copied or transcribed and no emulator's source was opened. The drive's bus, which
once followed a GPL emulator's code in the reference and so here, was moved aside unread and
transcribed again from the reference's clean rewrite on 2026-11-19. The seek-time model's zone
table and shape derive from Dave Shadoff's MIT-licensed `seektime.c` and measurements, through
the reference. Facts the reference takes from MAME's BSD-3-Clause files are credited in
NOTICE.md: the Super System Card's id bytes (copyright Fabio Priuli, Wilbert Pol), the MSM5205
step formula (Aaron Giles) and the drive's command facts (Wilbert Pol, Angelo Salese), with
ares (ISC) for the same facts; the reference's NOTICE.md credits MAME for its Arcade Card facts
too. Written by Claude Fable 5.2 (Anthropic) for alewman, prepared for publication by Claude
Opus 5.5.
