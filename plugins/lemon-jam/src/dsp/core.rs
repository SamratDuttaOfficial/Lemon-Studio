// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The building blocks every instrument shares: noise, envelopes, filters, oscillators and delay lines. All of them run
//! sample by sample in single precision, never allocate once made, and flush values too small to hear to zero in their
//! feedback paths, so a long quiet tail never turns into denormals.

use std::f32::consts::{PI, TAU};

/// A value too small to hear in a feedback path, as zero.
#[inline]
pub fn ftz(x: f32) -> f32 {
    if x.abs() < 1e-15 { 0.0 } else { x }
}

/// Frequency of MIDI key `key` (69 = A 440 Hz), fractional keys allowed.
#[inline]
pub fn key_hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

/// A ratio of `cents` hundredths of a semitone.
#[inline]
pub fn cents(c: f32) -> f32 {
    (c / 1200.0).exp2()
}

/// Decibels to a gain.
#[inline]
pub fn db(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}

/// A soft clipper: about linear for small values, never above 1 (a rational fit of tanh).
#[inline]
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// The per-sample factor that takes a level down 60 dB in `secs` seconds at sample rate `sr`.
#[inline]
pub fn t60(secs: f32, sr: f32) -> f32 {
    if secs <= 0.0 { 0.0 } else { (-6.907_755 / (secs * sr)).exp() }
}

/// The one-pole smoothing coefficient for a cutoff of `hz` at sample rate `sr`.
#[inline]
pub fn pole(hz: f32, sr: f32) -> f32 {
    1.0 - (-TAU * hz.clamp(1.0, sr * 0.49) / sr).exp()
}

/// A sine of `p` turns (any value), within about 0.1 % of the real one: cheap enough for many oscillators at once.
#[inline]
pub fn sin_turns(p: f32) -> f32 {
    let x = p - (p + 0.5).floor();
    let y = x * (8.0 - 16.0 * x.abs());
    y * (0.775 + 0.225 * y.abs())
}

/// A fast, repeatable noise source (xorshift).
#[derive(Clone, Copy, Debug)]
pub struct Rng(u32);

impl Default for Rng {
    fn default() -> Self {
        Rng::new(1)
    }
}

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9).max(1))
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// White noise in -1..1.
    #[inline]
    pub fn noise(&mut self) -> f32 {
        (self.next_u32() as i32 as f32) * (1.0 / 2_147_483_648.0)
    }

    /// A value in 0..1.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// A value in -1..1 that is more often near 0 (the sum of two).
    #[inline]
    pub fn soft_noise(&mut self) -> f32 {
        (self.unit() + self.unit()) - 1.0
    }
}

/// An attack, decay, sustain, release shape: times in seconds (the decay and release to -60 dB), sustain a level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adsr {
    pub a: f32,
    pub d: f32,
    pub s: f32,
    pub r: f32,
}

impl Adsr {
    pub const fn new(a: f32, d: f32, s: f32, r: f32) -> Adsr {
        Adsr { a, d, s, r }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Stage {
    #[default]
    Idle,
    Attack,
    Decay,
    Release,
}

/// An envelope running an `Adsr`: a straight attack, then exponential falls to the sustain level and, once released,
/// to silence. Started again while sounding, it rises from where it is (no click).
#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    stage: Stage,
    level: f32,
    rise: f32,
    fall: f32,
    sustain: f32,
    release: f32,
}

impl Env {
    pub fn start(&mut self, e: &Adsr, sr: f32) {
        self.stage = Stage::Attack;
        self.rise = if e.a <= 0.0005 { 1.0 } else { 1.0 / (e.a * sr) };
        self.fall = t60(e.d.max(0.001), sr);
        self.sustain = e.s.clamp(0.0, 1.0);
        self.release = t60(e.r.max(0.002), sr);
    }

    /// The key went up: fall to silence at the release rate.
    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }

    /// Fall to silence in `secs` instead (a voice taken for another note, a choked cymbal).
    pub fn fade(&mut self, secs: f32, sr: f32) {
        if self.stage != Stage::Idle {
            self.release = t60(secs, sr);
            self.stage = Stage::Release;
        }
    }

    pub fn done(&self) -> bool {
        self.stage == Stage::Idle
    }

    pub fn released(&self) -> bool {
        matches!(self.stage, Stage::Release | Stage::Idle)
    }

    pub fn level(&self) -> f32 {
        self.level
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => 0.0,
            Stage::Attack => {
                self.level += self.rise;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
                self.level
            }
            Stage::Decay => {
                self.level = self.sustain + (self.level - self.sustain) * self.fall;
                if self.sustain <= 0.0 && self.level < 1e-4 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
                self.level
            }
            Stage::Release => {
                self.level *= self.release;
                if self.level < 1e-4 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
                self.level
            }
        }
    }
}

