// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Pianos: grand, upright, honky-tonk, felt and electric grand.
//!
//! A piano note is built from its strings' partials. A piano string is stiff, so its partials sit a little above the
//! whole multiples of the fundamental (more so the higher they are), which is much of what makes it sound like a piano
//! and not an organ. Each partial is played by two strings a hair apart in pitch: one dies fast, the other slowly, so
//! the note has the piano's quick drop after the hammer and its long, slowly beating tail. The hammer's speed (the
//! velocity) sets how many high partials ring; soft notes are round and loud ones bright. A short knock of noise and a
//! low thump are the hammer and the frame. When the key goes up the damper stops the strings, unless the sustain pedal
//! holds them, and the top two octaves have no dampers at all.

use super::core::{cents, Partial, Rng, Svf};
use super::NoteInfo;

/// Partials per string at most.
pub const PARTIALS: usize = 22;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piano {
    /// How hard the hammers are, 0..1: brighter notes.
    pub bright: f32,
    /// Seconds a middle-C note's tail rings (to -60 dB); lower notes ring longer.
    pub decay: f32,
    /// Cents between the two strings of a note (honky-tonk: many).
    pub detune: f32,
    /// The hammer's knock and the frame's thump, 0..1.
    pub hammer: f32,
    /// Felt between hammer and string, 0..1: soft and muffled.
    pub felt: f32,
    /// How stiff the strings are (1: a grand's).
    pub stretch: f32,
    /// Seconds the damper takes once the key is up.
    pub release: f32,
    /// More of the high partials: a bright, tacky upright or an electric grand.
    pub tack: f32,
    pub level: f32,
}

impl Piano {
    pub const fn new() -> Piano {
        Piano { bright: 0.55, decay: 9.0, detune: 1.2, hammer: 0.35, felt: 0.0, stretch: 1.0, release: 0.25, tack: 0.0, level: 1.0 }
    }
}

