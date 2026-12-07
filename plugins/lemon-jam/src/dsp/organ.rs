// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Organs: the tonewheel organ of rock, jazz and gospel, the 60s combo organ and the church's pipe organ.
//!
//! A tonewheel organ adds up to nine pure tones per key, at the pitches of its drawbars (16', 5⅓', 8', 4', 2⅔', 2',
//! 1⅗', 1⅓' and 1': the octaves, fifths and the third above the note), each as loud as its drawbar is pulled. The
//! key's contacts click as they close; "percussion" adds a second or third harmonic that dies away, the sound of jazz
//! organ. A pipe organ's pipes speak more slowly, with a breathy chiff, and are richer than sines. The spinning
//! speaker (Leslie) and the growl of an overdriven amp are effects (`fx`).

use super::core::{soft, t60, Adsr, Env, Partial, Rng, Svf};
use super::NoteInfo;

/// The drawbars' pitches as ratios of the note's.
pub const FOOTAGES: [f32; 9] = [0.5, 1.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Organ {
    /// The nine drawbars, 0..1 (a drawbar pulled out to 8 is 1).
    pub bars: [f32; 9],
    /// The keys' click, 0..1.
    pub click: f32,
    /// Percussion: level (0: off), on the third harmonic (else the second), and how fast it dies (seconds).
    pub perc: f32,
    pub perc_third: bool,
    pub perc_decay: f32,
    /// Pipes rather than tonewheels, 0..1: richer tones and a breathy chiff as they speak.
    pub pipe: f32,
    /// Overdrive of the organ's own preamp.
    pub drive: f32,
    pub level: f32,
}

impl Organ {
    pub const fn new(bars: [f32; 9]) -> Organ {
        Organ { bars, click: 0.3, perc: 0.0, perc_third: true, perc_decay: 0.4, pipe: 0.0, drive: 0.0, level: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OrganVoice {
    parts: [Partial; 9],
    /// The second harmonic each pipe adds.
    pipes: [Partial; 9],
    levels: [f32; 9],
    perc: Partial,
    amp: Env,
    click: Svf,
    click_env: f32,
    click_fall: f32,
    rng: Rng,
    chunks: u32,
    sr: f32,
    hz: f32,
}

impl OrganVoice {
    pub fn start(&mut self, p: &Organ, amp: &Adsr, note: &NoteInfo, sr: f32, legato: bool) {
        if legato {
            self.amp.start(amp, sr);
            return;
        }
        *self = OrganVoice { sr, rng: Rng::new(note.seed), hz: note.hz, ..OrganVoice::default() };
        let total: f32 = p.bars.iter().sum::<f32>().max(0.5);
        for (i, &bar) in p.bars.iter().enumerate() {
            let f = note.hz * FOOTAGES[i];
            if bar <= 0.0 || f > sr * 0.45 {
                continue;
            }
            // Drawbars are in steps of about 3 dB.
            let a = bar * bar / total * 0.8;
            self.levels[i] = a;
            self.parts[i] = Partial::new(f, a, self.rng.unit(), 0.0, sr);
            if p.pipe > 0.0 && f * 2.0 < sr * 0.45 {
                self.pipes[i] = Partial::new(f * 2.0, a * 0.35 * p.pipe, self.rng.unit(), 0.0, sr);
            }
        }
        if p.perc > 0.0 {
            let h = if p.perc_third { 3.0 } else { 2.0 };
            self.perc = Partial::new(note.hz * h, p.perc * 0.3, 0.0, p.perc_decay, sr);
        }
        self.amp.start(amp, sr);
        self.click.set((2000.0 + note.hz * 4.0).min(sr * 0.4), 0.4, sr);
        self.click_env = p.click * 0.12 + p.pipe * 0.05;
        self.click_fall = t60(0.004 + p.pipe * 0.06, sr);
    }

    pub fn release(&mut self) {
        self.amp.release();
    }

    pub fn choke(&mut self, secs: f32) {
        self.amp.fade(secs, self.sr);
    }

    /// Slides to `hz` (a legato note).
    pub fn bend(&mut self, hz: f32) {
        if (hz - self.hz).abs() < 0.01 {
            return;
        }
        let sr = self.sr;
        for (i, part) in self.parts.iter_mut().enumerate() {
            if self.levels[i] > 0.0 {
                part.tune(hz * FOOTAGES[i], 0.0, sr);
            }
        }
        for (i, part) in self.pipes.iter_mut().enumerate() {
            if self.levels[i] > 0.0 {
                part.tune(hz * FOOTAGES[i] * 2.0, 0.0, sr);
            }
        }
        self.hz = hz;
    }

    pub fn render(&mut self, p: &Organ, hz: f32, level: f32, out: &mut [f32]) -> bool {
        self.bend(hz);
        // Held tones drift by rounding over many seconds: put them back now and then.
        self.chunks += 1;
        if self.chunks % 64 == 0 {
            for i in 0..9 {
                if self.levels[i] > 0.0 {
                    self.parts[i].renorm(self.levels[i]);
                }
            }
        }
        let drive = 1.0 + p.drive * 5.0;
        let level = level * p.level;
        for o in out.iter_mut() {
            let mut s = 0.0;
            for i in 0..9 {
                if self.levels[i] > 0.0 {
                    s += self.parts[i].next();
                    if p.pipe > 0.0 {
                        s += self.pipes[i].next();
                    }
                }
            }
            if p.perc > 0.0 {
                s += self.perc.next();
            }
            if self.click_env > 1e-5 {
                s += self.click.bp(self.rng.noise()) * self.click_env;
                self.click_env *= self.click_fall;
            }
            if p.drive > 0.0 {
                s = soft(s * drive) / drive.sqrt();
            }
            *o += s * self.amp.next() * level;
        }
        !self.amp.done()
    }
}