/// A one-pole low-pass (its high-pass is the input less it).
#[derive(Clone, Copy, Debug, Default)]
pub struct OnePole {
    pub a: f32,
    pub y: f32,
}

impl OnePole {
    pub fn new(hz: f32, sr: f32) -> OnePole {
        OnePole { a: pole(hz, sr), y: 0.0 }
    }

    pub fn set(&mut self, hz: f32, sr: f32) {
        self.a = pole(hz, sr);
    }

    #[inline]
    pub fn lp(&mut self, x: f32) -> f32 {
        self.y = ftz(self.y + self.a * (x - self.y));
        self.y
    }

    #[inline]
    pub fn hp(&mut self, x: f32) -> f32 {
        x - self.lp(x)
    }
}

/// A state-variable filter (the trapezoidal "TPT" form): low-, band- and high-pass at once, stable while its cutoff
/// moves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Svf {
    /// `res` from 0 (no resonance) to 1 (close to ringing).
    pub fn set(&mut self, hz: f32, res: f32, sr: f32) {
        let g = (PI * hz.clamp(10.0, sr * 0.45) / sr).tan();
        self.k = 2.0 - 1.95 * res.clamp(0.0, 1.0);
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    /// (low-pass, band-pass, high-pass) of `x`.
    #[inline]
    pub fn run(&mut self, x: f32) -> (f32, f32, f32) {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = ftz(2.0 * v1 - self.ic1);
        self.ic2 = ftz(2.0 * v2 - self.ic2);
        (v2, v1, x - self.k * v1 - v2)
    }

    #[inline]
    pub fn lp(&mut self, x: f32) -> f32 {
        self.run(x).0
    }

    #[inline]
    pub fn bp(&mut self, x: f32) -> f32 {
        self.run(x).1
    }

    #[inline]
    pub fn hp(&mut self, x: f32) -> f32 {
        self.run(x).2
    }

    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
}

