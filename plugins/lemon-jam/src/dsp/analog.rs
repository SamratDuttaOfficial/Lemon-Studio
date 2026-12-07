// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The analog-style synthesizer: leads, basses, pads, plucks, brass and string machines, arps, chip tunes.
//!
//! Two oscillators (and a square an octave down, and noise) go through a resonant filter whose cutoff its own envelope
//! sweeps, then the amplitude envelope. Several copies of each oscillator a few cents apart (unison) spread across the
//! stereo field make the wide "supersaw". The filter's cutoff follows the key, the velocity and a slow LFO; driving it
//! harder adds the squelch of an acid bass.

use super::core::{cents, soft, Adsr, Env, Lfo, Osc, Rng, Svf, Wave};
use super::NoteInfo;

/// Unison copies at most.
pub const UNISON: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// 12 dB per octave low-pass.
    Lp12,
    /// 24 dB per octave low-pass (two in a row).
    Lp24,
    Bp,
    Hp,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Analog {
    pub w1: Wave,
    pub w2: Wave,
    /// The second oscillator's level and tuning (semitones and cents).
    pub mix2: f32,
    pub semi2: f32,
    pub fine2: f32,
    /// A square an octave down, and noise.
    pub sub: f32,
    pub noise: f32,
    /// A pulse's width, 0..1.
    pub width: f32,
    /// Copies of each oscillator, how far apart (cents) and how wide in stereo (0..1).
    pub unison: usize,
    pub spread: f32,
    pub stereo: f32,
    pub filter: Filter,
    /// Cutoff in Hz, resonance 0..1.
    pub cutoff: f32,
    pub res: f32,
    /// How far the filter envelope opens it, in octaves; how much it follows the key (1: fully) and the velocity
    /// (octaves at full velocity).
    pub env_amt: f32,
    pub track: f32,
    pub vel_amt: f32,
    pub fenv: Adsr,
    /// Overdrive into the filter.
    pub drive: f32,
    /// The LFO: rate, and how far it moves the cutoff (octaves) and the pulse width.
    pub lfo_rate: f32,
    pub lfo_cut: f32,
    pub lfo_pw: f32,
    pub level: f32,
}

impl Analog {
    pub const fn new() -> Analog {
        Analog {
            w1: Wave::Saw,
            w2: Wave::Saw,
            mix2: 0.0,
            semi2: 0.0,
            fine2: 0.0,
            sub: 0.0,
            noise: 0.0,
            width: 0.5,
            unison: 1,
            spread: 0.0,
            stereo: 0.0,
            filter: Filter::Lp24,
            cutoff: 2000.0,
            res: 0.2,
            env_amt: 2.0,
            track: 0.5,
            vel_amt: 1.0,
            fenv: Adsr::new(0.005, 0.4, 0.3, 0.3),
            drive: 0.0,
            lfo_rate: 0.0,
            lfo_cut: 0.0,
            lfo_pw: 0.0,
            level: 1.0,
        }
    }
}

