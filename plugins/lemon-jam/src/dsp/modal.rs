// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Struck bars, plates and bells: marimba, xylophone, vibraphone, glockenspiel, celesta, kalimba, music box, steel pan,
//! handpan, tubular and church bells, gamelan, toy piano.
//!
//! A struck bar rings at a few frequencies at once (its modes), each fading at its own rate, and they are not the
//! harmonics of a string: a marimba bar is tuned so its first overtones sit two octaves and a third above the note, a
//! glockenspiel's at odd ratios, a bell's around a minor third. So each sound is a short table of modes: ratio, level
//! and ring time. A soft mallet hardly sets the high modes going; a hard one, and a hard hit, bring them out. A short
//! click is the mallet touching the bar.

use super::core::{t60, Partial, Rng, Svf};
use super::NoteInfo;

/// Modes at most.
pub const MODES: usize = 8;

/// A mode: its frequency as a ratio of the note's, its level and its ring time in seconds (at middle C).
pub type Mode = (f32, f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Modal {
    pub modes: [Mode; MODES],
    pub n: usize,
    /// How hard the mallet is, 0..1.
    pub hard: f32,
    /// The mallet's click, 0..1.
    pub click: f32,
    /// Seconds the bar rings on once the key is up (0: it rings out, nothing damps it).
    pub release: f32,
    /// How much shorter higher notes ring, 0..1.
    pub shorten: f32,
    pub level: f32,
}

impl Modal {
    pub const fn new(modes: [Mode; MODES], n: usize) -> Modal {
        Modal { modes, n, hard: 0.5, click: 0.3, release: 0.0, shorten: 0.5, level: 1.0 }
    }
}

/// Mode tables.
pub const MARIMBA: [Mode; MODES] = pad([(1.0, 1.0, 1.4), (3.93, 0.35, 0.45), (9.27, 0.12, 0.18), (0.5, 0.0, 0.1)]);
pub const XYLOPHONE: [Mode; MODES] = pad([(1.0, 1.0, 0.7), (3.0, 0.4, 0.3), (6.0, 0.15, 0.12), (9.9, 0.06, 0.06)]);
pub const VIBRAPHONE: [Mode; MODES] = pad([(1.0, 1.0, 5.0), (4.0, 0.25, 1.4), (10.0, 0.08, 0.5), (0.0, 0.0, 0.0)]);
pub const GLOCKENSPIEL: [Mode; MODES] = pad([(1.0, 1.0, 3.5), (2.76, 0.45, 1.6), (5.4, 0.25, 0.8), (8.93, 0.12, 0.4)]);
pub const CELESTA: [Mode; MODES] = pad([(1.0, 1.0, 1.8), (4.0, 0.2, 0.5), (10.0, 0.05, 0.2), (2.0, 0.15, 0.9)]);
pub const KALIMBA: [Mode; MODES] = pad([(1.0, 1.0, 1.6), (5.9, 0.3, 0.25), (16.7, 0.08, 0.08), (2.0, 0.06, 0.6)]);
pub const MUSIC_BOX: [Mode; MODES] = pad([(1.0, 1.0, 2.2), (5.93, 0.25, 0.4), (16.6, 0.1, 0.1), (2.0, 0.1, 0.8)]);
pub const STEEL_PAN: [Mode; MODES] = pad([(1.0, 1.0, 1.5), (2.0, 0.6, 1.2), (3.0, 0.3, 0.8), (4.02, 0.2, 0.5), (5.03, 0.1, 0.3)]);
pub const HANDPAN: [Mode; MODES] = pad([(1.0, 1.0, 3.0), (2.0, 0.5, 2.2), (3.0, 0.35, 1.5), (4.1, 0.08, 0.6)]);
pub const TUBULAR: [Mode; MODES] =
    pad([(1.0, 0.3, 6.0), (2.76, 0.6, 5.0), (5.4, 1.0, 4.0), (8.93, 0.6, 3.0), (13.34, 0.3, 2.0), (18.64, 0.15, 1.2)]);
pub const CHURCH_BELL: [Mode; MODES] =
    pad([(0.5, 0.6, 9.0), (1.0, 1.0, 6.0), (1.19, 0.6, 4.5), (1.5, 0.45, 3.5), (2.0, 0.6, 3.0), (2.51, 0.3, 2.0), (3.0, 0.2, 1.5)]);
pub const GAMELAN: [Mode; MODES] = pad([(1.0, 1.0, 3.5), (2.76, 0.4, 1.8), (4.72, 0.25, 1.0), (1.02, 0.6, 3.6)]);
pub const TOY_PIANO: [Mode; MODES] = pad([(1.0, 1.0, 0.9), (3.95, 0.5, 0.4), (7.3, 0.3, 0.2), (11.2, 0.15, 0.1)]);
pub const CROTALES: [Mode; MODES] = pad([(1.0, 1.0, 6.0), (2.32, 0.5, 3.0), (4.25, 0.35, 1.8), (6.63, 0.2, 1.0)]);
pub const BOWL: [Mode; MODES] = pad([(1.0, 1.0, 9.0), (2.71, 0.5, 6.0), (5.15, 0.25, 3.5), (1.003, 0.8, 9.0)]);
/// Struck steel for film scores: a plate (dense and clashing), a free pipe, an anvil.
pub const PLATE: [Mode; MODES] =
    pad([(1.0, 1.0, 4.0), (1.58, 0.7, 3.5), (2.31, 0.6, 3.0), (2.94, 0.45, 2.5), (3.67, 0.35, 2.0), (4.53, 0.25, 1.5), (5.39, 0.18, 1.2), (6.47, 0.12, 0.9)]);
pub const PIPE: [Mode; MODES] = pad([(1.0, 1.0, 5.0), (2.756, 0.7, 3.5), (5.404, 0.45, 2.2), (8.933, 0.25, 1.4), (13.34, 0.12, 0.8)]);
pub const ANVIL: [Mode; MODES] = pad([(1.0, 1.0, 2.5), (2.32, 0.8, 2.0), (4.25, 0.6, 1.5), (6.63, 0.4, 1.0), (9.38, 0.25, 0.7), (12.5, 0.15, 0.5)]);

/// A table of fewer modes, the rest silent.
const fn pad<const N: usize>(m: [Mode; N]) -> [Mode; MODES] {
    let mut out = [(0.0, 0.0, 0.0); MODES];
    let mut i = 0;
    while i < N {
        out[i] = m[i];
        i += 1;
    }
    out
}

/// How many modes of a padded table sound.
pub const fn count(m: &[Mode; MODES]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < MODES {
        if m[i].1 > 0.0 {
            n = i + 1;
        }
        i += 1;
    }
    n
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ModalVoice {
    parts: [Partial; MODES],
    n: usize,
    click: Svf,
    click_env: f32,
    click_fall: f32,
    rng: Rng,
    released: bool,
    sr: f32,
    quiet: u32,
}

impl ModalVoice {
    pub fn start(&mut self, p: &Modal, note: &NoteInfo, sr: f32) {
        *self = ModalVoice { sr, rng: Rng::new(note.seed), ..ModalVoice::default() };
        let f0 = note.hz;
        let k = f32::from(note.key) - 60.0;
        let shorter = (-k * p.shorten / 24.0).exp2().clamp(0.15, 4.0);
        let hard = (p.hard * 0.7 + note.vel * 0.45 + 0.2 * note.tone).clamp(0.0, 1.2);
        let mut sum = 0.0;
        let mut n = 0;
        for &(ratio, level, ring) in p.modes.iter().take(p.n) {
            let f = f0 * ratio;
            if level <= 0.0 || f > sr * 0.45 || f < 15.0 {
                continue;
            }
            // A soft mallet hardly reaches the high modes.
            let reach = (-(ratio - 1.0).max(0.0) * (1.25 - hard) * 0.45).exp();
            let a = level * reach;
            let phase = self.rng.unit() * 0.05;
            self.parts[n] = Partial::new(f, a, phase, ring * shorter, sr);
            sum += a;
            n += 1;
        }
        let norm = 0.5 / sum.max(0.2);
        for part in self.parts.iter_mut().take(n) {
            let l = part.level();
            part.renorm(l * norm);
        }
        self.n = n;
        self.click.set((f0 * 6.0).clamp(1500.0, sr * 0.4), 0.3, sr);
        self.click_env = p.click * (0.2 + 0.8 * note.vel) * 0.25;
        self.click_fall = t60(0.006 + 0.01 * (1.0 - p.hard), sr);
    }

    pub fn release(&mut self, p: &Modal) {
        if self.released || p.release <= 0.0 {
            return;
        }
        self.released = true;
        let sr = self.sr;
        for part in self.parts.iter_mut().take(self.n) {
            part.damp(p.release, sr);
        }
    }

    pub fn choke(&mut self, secs: f32) {
        self.released = true;
        let sr = self.sr;
        for part in self.parts.iter_mut().take(self.n) {
            part.damp(secs, sr);
        }
    }

    pub fn render(&mut self, level: f32, p: &Modal, out: &mut [f32]) -> bool {
        let level = level * p.level;
        let mut peak: f32 = 0.0;
        for o in out.iter_mut() {
            let mut s = 0.0;
            for part in self.parts.iter_mut().take(self.n) {
                s += part.next();
            }
            if self.click_env > 1e-5 {
                s += self.click.bp(self.rng.noise()) * self.click_env;
                self.click_env *= self.click_fall;
            }
            let v = s * level;
            peak = peak.max(v.abs());
            *o += v;
        }
        if peak < 2e-5 {
            self.quiet += 1;
        } else {
            self.quiet = 0;
        }
        self.quiet < 6
    }
}