/// A biquad filter (the Audio EQ Cookbook's shapes), transposed direct form II.
#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn from(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Biquad {
        Biquad { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0, z1: 0.0, z2: 0.0 }
    }

    fn w(hz: f32, sr: f32) -> (f32, f32) {
        let w = TAU * hz.clamp(10.0, sr * 0.45) / sr;
        (w.cos(), w.sin())
    }

    /// A band-pass whose peak is at 0 dB.
    pub fn bandpass(hz: f32, q: f32, sr: f32) -> Biquad {
        let (c, s) = Self::w(hz, sr);
        let alpha = s / (2.0 * q.max(0.1));
        Self::from(alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * c, 1.0 - alpha)
    }

    pub fn lowpass(hz: f32, q: f32, sr: f32) -> Biquad {
        let (c, s) = Self::w(hz, sr);
        let alpha = s / (2.0 * q.max(0.1));
        Self::from((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha)
    }

    pub fn highpass(hz: f32, q: f32, sr: f32) -> Biquad {
        let (c, s) = Self::w(hz, sr);
        let alpha = s / (2.0 * q.max(0.1));
        Self::from((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha)
    }

    /// A bell of `gain_db` around `hz`.
    pub fn peak(hz: f32, q: f32, gain_db: f32, sr: f32) -> Biquad {
        let (c, s) = Self::w(hz, sr);
        let a = 10f32.powf(gain_db / 40.0);
        let alpha = s / (2.0 * q.max(0.1));
        Self::from(1.0 + alpha * a, -2.0 * c, 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * c, 1.0 - alpha / a)
    }

    pub fn low_shelf(hz: f32, gain_db: f32, sr: f32) -> Biquad {
        let (c, s) = Self::w(hz, sr);
        let a = 10f32.powf(gain_db / 40.0);
        let alpha = s / 2.0 * 2f32.sqrt();
        let sq = 2.0 * a.sqrt() * alpha;
        Self::from(
            a * ((a + 1.0) - (a - 1.0) * c + sq),
            2.0 * a * ((a - 1.0) - (a + 1.0) * c),
            a * ((a + 1.0) - (a - 1.0) * c - sq),
            (a + 1.0) + (a - 1.0) * c + sq,
            -2.0 * ((a - 1.0) + (a + 1.0) * c),
            (a + 1.0) + (a - 1.0) * c - sq,
        )
    }

    pub fn high_shelf(hz: f32, gain_db: f32, sr: f32) -> Biquad {
        let (c, s) = Self::w(hz, sr);
        let a = 10f32.powf(gain_db / 40.0);
        let alpha = s / 2.0 * 2f32.sqrt();
        let sq = 2.0 * a.sqrt() * alpha;
        Self::from(
            a * ((a + 1.0) + (a - 1.0) * c + sq),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
            a * ((a + 1.0) + (a - 1.0) * c - sq),
            (a + 1.0) - (a - 1.0) * c + sq,
            2.0 * ((a - 1.0) - (a + 1.0) * c),
            (a + 1.0) - (a - 1.0) * c - sq,
        )
    }

    /// Takes another shape's coefficients and keeps this one's state (a cutoff moving without a click).
    pub fn retune(&mut self, other: Biquad) {
        let (z1, z2) = (self.z1, self.z2);
        *self = other;
        self.z1 = z1;
        self.z2 = z2;
    }

    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = ftz(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = ftz(self.b2 * x - self.a2 * y);
        y
    }

    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

/// The band-limited step's correction (PolyBLEP) at phase `t` for a phase increment `dt`.
#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// The oscillator shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Triangle,
    Saw,
    Square,
    /// A narrow pulse (the width is set separately).
    Pulse,
}

/// A band-limited oscillator: phase in turns.
#[derive(Clone, Copy, Debug, Default)]
pub struct Osc {
    pub phase: f32,
    tri: f32,
}

impl Osc {
    pub fn new(phase: f32) -> Osc {
        Osc { phase: phase.fract(), tri: 0.0 }
    }

    /// The next sample of `wave` at `inc` turns per sample (`width` of a pulse, 0..1).
    #[inline]
    pub fn next(&mut self, wave: Wave, inc: f32, width: f32) -> f32 {
        let inc = inc.clamp(0.0, 0.45);
        let t = self.phase;
        let out = match wave {
            Wave::Sine => sin_turns(t),
            Wave::Saw => 2.0 * t - 1.0 - blep(t, inc),
            Wave::Square | Wave::Pulse => {
                let w = if wave == Wave::Square { 0.5 } else { width.clamp(0.05, 0.95) };
                let mut v = if t < w { 1.0 } else { -1.0 };
                v += blep(t, inc);
                let t2 = (t - w + 1.0).fract();
                v -= blep(t2, inc);
                v
            }
            Wave::Triangle => {
                // A leaky integral of the band-limited square.
                let mut v = if t < 0.5 { 1.0 } else { -1.0 };
                v += blep(t, inc);
                v -= blep((t + 0.5).fract(), inc);
                self.tri = ftz(inc * 4.0 * v + (1.0 - inc * 0.05) * self.tri);
                self.tri
            }
        };
        self.phase += inc;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        out
    }
}

/// A decaying sine kept as a turning complex number: one multiplication per sample, exact frequency and decay. Many of
/// these make the bells, bars, piano strings and organ pipes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Partial {
    re: f32,
    im: f32,
    cr: f32,
    ci: f32,
}

impl Partial {
    /// A partial at `hz` starting at amplitude `amp` and phase `phase` (turns), falling 60 dB in `decay` seconds (0:
    /// never falls).
    pub fn new(hz: f32, amp: f32, phase: f32, decay: f32, sr: f32) -> Partial {
        let mut p = Partial { re: amp * (TAU * phase).cos(), im: amp * (TAU * phase).sin(), cr: 0.0, ci: 0.0 };
        p.tune(hz, decay, sr);
        p
    }

    /// Another frequency or decay from now on, from the level it has.
    pub fn tune(&mut self, hz: f32, decay: f32, sr: f32) {
        let r = if decay <= 0.0 { 1.0 } else { t60(decay, sr) };
        let w = TAU * hz.clamp(0.0, sr * 0.49) / sr;
        self.cr = r * w.cos();
        self.ci = r * w.sin();
    }

    /// Falls 60 dB in `decay` seconds from now on, at the same frequency.
    pub fn damp(&mut self, decay: f32, sr: f32) {
        let mag = (self.cr * self.cr + self.ci * self.ci).sqrt().max(1e-9);
        let r = t60(decay, sr);
        self.cr *= r / mag;
        self.ci *= r / mag;
    }

    /// Back to the level `amp` (a held organ pipe drifts a little over many seconds of rounding).
    pub fn renorm(&mut self, amp: f32) {
        let m = (self.re * self.re + self.im * self.im).sqrt();
        if m > 1e-9 {
            self.re *= amp / m;
            self.im *= amp / m;
        }
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        let re = self.re * self.cr - self.im * self.ci;
        let im = self.re * self.ci + self.im * self.cr;
        self.re = ftz(re);
        self.im = ftz(im);
        im
    }

    /// Struck again while it rings: `amp` more (a chain's link, a scraping tool catching).
    pub fn strike(&mut self, amp: f32) {
        self.im += amp;
    }