impl Default for Analog {
    fn default() -> Self {
        Analog::new()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AnalogVoice {
    o1: [Osc; UNISON],
    o2: [Osc; UNISON],
    sub: Osc,
    detune: [f32; UNISON],
    pan: [f32; UNISON],
    f: [Svf; 4],
    amp: Env,
    fenv: Env,
    lfo: Lfo,
    rng: Rng,
    vel: f32,
    tone: f32,
    key: f32,
    sr: f32,
}

impl AnalogVoice {
    /// Starts a note (`legato`: the envelopes go on from where they are).
    pub fn start(&mut self, p: &Analog, amp: &Adsr, note: &NoteInfo, sr: f32, legato: bool) {
        if !legato {
            let mut rng = Rng::new(note.seed);
            *self = AnalogVoice { sr, rng, ..AnalogVoice::default() };
            let n = p.unison.clamp(1, UNISON);
            for i in 0..n {
                let x = if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 * 2.0 - 1.0 };
                self.detune[i] = cents(x * p.spread);
                self.pan[i] = x * p.stereo;
                self.o1[i] = Osc::new(rng.unit());
                self.o2[i] = Osc::new(rng.unit());
            }
            self.lfo.phase = rng.unit();
        }
        self.vel = note.vel;
        self.tone = note.tone;
        self.key = f32::from(note.key);
        self.amp.start(amp, sr);
        self.fenv.start(&p.fenv, sr);
    }

    pub fn release(&mut self) {
        self.amp.release();
        self.fenv.release();
    }

    pub fn choke(&mut self, secs: f32) {
        self.amp.fade(secs, self.sr);
    }

    /// Adds a chunk in stereo; false once the amplitude envelope has ended.
    pub fn render(&mut self, p: &Analog, hz: f32, level: f32, l: &mut [f32], r: &mut [f32]) -> bool {
        let sr = self.sr;
        let n = p.unison.clamp(1, UNISON);
        // The cutoff for this chunk: envelope, key, velocity, LFO and the Tone knob.
        let fe = self.fenv.level();
        let lfo = if p.lfo_rate > 0.0 { self.lfo.next(p.lfo_rate * l.len() as f32, sr) } else { 0.0 };
        let oct = p.env_amt * fe + p.track * (self.key - 60.0) / 12.0 + p.vel_amt * (self.vel - 0.7) + p.lfo_cut * lfo + 1.5 * self.tone;
        let cut = (p.cutoff * oct.exp2()).clamp(30.0, sr * 0.45);
        for f in self.f.iter_mut() {
            f.set(cut, p.res, sr);
        }
        let inc1 = hz / sr;
        let inc2 = hz * (p.semi2 / 12.0).exp2() * cents(p.fine2) / sr;
        let width = (p.width + p.lfo_pw * lfo * 0.4).clamp(0.05, 0.95);
        let norm = 1.0 / (n as f32).sqrt();
        let drive = 1.0 + p.drive * 6.0;
        let stereo = p.stereo > 0.0 && n > 1;
        for (lo, ro) in l.iter_mut().zip(r.iter_mut()) {
            let (mut sl, mut srt) = (0.0, 0.0);
            for i in 0..n {
                let mut v = self.o1[i].next(p.w1, inc1 * self.detune[i], width);
                if p.mix2 > 0.0 {
                    v += p.mix2 * self.o2[i].next(p.w2, inc2 * self.detune[i], width);
                }
                if stereo {
                    let pr = 0.5 + 0.5 * self.pan[i];
                    sl += v * (1.0 - pr);
                    srt += v * pr;
                } else {
                    sl += v;
                }
            }
            let mut extra = 0.0;
            if p.sub > 0.0 {
                extra += p.sub * self.sub.next(Wave::Square, inc1 * 0.5, 0.5);
            }
            if p.noise > 0.0 {
                extra += p.noise * self.rng.noise();
            }
            let (a, b) = if stereo { (sl * norm * 1.4 + extra, srt * norm * 1.4 + extra) } else { (sl * norm + extra, 0.0) };
            let a = if p.drive > 0.0 { soft(a * drive) } else { a };
            let b = if p.drive > 0.0 { soft(b * drive) } else { b };
            let fa = match p.filter {
                Filter::Lp12 => self.f[0].lp(a),
                Filter::Lp24 => {
                    let x = self.f[0].lp(a);
                    self.f[1].lp(x)
                }
                Filter::Bp => self.f[0].bp(a),
                Filter::Hp => self.f[0].hp(a),
            };
            let e = self.amp.next() * level * p.level * 0.5;
            self.fenv.next();
            if stereo {
                let fb = match p.filter {
                    Filter::Lp12 => self.f[2].lp(b),
                    Filter::Lp24 => {
                        let x = self.f[2].lp(b);
                        self.f[3].lp(x)
                    }
                    Filter::Bp => self.f[2].bp(b),
                    Filter::Hp => self.f[2].hp(b),
                };
                *lo += fa * e;
                *ro += fb * e;
            } else {
                *lo += fa * e;
                *ro += fa * e;
            }
        }
        !self.amp.done()
    }
}
