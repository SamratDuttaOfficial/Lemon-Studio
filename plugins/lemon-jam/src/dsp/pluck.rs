// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Plucked and struck strings: guitars, basses, harp, koto, sitar, banjo, ukulele, mandolin, santoor, harpsichord.
//!
//! A string is a delay line one period long that feeds itself (Karplus-Strong): the line starts full of a short burst
//! (the pick), and every pass through a gentle low-pass takes a little of the highs, so the tone starts bright and
//! mellows as it rings, as a real string does. An all-pass inside the loop tunes the period to a fraction of a sample;
//! the loop gain sets how long the string rings. Where the pick hits the string takes out the harmonics that have a node
//! there, which is most of the difference between a twang near the bridge and a soft tone over the sound hole. A second
//! string slightly out of tune (or an octave up) makes a course: a 12-string, a mandolin or a santoor. The sitar's bridge
//! buzz shortens the string as it swings wide. A few resonances after the string stand for the wooden body.

use super::core::{cents, ftz, pole, Allpass, Biquad, Delay, Rng};
use super::NoteInfo;

/// How the string is set going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Excite {
    /// A plectrum: a bright, noisy burst.
    Pick,
    /// A finger or thumb: rounder and darker.
    Finger,
    /// A hammer (santoor, dulcimer): a short knock at one place.
    Hammer,
    /// A bass slap: very bright with a thump.
    Slap,
}

/// One body resonance: frequency, Q and level.
pub type Res = (f32, f32, f32);

/// A plucked string's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pluck {
    pub excite: Excite,
    /// How bright the pluck is, 0..1 (velocity brightens it further).
    pub bright: f32,
    /// Seconds a note around middle C rings (to -60 dB); lower notes ring longer.
    pub decay: f32,
    /// How much faster the highs die than the fundamental, 0..1.
    pub damp: f32,
    /// Where the string is plucked, as a share of its length from the bridge (0.05..0.5).
    pub pick: f32,
    /// An electric pickup's place (0: none, an acoustic string); shapes the tone like the pick does.
    pub pickup: f32,
    /// Seconds the string rings on once the key is let go (a finger damping it).
    pub release: f32,
    /// A second string: its level (0: none) and its tuning in cents (1200: an octave up).
    pub course: f32,
    pub course_cents: f32,
    /// The sitar's buzzing bridge, 0..1.
    pub buzz: f32,
    /// The body: up to four resonances, and how much of the sound goes through them.
    pub body: [Res; 4],
    pub body_mix: f32,
    pub level: f32,
}

impl Pluck {
    pub const fn new() -> Pluck {
        Pluck {
            excite: Excite::Pick,
            bright: 0.6,
            decay: 3.0,
            damp: 0.4,
            pick: 0.18,
            pickup: 0.0,
            release: 0.3,
            course: 0.0,
            course_cents: 0.0,
            buzz: 0.0,
            body: [(0.0, 1.0, 0.0); 4],
            body_mix: 0.0,
            level: 1.0,
        }
    }
}

impl Default for Pluck {
    fn default() -> Self {
        Pluck::new()
    }
}

/// An acoustic guitar's body: the air resonance, the top plate and two higher modes.
pub const GUITAR_BODY: [Res; 4] = [(98.0, 4.0, 1.2), (204.0, 5.0, 1.0), (396.0, 4.0, 0.7), (1150.0, 2.0, 0.35)];
/// A classical guitar: a deeper, rounder body.
pub const NYLON_BODY: [Res; 4] = [(92.0, 4.0, 1.3), (185.0, 5.0, 1.0), (340.0, 4.0, 0.6), (900.0, 2.0, 0.25)];
/// A small body (ukulele, mandolin).
pub const SMALL_BODY: [Res; 4] = [(240.0, 4.0, 1.0), (460.0, 4.0, 0.8), (880.0, 3.0, 0.6), (2200.0, 2.0, 0.3)];
/// A banjo's drum head: bright and nasal.
pub const BANJO_BODY: [Res; 4] = [(330.0, 3.0, 0.8), (820.0, 3.0, 1.0), (1700.0, 3.0, 0.9), (3200.0, 2.0, 0.6)];
/// A sitar's gourd.
pub const SITAR_BODY: [Res; 4] = [(140.0, 4.0, 1.0), (300.0, 5.0, 0.9), (1050.0, 3.0, 0.8), (2600.0, 2.0, 0.5)];
/// A harp's sound board.
pub const HARP_BODY: [Res; 4] = [(120.0, 3.0, 1.0), (260.0, 3.0, 0.8), (600.0, 3.0, 0.6), (1500.0, 2.0, 0.3)];
/// A koto's long wooden body.
pub const KOTO_BODY: [Res; 4] = [(180.0, 4.0, 1.0), (450.0, 4.0, 0.8), (1300.0, 3.0, 0.7), (2900.0, 2.0, 0.4)];
/// A santoor's box.
pub const SANTOOR_BODY: [Res; 4] = [(250.0, 4.0, 0.8), (700.0, 4.0, 1.0), (1800.0, 3.0, 0.8), (3600.0, 2.0, 0.5)];
/// A harpsichord's case.
pub const HARPSICHORD_BODY: [Res; 4] = [(150.0, 3.0, 0.8), (520.0, 3.0, 0.9), (1400.0, 3.0, 0.8), (3300.0, 2.0, 0.6)];

