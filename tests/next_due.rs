// SPDX-License-Identifier: MIT
//! Socket 5's `next_due` (the reference's tests/test_next_due.py): the CD unit answers its
//! soonest event and the board leaves it alone until then. A run with the answer honoured must
//! be bus-, interrupt- and audio-identical to one caught up every cycle.
//!
//! Differences forced by Rust: the reference replaces the unit's `next_due` on the instance; here
//! the unit is wrapped in `EveryCycle`, a port device that delegates everything but `next_due`.
//! The reference's `BoardHost` subclasses `Host`; here it repeats the handshakes it uses, and
//! keeps the enable mask it wrote (the reference reads `unit.enable`). The interrupt lines are
//! logged after every CPU cycle (the reference logs each change the CPU is told of).

mod common;

use std::any::Any;

use common::{card_image, disc_audio_then_data};
use pcengine_rust::board::Board;
use pcengine_rust::fake_devices::ScriptedCpu;
use pcengine_rust::sockets::{
    AudioSource, BoardPins, DeviceState, PageHandler, PortDevice, ResetKind, NEVER,
};
use pcenginecd_rust::board::{unit, PcEngineCd};

const CD: u32 = 0x1FE000 + 0x1800;

/// The unit as before the socket method: caught up at every advance.
struct EveryCycle(Box<dyn PortDevice>);

impl DeviceState for EveryCycle {
    fn save_state(&self) -> Vec<u8> {
        self.0.save_state()
    }

    fn load_state(&mut self, data: &[u8]) -> Result<(), String> {
        self.0.load_state(data)
    }

    fn state_identity(&self) -> String {
        self.0.state_identity()
    }
}

impl PageHandler for EveryCycle {
    fn read(&mut self, address: u32, mclk: i64, pins: &mut BoardPins) -> u8 {
        self.0.read(address, mclk, pins)
    }

    fn write(&mut self, address: u32, value: u8, mclk: i64, pins: &mut BoardPins) {
        self.0.write(address, value, mclk, pins);
    }
}

impl PortDevice for EveryCycle {
    fn present(&self) -> bool {
        self.0.present()
    }

    fn claims(&self) -> Vec<(usize, usize)> {
        self.0.claims()
    }

    fn catch_up(&mut self, mclk: i64, pins: &mut BoardPins) {
        self.0.catch_up(mclk, pins);
    }

    fn next_due(&self) -> Option<i64> {
        None
    }

    fn reset(&mut self, kind: ResetKind, pins: &mut BoardPins) {
        self.0.reset(kind, pins);
    }

    fn audio_sources(&mut self) -> Vec<&mut dyn AudioSource> {
        self.0.audio_sources()
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self.0.as_any_mut()
    }
}

#[derive(Debug, PartialEq)]
enum Entry {
    Read(i64, u32, u8),
    Write(i64, u32, u8),
    Lines(i64, (bool, bool, bool)),
    Note(&'static str, Vec<u8>),
}

/// `Host` through the board: every register access is a CPU cycle, every wait is idle cycles,
/// so the board (not the test) decides when the unit is caught up.
struct BoardHost {
    cpu: ScriptedCpu,
    log: Vec<Entry>,
    enable: u8,
}

impl BoardHost {
    fn lines(&mut self) {
        let lines = self.cpu.pins.irq_lines();
        self.log.push(Entry::Lines(self.cpu.board.mclk, lines));
    }

    fn r(&mut self, reg: u32) -> u8 {
        let value = self.cpu.read(CD + reg);
        self.log.push(Entry::Read(self.cpu.board.mclk, reg, value));
        self.lines();
        value
    }

    fn w(&mut self, reg: u32, value: u8) {
        self.cpu.write(CD + reg, value);
        if reg == 2 {
            self.enable = value & 0x7F;
        }
        self.log.push(Entry::Write(self.cpu.board.mclk, reg, value));
        self.lines();
    }

    fn advance(&mut self, clocks: i64) {
        for _ in 0..(clocks / 12).max(1) {
            self.cpu.idle(1);
            self.lines();
        }
    }

    fn wait_mask(&mut self, want: u8, mask: u8) {
        let start = self.cpu.board.mclk;
        while self.r(0) & mask != want {
            self.advance(3000);
            assert!(
                self.cpu.board.mclk - start < 400_000_000,
                "timeout waiting for {want:02X}"
            );
        }
    }

    fn handshake(&mut self) {
        self.w(2, 0x80 | self.enable);
        self.wait_mask(0, 0x40);
        self.w(2, self.enable);
    }

    fn command(&mut self, cmd: &[u8]) {
        self.w(0, 0);
        self.wait_mask(0xD0, 0xF8);
        for (i, &byte) in cmd.iter().enumerate() {
            self.w(1, byte);
            self.handshake();
            if i + 1 < cmd.len() {
                self.wait_mask(0xD0, 0xF8);
            }
        }
    }

    fn finish(&mut self) -> Vec<u8> {
        self.wait_mask(0xD8, 0xF8);
        let status = self.r(1);
        self.handshake();
        self.wait_mask(0xF8, 0xF8);
        let message = self.r(1);
        self.handshake();
        self.wait_mask(0, 0xF8);
        vec![status, message]
    }

