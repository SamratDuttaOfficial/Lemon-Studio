// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Blown, bowed and sung sounds: flutes (and the bansuri, pan flute, shakuhachi, ocarina), reeds (clarinet, saxophone,
//! oboe, shehnai, harmonica, accordion, harmonium), brass (trumpet, trombone, horn, tuba), bowed strings (violin to
//! double bass, the string section, erhu, sarangi) and voices (choirs).
//!
//! All of them are a tone and a noise shaped by resonances. The tone is a waveform chosen for the instrument: nearly a
//! sine for a flute, odd harmonics for a clarinet, every harmonic for a sax, a bow or a voice. It goes through a
//! low-pass that opens with the breath (brass gets brighter as it is blown harder and through the attack) and a few
//! fixed resonances: the body of a violin, the bell of a horn, the vowel of a voice. The noise is the air: the breath
//! across a flute's mouth hole, the hiss of a reed, the bow's rosin. It is loudest as a note speaks (the chiff) and stays
//! under it, following the breath. The Breath helper turns it up or down.

use super::core::{cents, soft, t60, Adsr, Biquad, Env, OnePole, Osc, Rng, Svf, Wave};
use super::NoteInfo;

/// Ensemble copies at most.
pub const UNISON: usize = 5;

/// A resonance: frequency, level and Q.
pub type Peak = (f32, f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Formant {
    pub src: Wave,
    pub width: f32,
    /// A pure sine at the note's pitch mixed in, 0..1 (flutes, ocarina, whistles).
    pub pure: f32,
    /// How bright the tone is, 0..1 (the low-pass's cutoff as a multiple of the note).
    pub bright: f32,
    /// The fixed resonances and how much of the tone goes around them unchanged.
    pub peaks: [Peak; 4],
    pub direct: f32,
    /// The air under the tone: level, the centre of its band (0: three times the note) and its Q.
    pub air: f32,
    pub air_hz: f32,
    pub air_q: f32,
    /// The burst of air as the note speaks.
    pub chiff: f32,
    /// The tone brightening through the attack (brass), and over how long.
    pub bloom: f32,
    pub bloom_time: f32,
    /// A rough flutter on the tone (a growl), 0..1.
    pub growl: f32,
    /// Players in the section, and how far apart they are tuned (cents) and placed (0..1).
    pub unison: usize,
    pub spread: f32,
    pub stereo: f32,
    /// A second reed this many cents up (an accordion's musette), 0: none.
    pub reed2: f32,
    pub level: f32,
}

impl Formant {
    pub const fn new() -> Formant {
        Formant {
            src: Wave::Saw,
            width: 0.5,
            pure: 0.0,
            bright: 0.5,
            peaks: [(0.0, 0.0, 1.0); 4],
            direct: 1.0,
            air: 0.0,
            air_hz: 0.0,
            air_q: 1.0,
            chiff: 0.0,
            bloom: 0.0,
            bloom_time: 0.1,
            growl: 0.0,
            unison: 1,
            spread: 0.0,
            stereo: 0.0,
            reed2: 0.0,
            level: 1.0,
        }
    }
}

impl Default for Formant {
    fn default() -> Self {
        Formant::new()
    }
}

/// Vowel resonances of a voice ("ah", "oh", "oo", "eh", "ee", "mm"), for a male and a female range.
pub const AH: [Peak; 4] = [(730.0, 1.0, 8.0), (1090.0, 0.6, 9.0), (2440.0, 0.3, 12.0), (3400.0, 0.12, 12.0)];
pub const AH_HIGH: [Peak; 4] = [(850.0, 1.0, 8.0), (1220.0, 0.6, 9.0), (2810.0, 0.3, 12.0), (3800.0, 0.12, 12.0)];
pub const OH: [Peak; 4] = [(570.0, 1.0, 8.0), (840.0, 0.5, 9.0), (2410.0, 0.15, 12.0), (3300.0, 0.06, 12.0)];
pub const OO: [Peak; 4] = [(300.0, 1.0, 8.0), (870.0, 0.3, 9.0), (2240.0, 0.08, 12.0), (3300.0, 0.03, 12.0)];
pub const EE: [Peak; 4] = [(270.0, 1.0, 8.0), (2290.0, 0.4, 10.0), (3010.0, 0.3, 12.0), (3700.0, 0.1, 12.0)];
pub const MM: [Peak; 4] = [(250.0, 1.0, 4.0), (1000.0, 0.05, 6.0), (2500.0, 0.02, 8.0), (0.0, 0.0, 1.0)];
/// A violin's body resonances.
pub const VIOLIN: [Peak; 4] = [(290.0, 0.9, 5.0), (460.0, 0.8, 5.0), (1050.0, 0.6, 4.0), (2900.0, 0.8, 3.0)];
/// A cello's.
pub const CELLO: [Peak; 4] = [(110.0, 0.9, 4.0), (230.0, 0.8, 5.0), (600.0, 0.6, 4.0), (1900.0, 0.5, 3.0)];
/// A brass bell.
pub const BRASS: [Peak; 4] = [(1200.0, 0.8, 3.0), (2500.0, 0.6, 3.0), (600.0, 0.4, 2.0), (0.0, 0.0, 1.0)];
/// A saxophone's bore.
pub const SAX: [Peak; 4] = [(520.0, 0.8, 4.0), (1400.0, 0.8, 4.0), (2700.0, 0.4, 5.0), (0.0, 0.0, 1.0)];
/// A double reed (oboe, shehnai): nasal.
pub const NASAL: [Peak; 4] = [(1100.0, 1.0, 5.0), (2700.0, 0.6, 5.0), (3800.0, 0.4, 6.0), (0.0, 0.0, 1.0)];
/// A free reed (harmonica, accordion, harmonium).
pub const REED: [Peak; 4] = [(800.0, 0.6, 3.0), (1900.0, 0.8, 4.0), (3500.0, 0.3, 4.0), (0.0, 0.0, 1.0)];

#[derive(Clone, Copy, Debug, Default)]
pub struct FormantVoice {
    osc: [Osc; UNISON],
    reed2: [Osc; UNISON],
    sine: Osc,
    detune: [f32; UNISON],
    pan: [f32; UNISON],
    tone_l: Svf,
    tone_r: Svf,
    peaks_l: [Biquad; 4],
    peaks_r: [Biquad; 4],
    air: Svf,
    chiff_f: Svf,
    flutter: OnePole,
    amp: Env,
    chiff: f32,
    chiff_fall: f32,
    t: f32,
    vel: f32,
    tone: f32,
    breath: f32,
    rng: Rng,
    sr: f32,
    hz: f32,
}

impl FormantVoice {
    pub fn start(&mut self, p: &Formant, amp: &Adsr, note: &NoteInfo, sr: f32, legato: bool) {
        if !legato {
            let mut rng = Rng::new(note.seed);
            *self = FormantVoice { sr, rng, ..FormantVoice::default() };
            let n = p.unison.clamp(1, UNISON);
            for i in 0..n {
                let x = if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 * 2.0 - 1.0 };
                // Players are never evenly out of tune.
                self.detune[i] = cents(x * p.spread + rng.soft_noise() * p.spread * 0.3);
                self.pan[i] = x * p.stereo;
                self.osc[i] = Osc::new(rng.unit());
                self.reed2[i] = Osc::new(rng.unit());
            }
            for (k, &(f, g, q)) in p.peaks.iter().enumerate() {
                if f > 0.0 && g > 0.0 {
                    self.peaks_l[k] = Biquad::bandpass(f, q, sr);
                    self.peaks_r[k] = Biquad::bandpass(f, q, sr);
                }
            }
            let air_hz = if p.air_hz > 0.0 { p.air_hz } else { note.hz * 3.0 };
            self.air.set(air_hz.clamp(200.0, sr * 0.4), (1.0 - 1.0 / p.air_q.max(1.0)).clamp(0.0, 0.9), sr);
            self.chiff_f.set((note.hz * 4.0).clamp(800.0, sr * 0.4), 0.5, sr);
            self.flutter = OnePole::new(25.0, sr);
            self.t = 0.0;
            // The burst of air as the note speaks; a legato note slurs on without one.
            self.chiff = p.chiff * (0.4 + 0.8 * note.vel) * note.breath.min(2.0);
            self.chiff_fall = t60(0.05 + 0.04 / (1.0 + note.hz / 400.0), sr);
        }
        self.vel = note.vel;
        self.tone = note.tone;
        self.breath = note.breath;
        self.hz = note.hz;
        self.amp.start(amp, sr);
    }

    pub fn release(&mut self) {
        self.amp.release();
    }

    pub fn choke(&mut self, secs: f32) {
        self.amp.fade(secs, self.sr);
    }

    pub fn render(&mut self, p: &Formant, hz: f32, level: f32, l: &mut [f32], r: &mut [f32]) -> bool {
        let sr = self.sr;
        let n = p.unison.clamp(1, UNISON);
        // The tone's cutoff for this chunk: blown harder, brighter; brass blooms through its attack.
        let bloom = if p.bloom > 0.0 { 1.0 - p.bloom * (-self.t / p.bloom_time.max(0.01)).exp() } else { 1.0 };
        let b = (p.bright * (0.6 + 0.6 * self.vel) * bloom + 0.25 * self.tone).clamp(0.02, 1.2);
        let cut = (hz * (1.0 + 24.0 * b * b)).clamp(150.0, sr * 0.45);
        self.tone_l.set(cut, 0.1, sr);
        self.tone_r.set(cut, 0.1, sr);
        self.t += l.len() as f32 / sr;
        let inc = hz / sr;
        let norm = 1.0 / (n as f32).sqrt();
        let stereo = n > 1 && p.stereo > 0.0;
        let reed2 = if p.reed2 > 0.0 { cents(p.reed2) } else { 0.0 };
        let air = p.air * self.breath;
        let level = level * p.level;
        for (lo, ro) in l.iter_mut().zip(r.iter_mut()) {
            let (mut a, mut c) = (0.0, 0.0);
            for i in 0..n {
                let mut v = self.osc[i].next(p.src, inc * self.detune[i], p.width);
                if reed2 > 0.0 {
                    v = 0.6 * v + 0.6 * self.reed2[i].next(p.src, inc * self.detune[i] * reed2, p.width);
                }
                if stereo {
                    let pr = 0.5 + 0.5 * self.pan[i];
                    a += v * (1.0 - pr);
                    c += v * pr;
                } else {
                    a += v;
                }
            }
            let (a, c) = if stereo { (a * norm * 1.4, c * norm * 1.4) } else { (a * norm, a * norm) };
            let pure = if p.pure > 0.0 { p.pure * self.sine.next(Wave::Sine, inc, 0.5) } else { 0.0 };
            let mut tl = self.tone_l.lp(a) * (1.0 - p.pure) + pure;
            let mut tr = if stereo { self.tone_r.lp(c) * (1.0 - p.pure) + pure } else { tl };
            if p.growl > 0.0 {
                let f = 1.0 + p.growl * 3.0 * self.flutter.lp(self.rng.noise());
                tl *= f;
                tr *= f;
            }
            // The resonances.
            let (mut ol, mut or) = (tl * p.direct, tr * p.direct);
            for k in 0..4 {
                let g = p.peaks[k].1;
                if g > 0.0 && p.peaks[k].0 > 0.0 {
                    ol += self.peaks_l[k].run(tl) * g * 2.0;
                    if stereo {
                        or += self.peaks_r[k].run(tr) * g * 2.0;
                    }
                }
            }
            if !stereo {
                or = ol;
            }
            let e = self.amp.next();
            // The air follows the breath, a little unsteadily.
            let mut noise = 0.0;
            if air > 0.0 {
                noise += self.air.bp(self.rng.noise()) * air * (0.6 + 0.4 * e) * 1.5;
            }
            if self.chiff > 1e-5 {
                noise += self.chiff_f.bp(self.rng.noise()) * self.chiff * 1.5;
                self.chiff *= self.chiff_fall;
            }
            let gain = e * level * 0.5;
            *lo += soft(ol) * gain + noise * gain;
            *ro += soft(or) * gain + noise * gain;
        }
        !self.amp.done()
    }
}