/// One string of a voice: its loop and filters.
#[derive(Clone, Copy, Debug, Default)]
struct Str {
    /// Whole samples of the loop line read back, the fractional rest in the all-pass.
    n: usize,
    frac: f32,
    ap: Allpass,
    /// The loop's low-pass: coefficient and state.
    a: f32,
    lp: f32,
    /// The loop gain per sample period.
    g: f32,
    level: f32,
    hz: f32,
    active: bool,
}

impl Str {
    /// The loop low-pass's phase delay (samples) and gain at `hz`.
    fn lowpass_at(a: f32, hz: f32, sr: f32) -> (f32, f32) {
        let w = std::f32::consts::TAU * hz / sr;
        let b = 1.0 - a;
        let delay = (b * w.sin()).atan2(1.0 - b * w.cos()) / w;
        let gain = a / (1.0 - 2.0 * b * w.cos() + b * b).sqrt();
        (delay, gain)
    }

    /// Tunes the loop to `hz` (its period: whole samples and the all-pass's fraction).
    fn period(&mut self, hz: f32, sr: f32) {
        let hz = hz.clamp(20.0, sr * 0.3);
        self.hz = hz;
        let (lp_delay, _) = Self::lowpass_at(self.a, hz, sr);
        let total = (sr / hz - lp_delay).max(2.5);
        let n = (total - 0.5).floor().max(2.0);
        self.n = n as usize;
        self.frac = total - n;
        self.ap.c = Allpass::for_delay(self.frac);
    }

    /// The loop gain for a ring of `t60` seconds at the tuned pitch.
    fn ring(&mut self, t60: f32, sr: f32) {
        let (_, lp_gain) = Self::lowpass_at(self.a, self.hz, sr);
        let per_period = 10f32.powf(-3.0 / (self.hz * t60.max(0.005)));
        self.g = (per_period / lp_gain.max(1e-3)).min(0.99995);
    }
}

/// A plucked string voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct PluckVoice {
    s: [Str; 2],
    body: [Biquad; 4],
    body_gain: [f32; 4],
    quiet: u32,
    released: bool,
    sr: f32,
    /// The sitar's bridge: the last output (its swing shortens the string).
    swing: f32,
}

impl PluckVoice {
    /// Plucks: `lines` are the voice's two string lines, `scratch` room for one period's burst.
    pub fn start(&mut self, p: &Pluck, note: &NoteInfo, lines: &mut [Delay; 2], scratch: &mut [f32], sr: f32) {
        *self = PluckVoice { sr, ..PluckVoice::default() };
        let mut rng = Rng::new(note.seed);
        let hz = note.hz;
        // Lower notes ring longer, about as the square root of the period.
        let ring = p.decay * (261.6 / hz).powf(0.5).clamp(0.35, 3.0);
        // The loop low-pass: its cutoff a multiple of the fundamental, so every note mellows alike.
        let tone = (1.0 - p.damp + 0.15 * note.tone).clamp(0.0, 1.0);
        let cutoff = (hz * (1.5 + tone * tone * 40.0)).min(sr * 0.45);
        let a = pole(cutoff, sr).clamp(0.05, 0.999);
        let strings = if p.course > 0.0 { 2 } else { 1 };
        for i in 0..strings {
            let f = if i == 0 { hz } else { hz * cents(p.course_cents + rng.soft_noise() * 2.0) };
            let st = &mut self.s[i];
            st.a = a;
            st.period(f, sr);
            st.ring(if i == 0 { ring } else { ring * 0.85 }, sr);
            st.level = if i == 0 { 1.0 } else { p.course };
            st.lp = 0.0;
            st.ap.reset();
            let line = &mut lines[i];
            st.active = st.n + 8 < line.len() && st.n * 2 <= scratch.len();
            if st.active {
                fill(line, st.n, p, note, &mut rng, sr, f, scratch);
            }
        }
        for (k, &(f, q, g)) in p.body.iter().enumerate() {
            if f > 0.0 && g > 0.0 {
                self.body[k] = Biquad::bandpass(f, q, sr);
                self.body_gain[k] = g;
            }
        }
    }