    /// The reference's tests/test_adpcm.py `load`.
    fn load(&mut self, address: u16, data: &[u8]) {
        self.w(0x08, address as u8);
        self.w(0x09, (address >> 8) as u8);
        self.w(0x0D, 0x03);
        self.w(0x0D, 0x02);
        for &byte in data {
            self.w(0x0A, byte);
            while self.r(0x0C) & 0x04 != 0 {
                self.advance(12);
            }
        }
        self.w(0x0D, 0x00);
    }

    /// The reference's tests/test_adpcm.py `start`, stopping at the end.
    fn start(&mut self, address: u16, length: u16, rate: u8) {
        self.w(0x08, address as u8);
        self.w(0x09, (address >> 8) as u8);
        self.w(0x0D, 0x08);
        self.advance(100);
        self.r(0x0A);
        self.advance(100);
        self.w(0x0D, 0x00);
        self.w(0x08, length as u8);
        self.w(0x09, (length >> 8) as u8);
        self.w(0x0D, 0x10);
        self.w(0x0D, 0x00);
        self.w(0x0E, rate);
        self.w(0x0D, 0x20 | 0x40);
    }
}

fn build(honoured: bool) -> Board {
    let cd = PcEngineCd::new(&card_image(256 * 1024), Some(disc_audio_then_data(40, 20)));
    let mut board = cd.build_board().unwrap();
    if !honoured {
        let inner = board.port.take().unwrap();
        board.port = Some(Box::new(EveryCycle(inner)));
    }
    board
}

type Run = (Vec<Entry>, Vec<(i16, i16)>, i64, bool);

fn run(honoured: bool) -> Run {
    let board = build(honoured);
    let mut h = BoardHost {
        cpu: ScriptedCpu::new(board, false),
        log: Vec::new(),
        enable: 0,
    };
    let mut audio = h.cpu.board.take_audio(); // the CD-DA and ADPCM streams start here
    h.w(2, 0x7C); // every IRQ2 source the unit has

    // READ two sectors of the data track into ADPCM RAM by DMA (AD_TRANS)
    h.w(8, 0x00);
    h.w(9, 0x20);
    h.w(0x0D, 0x03);
    h.command(&[8, 0, 0, 40, 2, 0]);
    h.w(0x0B, 0x02);
    h.wait_mask(0xD8, 0xF8);
    h.w(0x0B, 0x00);
    let finish = h.finish();
    h.log.push(Entry::Note("finish", finish));
    // ADPCM: a short buffer played to its end (half and end flags, IRQ2) with no access at all
    h.w(2, 0x08); // the ADPCM end alone, so its rise is seen on the line
    let data: Vec<u8> = (0x11..0x91).collect();
    h.load(0x0100, &data);
    h.start(0x0100, 0x80, 0x0E);
    h.advance(3_000_000);
    let flags = vec![h.r(0x0C), h.r(3)];
    h.log.push(Entry::Note("adpcm", flags));
    audio.extend(h.cpu.board.take_audio());
    // CD-DA: play track 1, fade it out, poll now and then
    h.w(2, 0x70);
    h.command(&[0xD8, 1, 0x01, 0, 0, 0, 0, 0, 0, 0x80]);
    let finish = h.finish();
    h.log.push(Entry::Note("finish", finish));
    h.w(0x0F, 0x0C);
    for _ in 0..20 {
        h.advance(200_000);
        h.w(5, 0);
        let sample = vec![h.r(5), h.r(6), h.r(3)];
        h.log.push(Entry::Note("sample", sample));
        audio.extend(h.cpu.board.take_audio());
    }
    let mclk = h.cpu.board.mclk;
    let irq2 = h.cpu.board.irq2.level();
    (h.log, audio, mclk, irq2)
}

#[test]
fn next_due_names_the_units_soonest_event_and_never_when_none() {
    let board = build(true);
    assert_eq!(board.port.as_ref().unwrap().next_due(), Some(NEVER)); // nothing at power-on
    let mut cpu = ScriptedCpu::new(board, false);
    cpu.write(CD, 0); // select: the command phase is scheduled
    let mclk = cpu.board.mclk;
    let soonest = unit(&mut cpu.board).unwrap().pending_timers().1;
    let due = cpu.board.port.as_ref().unwrap().next_due();
    assert_eq!(due, soonest);
    assert!(due.unwrap() > mclk);
}

#[test]
fn a_run_with_next_due_honoured_is_identical_to_one_caught_up_every_cycle() {
    let every = run(false);
    let honoured = run(true);
    assert!(every
        .0
        .iter()
        .any(|entry| matches!(entry, Entry::Lines(_, lines) if lines.1))); // IRQ2 was raised
    assert!(every.1.iter().any(|&(left, right)| left != 0 || right != 0)); // the case has sound
    assert_eq!(honoured.1, every.1);
    assert_eq!(honoured.0, every.0);
    assert_eq!((honoured.2, honoured.3), (every.2, every.3));
}
