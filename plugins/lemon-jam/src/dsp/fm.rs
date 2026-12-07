// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Frequency modulation (four sine operators): electric pianos, bells, glassy pads and punchy basses.
//!
//! A carrier sine is heard; a modulator sine wobbles its phase, which adds sidebands: at a whole-number ratio they are
//! harmonics, at an odd ratio they are a bell's clang. Each operator has its own envelope, so the modulators can die
//! away fast and give the bright ping at the start of a note that settles into a pure tone: the electric piano's tine.

use super::core::{sin_turns, Adsr, Env};
use super::NoteInfo;

/// One operator: frequency ratio (or a fixed frequency in Hz when `fixed` > 0), level (for a modulator, how far it
/// bends its carrier) and envelope, and how much velocity raises its level (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Op {
    pub ratio: f32,
    pub fixed: f32,
    pub level: f32,
    pub env: Adsr,
    pub vel: f32,
}

impl Op {
    pub const fn new(ratio: f32, level: f32, env: Adsr, vel: f32) -> Op {
        Op { ratio, fixed: 0.0, level, env, vel }
    }

    pub const OFF: Op = Op { ratio: 1.0, fixed: 0.0, level: 0.0, env: Adsr::new(0.0, 1.0, 0.0, 0.1), vel: 0.0 };
}

/// How the operators connect (the carriers are heard).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algo {
    /// Two pairs: 2 modulates 1, 4 modulates 3; 1 and 3 are heard.
    Pairs,
    /// A stack: 3 modulates 2, 2 modulates 1; 4 is heard beside 1.
    Stack,
    /// 2, 3 and 4 all modulate 1.
    Fan,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fm {
    pub ops: [Op; 4],
    pub algo: Algo,
    /// Operator 2 feeding back into itself (a buzzier modulator), 0..1.
    pub feedback: f32,
    pub level: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FmVoice {
    phase: [f32; 4],
    env: [Env; 4],
    gain: [f32; 4],
    fb: [f32; 2],
    sr: f32,
    tone: f32,
}

impl FmVoice {
    pub fn start(&mut self, p: &Fm, note: &NoteInfo, sr: f32, legato: bool) {
        if !legato {
            *self = FmVoice { sr, ..FmVoice::default() };
        }
        self.tone = note.tone;
        for i in 0..4 {
            let op = &p.ops[i];
            self.env[i].start(&op.env, sr);
            self.gain[i] = op.level * (1.0 - op.vel + op.vel * note.vel);
        }
    }

    pub fn release(&mut self) {
        for e in self.env.iter_mut() {
            e.release();
        }
    }

    pub fn choke(&mut self, secs: f32) {
        let sr = self.sr;
        for e in self.env.iter_mut() {
            e.fade(secs, sr);
        }
    }

    pub fn render(&mut self, p: &Fm, hz: f32, level: f32, out: &mut [f32]) -> bool {
        let sr = self.sr;
        let inc: [f32; 4] = std::array::from_fn(|i| {
            let op = &p.ops[i];
            if op.fixed > 0.0 { op.fixed / sr } else { hz * op.ratio / sr }
        });
        // The Tone knob turns the modulators up or down.
        let bright = (1.0 + 0.8 * self.tone).max(0.1);
        let level = level * p.level;
        for o in out.iter_mut() {
            let mut e = [0.0f32; 4];
            for (i, ev) in e.iter_mut().enumerate() {
                *ev = self.env[i].next() * self.gain[i];
            }
            let op = |phase: f32, m: f32| sin_turns(phase + m);
            let v = match p.algo {
                Algo::Pairs => {
                    let m2 = op(self.phase[1] + p.feedback * 0.3 * (self.fb[0] + self.fb[1]), 0.0) * e[1] * bright;
                    self.fb = [m2, self.fb[0]];
                    let c1 = op(self.phase[0], m2) * e[0];
                    let m4 = op(self.phase[3], 0.0) * e[3] * bright;
                    let c3 = op(self.phase[2], m4) * e[2];
                    c1 + c3
                }
                Algo::Stack => {
                    let m3 = op(self.phase[2], 0.0) * e[2] * bright;
                    let m2 = op(self.phase[1] + p.feedback * 0.3 * (self.fb[0] + self.fb[1]), m3) * e[1] * bright;
                    self.fb = [m2, self.fb[0]];
                    op(self.phase[0], m2) * e[0] + op(self.phase[3], 0.0) * e[3]
                }
                Algo::Fan => {
                    let m2 = op(self.phase[1] + p.feedback * 0.3 * (self.fb[0] + self.fb[1]), 0.0) * e[1];
                    self.fb = [m2, self.fb[0]];
                    let m = (m2 + op(self.phase[2], 0.0) * e[2] + op(self.phase[3], 0.0) * e[3]) * bright;
                    op(self.phase[0], m) * e[0]
                }
            };
            *o += v * level * 0.5;
            for i in 0..4 {
                self.phase[i] += inc[i];
                if self.phase[i] >= 1.0 {
                    self.phase[i] -= 1.0;
                }
            }
        }
        // Heard while a carrier sounds.
        match p.algo {
            Algo::Pairs => !(self.env[0].done() && self.env[2].done()),
            Algo::Stack => !(self.env[0].done() && (self.env[3].done() || p.ops[3].level == 0.0)),
            Algo::Fan => !self.env[0].done(),
        }
    }
}