impl Default for Piano {
    fn default() -> Self {
        Piano::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PianoVoice {
    parts: [Partial; PARTIALS * 2],
    n: usize,
    thump: Partial,
    knock: Svf,
    knock_env: f32,
    knock_fall: f32,
    rng: Rng,
    released: bool,
    sr: f32,
    key: u8,
    quiet: u32,
}

impl Default for PianoVoice {
    fn default() -> Self {
        PianoVoice {
            parts: [Partial::default(); PARTIALS * 2],
            n: 0,
            thump: Partial::default(),
            knock: Svf::default(),
            knock_env: 0.0,
            knock_fall: 0.0,
            rng: Rng::default(),
            released: false,
            sr: 48_000.0,
            key: 60,
            quiet: 0,
        }
    }
}

impl PianoVoice {
    pub fn start(&mut self, p: &Piano, note: &NoteInfo, sr: f32) {
        *self = PianoVoice { sr, key: note.key, ..PianoVoice::default() };
        let mut rng = Rng::new(note.seed);
        let f0 = note.hz;
        let k = f32::from(note.key) - 60.0;
        // Stiffness grows toward the treble.
        let b = (0.000_08 * p.stretch * (0.04 * k).exp()).clamp(0.000_01, 0.002);
        let hard = ((p.bright * 0.7 + note.vel * 0.55 + 0.25 * note.tone) * (1.0 - 0.65 * p.felt)).clamp(0.02, 1.2);
        // How fast the partials fall away with their number: soft hammers, steeply.
        let slope = 2.5 - 1.5 * hard - 0.5 * p.tack;
        let ring = (p.decay * (-k / 18.0).exp2()).clamp(0.4, 25.0);
        let fast = ring * 0.18;
        // Each partial: frequency and level, then the two strings.
        let mut found = [(0.0f32, 0.0f32); PARTIALS];
        let mut count = 0;
        let mut sum = 0.0;
        for h in 1..=PARTIALS {
            let hf = h as f32;
            let f = hf * f0 * (1.0 + b * hf * hf).sqrt();
            if f > sr * 0.45 || f > 16_000.0 {
                break;
            }
            // The hammer strikes about an eighth of the way along: a dip near the 8th partial.
            let place = 0.45 + 0.55 * (std::f32::consts::PI * hf / 8.2).sin().abs();
            // Felt takes out the highs above a cutoff that the hammer's speed moves.
            let cut = f0 * (2.0 + 22.0 * hard) * (1.0 - 0.6 * p.felt);
            let a = hf.powf(-slope.max(0.4)) * place / (1.0 + (f / cut.max(30.0)).powi(2));
            let a = a * (1.0 + p.tack * (hf / 8.0).min(1.5));
            found[count] = (f, a);
            count += 1;
            sum += a;
        }
        let norm = 0.6 / sum.max(1e-3);
        let mut n = 0;
        for &(f, a) in found.iter().take(count) {
            let a = a * norm;
            let d_fast = fast / (1.0 + f / 1500.0);
            let d_slow = ring / (1.0 + f / 3000.0);
            let spread = p.detune * (0.6 + 0.4 * rng.unit());
            self.parts[n] = Partial::new(f * cents(-spread * 0.5), a * 0.6, rng.unit(), d_fast, sr);
            self.parts[n + 1] = Partial::new(f * cents(spread * 0.5), a * 0.4, rng.unit(), d_slow, sr);
            n += 2;
        }
        self.n = n;
        // The frame's thump and the hammer's knock.
        let t_hz = (f0 * 0.5).clamp(45.0, 110.0);
        self.thump = Partial::new(t_hz, p.hammer * 0.12 * (0.3 + note.vel), 0.0, 0.09, sr);
        self.knock.set((600.0 + 4000.0 * hard).min(sr * 0.4), 0.2, sr);
        self.knock_env = p.hammer * 0.05 * (0.2 + note.vel);
        self.knock_fall = super::core::t60(0.025 + 0.02 * p.felt, sr);
        self.rng = rng;
    }

    pub fn release(&mut self, p: &Piano) {
        // The top keys have no dampers.
        if self.released || self.key >= 90 {
            return;
        }
        self.released = true;
        let k = f32::from(self.key) - 60.0;
        let secs = (p.release * (-k / 30.0).exp2()).clamp(0.05, 1.5);
        let sr = self.sr;
        for part in self.parts.iter_mut().take(self.n) {
            part.damp(secs, sr);
        }
    }

    pub fn choke(&mut self, secs: f32) {
        self.released = true;
        let sr = self.sr;
        for part in self.parts.iter_mut().take(self.n) {
            part.damp(secs, sr);
        }
    }

    pub fn render(&mut self, level: f32, p: &Piano, out: &mut [f32]) -> bool {
        let mut peak: f32 = 0.0;
        let level = level * p.level;
        for o in out.iter_mut() {
            let mut s = 0.0;
            for part in self.parts.iter_mut().take(self.n) {
                s += part.next();
            }
            s += self.thump.next();
            if self.knock_env > 1e-5 {
                s += self.knock.lp(self.rng.noise()) * self.knock_env;
                self.knock_env *= self.knock_fall;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_and_damps() {
        let sr = 48_000.0;
        let p = Piano::new();
        let note = NoteInfo { key: 60, vel: 0.7, hz: 261.63, level: 1.0, tone: 0.0, breath: 1.0, seed: 3 };
        let mut v = PianoVoice::default();
        v.start(&p, &note, sr);
        let mut out = vec![0.0; 4800];
        assert!(v.render(1.0, &p, &mut out));
        let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.05 && peak < 2.0, "{peak}");
        v.release(&p);
        let mut alive = true;
        for _ in 0..400 {
            out.iter_mut().for_each(|x| *x = 0.0);
            alive = v.render(1.0, &p, &mut out[..256]);
            if !alive {
                break;
            }
        }
        assert!(!alive, "the damper stops the note");
    }
}