    pub fn release(&mut self, p: &Pluck) {
        if !self.released {
            self.released = true;
            let sr = self.sr;
            for st in self.s.iter_mut().filter(|s| s.active) {
                st.ring(p.release.max(0.02), sr);
            }
        }
    }

    /// Fades the string out within `secs` (the voice is wanted for another note).
    pub fn choke(&mut self, secs: f32) {
        self.released = true;
        let sr = self.sr;
        for st in self.s.iter_mut().filter(|s| s.active) {
            st.ring(secs.max(0.005), sr);
        }
    }

    /// Slides the strings to `hz`, keeping their ring.
    pub fn bend(&mut self, hz: f32) {
        let sr = self.sr;
        let base = self.s[0].hz.max(1.0);
        if (hz - base).abs() < 0.01 {
            return;
        }
        for st in self.s.iter_mut().filter(|s| s.active) {
            let g = st.g;
            st.period(st.hz * hz / base, sr);
            st.g = g;
        }
    }

    /// Adds `out.len()` samples at `level`; false once the string has died away.
    pub fn render(&mut self, p: &Pluck, lines: &mut [Delay; 2], level: f32, out: &mut [f32]) -> bool {
        let body_mix = p.body_mix.clamp(0.0, 1.0);
        let mut chunk_peak: f32 = 0.0;
        for o in out.iter_mut() {
            let mut sum = 0.0;
            for (i, st) in self.s.iter_mut().enumerate() {
                if !st.active {
                    continue;
                }
                let line = &mut lines[i];
                let y = if p.buzz > 0.0 && i == 0 {
                    // The bridge: the wider the swing, the shorter the string.
                    let d = (st.n as f32 - 1.0 + st.frac - p.buzz * 5.0 * self.swing.abs().min(1.0)).max(2.0);
                    line.read(d)
                } else {
                    st.ap.run(line.tap(st.n - 1))
                };
                st.lp = ftz(st.lp + st.a * (y - st.lp));
                line.push(st.g * st.lp);
                let mut s = st.lp;
                if p.pickup > 0.0 {
                    let k = ((st.n as f32) * p.pickup) as usize;
                    // The line holds the string scaled by its loop gain, near 1 while it rings (dividing it back out
                    // would blow up a string being choked, whose gain is tiny).
                    s = 0.7 * (s - 0.9 * line.tap(k.max(1)));
                }
                sum += s * st.level;
            }
            self.swing = sum;
            let mut b = 0.0;
            if body_mix > 0.0 {
                for k in 0..4 {
                    if self.body_gain[k] > 0.0 {
                        b += self.body[k].run(sum) * self.body_gain[k];
                    }
                }
            }
            let v = (sum * (1.0 - body_mix) + b * body_mix * 1.6) * level * p.level;
            chunk_peak = chunk_peak.max(v.abs());
            *o += v;
        }
        if chunk_peak < 2e-5 {
            self.quiet += 1;
        } else {
            self.quiet = 0;
        }
        // Silent for a few chunks in a row (a pluck starts loud, so this is its end).
        self.quiet < 6
    }
}