    /// How loud it is now.
    pub fn level(&self) -> f32 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}

/// A delay line of a power-of-two length, read at fractional delays.
#[derive(Clone, Debug, Default)]
pub struct Delay {
    buf: Vec<f32>,
    mask: usize,
    pos: usize,
}

impl Delay {
    /// A line holding at least `len` samples.
    pub fn new(len: usize) -> Delay {
        let n = len.max(4).next_power_of_two();
        Delay { buf: vec![0.0; n], mask: n - 1, pos: 0 }
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn clear(&mut self) {
        self.buf.iter_mut().for_each(|x| *x = 0.0);
    }

    #[inline]
    pub fn push(&mut self, x: f32) {
        self.pos = (self.pos + 1) & self.mask;
        self.buf[self.pos] = x;
    }

    /// The sample written `d` samples ago (0: the newest), whole samples.
    #[inline]
    pub fn tap(&self, d: usize) -> f32 {
        self.buf[(self.pos.wrapping_sub(d)) & self.mask]
    }

    /// The sample `d` samples ago, between samples by a cubic (Hermite) curve.
    #[inline]
    pub fn read(&self, d: f32) -> f32 {
        let d = d.clamp(1.0, (self.buf.len() - 3) as f32);
        let i = d.floor();
        let f = d - i;
        let i = i as usize;
        let y0 = self.tap(i - 1);
        let y1 = self.tap(i);
        let y2 = self.tap(i + 1);
        let y3 = self.tap(i + 2);
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * f + c2) * f + c1) * f + y1
    }
}

/// A first-order all-pass (a fractional delay inside a string's loop, a phaser's stage).
#[derive(Clone, Copy, Debug, Default)]
pub struct Allpass {
    pub c: f32,
    x1: f32,
    y1: f32,
}

impl Allpass {
    /// The coefficient giving a delay of `d` samples (0.1..1.5) at low frequencies.
    pub fn for_delay(d: f32) -> f32 {
        let d = d.clamp(0.1, 1.5);
        (1.0 - d) / (1.0 + d)
    }

    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.c * (x - self.y1) + self.x1;
        self.x1 = x;
        self.y1 = ftz(y);
        y
    }

    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
}

/// A slow sine for vibrato, tremolo and the effects' sweeps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lfo {
    pub phase: f32,
}

impl Lfo {
    #[inline]
    pub fn next(&mut self, hz: f32, sr: f32) -> f32 {
        let v = sin_turns(self.phase);
        self.phase += hz / sr;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        v
    }
}

/// A value gliding toward a target (a knob turned while sounding), one step a sample.
#[derive(Clone, Copy, Debug, Default)]
pub struct Smooth {
    pub value: f32,
    pub target: f32,
    pub k: f32,
}

impl Smooth {
    pub fn new(v: f32, ms: f32, sr: f32) -> Smooth {
        Smooth { value: v, target: v, k: pole(1000.0 / (TAU * ms.max(0.1)), sr) }
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        self.value += (self.target - self.value) * self.k;
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_sine_is_close() {
        for i in 0..1000 {
            let p = i as f32 / 997.0 - 0.3;
            assert!((sin_turns(p) - (TAU * p).sin()).abs() < 0.002, "at {p}");
        }
    }

    #[test]
    fn envelope_runs_its_stages() {
        let sr = 1000.0;
        let mut e = Env::default();
        e.start(&Adsr::new(0.01, 0.1, 0.5, 0.1), sr);
        for _ in 0..10 {
            e.next();
        }
        assert!((e.level() - 1.0).abs() < 1e-6);
        for _ in 0..300 {
            e.next();
        }
        assert!((e.level() - 0.5).abs() < 0.01);
        e.release();
        for _ in 0..200 {
            e.next();
        }
        assert!(e.done());
    }

    #[test]
    fn partial_decays_60_db() {
        let sr = 1000.0;
        let mut p = Partial::new(10.0, 1.0, 0.25, 1.0, sr);
        for _ in 0..1000 {
            p.next();
        }
        assert!((p.level() - 0.001).abs() < 0.00005, "{}", p.level());
    }

    #[test]
    fn delay_reads_between_samples() {
        let mut d = Delay::new(16);
        for i in 0..16 {
            d.push(i as f32);
        }
        assert_eq!(d.tap(0), 15.0);
        assert!((d.read(2.5) - 12.5).abs() < 1e-4);
    }

    #[test]
    fn saw_stays_in_range() {
        let mut o = Osc::new(0.0);
        for _ in 0..10_000 {
            let v = o.next(Wave::Saw, 0.013, 0.5);
            assert!(v.abs() <= 1.2);
        }
    }
}