/// Fills one period of `line` (`n` samples) with the pick's burst, worked out in `scratch` (2 n long at least).
#[allow(clippy::too_many_arguments)]
fn fill(line: &mut Delay, n: usize, p: &Pluck, note: &NoteInfo, rng: &mut Rng, sr: f32, hz: f32, scratch: &mut [f32]) {
    let (burst, shaped) = scratch.split_at_mut(n);
    let shaped = &mut shaped[..n];
    let bright = (p.bright * (0.55 + 0.6 * note.vel) + 0.25 * note.tone).clamp(0.02, 1.0);
    let cutoff = (hz * (1.0 + 60.0 * bright * bright)).min(sr * 0.45);
    let a = pole(cutoff, sr);
    let (mut lp, mut lp2) = (0.0f32, 0.0f32);
    let center = p.pick.clamp(0.02, 0.5) * n as f32;
    for (i, b) in burst.iter_mut().enumerate() {
        let x = match p.excite {
            Excite::Pick => rng.noise(),
            Excite::Slap => rng.noise() * 1.2 + if i < n / 8 { 0.6 } else { 0.0 },
            Excite::Finger => {
                // A rounded hump with a little noise on it.
                let t = i as f32 / n as f32;
                let hump = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
                hump - 0.5 + 0.35 * rng.noise()
            }
            Excite::Hammer => {
                let d = (i as f32 - center).abs() / (n as f32 * 0.04 + 1.0);
                (-d * d).exp() * 2.0 + 0.1 * rng.noise()
            }
        };
        lp += a * (x - lp);
        lp2 += a * (lp - lp2);
        *b = if p.excite == Excite::Finger { lp2 } else { lp };
    }
    // The pick's place: a comb that takes out the harmonics with a node there.
    let pk = ((p.pick.clamp(0.02, 0.5) * n as f32).round() as usize).clamp(1, n - 1);
    let mut mean = 0.0;
    for i in 0..n {
        shaped[i] = burst[i] - 0.85 * burst[(i + n - pk) % n];
        mean += shaped[i];
    }
    mean /= n as f32;
    let mut peak: f32 = 1e-6;
    for v in shaped.iter_mut() {
        *v -= mean;
        peak = peak.max(v.abs());
    }
    line.clear();
    for v in shaped.iter() {
        line.push(v / peak);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(key: u8) -> NoteInfo {
        NoteInfo { key, vel: 0.8, hz: super::super::core::key_hz(f32::from(key)), level: 1.0, tone: 0.0, breath: 1.0, seed: 7 }
    }

    /// The string sounds at the note's pitch: an autocorrelation peak at the period of a sustained low note.
    #[test]
    fn tuned_to_the_note() {
        let sr = 48_000.0;
        let p = Pluck { bright: 0.2, damp: 0.7, decay: 4.0, ..Pluck::new() };
        let mut lines = [Delay::new(4096), Delay::new(4096)];
        let mut scratch = vec![0.0; 8192];
        let mut v = PluckVoice::default();
        v.start(&p, &note(45), &mut lines, &mut scratch, sr);
        let mut out = vec![0.0; 48_000];
        v.render(&p, &mut lines, 1.0, &mut out);
        let seg = &out[12_000..24_000];
        let corr = |lag: usize| seg.iter().zip(&seg[lag..]).map(|(a, b)| a * b).sum::<f32>();
        let best = (300..600).max_by(|&a, &b| corr(a).total_cmp(&corr(b))).unwrap();
        // Refine between samples (a parabola through the peak and its neighbours).
        let (y0, y1, y2) = (corr(best - 1), corr(best), corr(best + 1));
        let lag = best as f32 + 0.5 * (y0 - y2) / (y0 - 2.0 * y1 + y2);
        let hz = sr / lag;
        assert!((hz - 110.0).abs() < 0.8, "{hz}");
    }

    #[test]
    fn dies_away_after_release() {
        let sr = 48_000.0;
        let p = Pluck::new();
        let mut lines = [Delay::new(4096), Delay::new(4096)];
        let mut scratch = vec![0.0; 8192];
        let mut v = PluckVoice::default();
        v.start(&p, &note(60), &mut lines, &mut scratch, sr);
        let mut out = vec![0.0; 256];
        assert!(v.render(&p, &mut lines, 1.0, &mut out));
        v.release(&p);
        let mut alive = true;
        for _ in 0..2000 {
            out.iter_mut().for_each(|x| *x = 0.0);
            alive = v.render(&p, &mut lines, 1.0, &mut out);
            if !alive {
                break;
            }
        }
        assert!(!alive);
    }
}
