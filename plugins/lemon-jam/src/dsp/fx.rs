// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The effects after the voices, in the order a guitarist's pedalboard would have them: an amp and its speaker, an
//! equalizer, the moving effects (phaser, flanger, chorus, tremolo, auto-pan, a spinning organ speaker), a worn-tape
//! look, an echo in time with the song and Lemon Reverb's plate. Each effect costs nothing while it is off, and none
//! of them allocates once made.

use std::f32::consts::PI;

use os_engine::effects::reverb::{self, Reverb};

use super::core::{db, ftz, sin_turns, soft, Allpass, Biquad, Delay, OnePole, Rng};

/// How an amp is driven.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Drive {
    #[default]
    Off,
    /// A little tube warmth.
    Warm,
    /// Tape: soft and round.
    Tape,
    /// An amp just breaking up (blues, classic rock).
    Crunch,
    /// A singing lead tone.
    Lead,
    /// Tight, scooped high gain.
    Metal,
    /// A fuzz box: thick and woolly.
    Fuzz,
}

/// Everything the effects do. Amounts run 0..1 unless said otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxSettings {
    pub drive: Drive,
    pub gain: f32,
    /// A guitar speaker cabinet after the amp.
    pub cab: bool,
    /// The equalizer in dB: a low shelf at 120 Hz, a bell at `mid_hz`, a high shelf at 5 kHz.
    pub low: f32,
    pub mid: f32,
    pub mid_hz: f32,
    pub high: f32,
    pub chorus: f32,
    pub flanger: f32,
    pub phaser: f32,
    /// The phaser's, flanger's and chorus's sweep in Hz.
    pub mod_rate: f32,
    pub tremolo: f32,
    pub autopan: f32,
    /// The tremolo's and auto-pan's rate in Hz.
    pub trem_rate: f32,
    /// A spinning speaker (an organ's), and whether it spins fast.
    pub rotary: f32,
    pub fast: bool,
    /// A worn tape or a dusty record: wobble, hiss, crackle and fewer bits.
    pub lofi: f32,
    /// The echo's level, its time in beats and how much of it comes back.
    pub delay: f32,
    pub beats: f32,
    pub feedback: f32,
    /// The echoes bounce between left and right.
    pub ping_pong: bool,
    /// The reverb's level and size.
    pub reverb: f32,
    pub size: f32,
    /// Stereo width: 0 mono, 1 as it is, 2 wider.
    pub width: f32,
}

/// No effects at all.
pub const FX: FxSettings = FxSettings::new();

impl FxSettings {
    pub const fn new() -> FxSettings {
        FxSettings {
            drive: Drive::Off,
            gain: 0.0,
            cab: false,
            low: 0.0,
            mid: 0.0,
            mid_hz: 800.0,
            high: 0.0,
            chorus: 0.0,
            flanger: 0.0,
            phaser: 0.0,
            mod_rate: 0.5,
            tremolo: 0.0,
            autopan: 0.0,
            trem_rate: 5.0,
            rotary: 0.0,
            fast: false,
            lofi: 0.0,
            delay: 0.0,
            beats: 0.5,
            feedback: 0.3,
            ping_pong: false,
            reverb: 0.0,
            size: 0.5,
            width: 1.0,
        }
    }

    pub const fn verb(self, mix: f32, size: f32) -> FxSettings {
        FxSettings { reverb: mix, size, ..self }
    }

    pub const fn echo(self, mix: f32, beats: f32, feedback: f32) -> FxSettings {
        FxSettings { delay: mix, beats, feedback, ..self }
    }

    pub const fn ping(self) -> FxSettings {
        FxSettings { ping_pong: true, ..self }
    }

    pub const fn amp(self, drive: Drive, gain: f32, cab: bool) -> FxSettings {
        FxSettings { drive, gain, cab, ..self }
    }

    pub const fn eq(self, low: f32, mid: f32, mid_hz: f32, high: f32) -> FxSettings {
        FxSettings { low, mid, mid_hz, high, ..self }
    }

    pub const fn chorus(self, mix: f32, rate: f32) -> FxSettings {
        FxSettings { chorus: mix, mod_rate: rate, ..self }
    }

    pub const fn flanger(self, mix: f32, rate: f32) -> FxSettings {
        FxSettings { flanger: mix, mod_rate: rate, ..self }
    }

    pub const fn phaser(self, mix: f32, rate: f32) -> FxSettings {
        FxSettings { phaser: mix, mod_rate: rate, ..self }
    }

    pub const fn tremolo(self, depth: f32, rate: f32) -> FxSettings {
        FxSettings { tremolo: depth, trem_rate: rate, ..self }
    }

    pub const fn autopan(self, depth: f32, rate: f32) -> FxSettings {
        FxSettings { autopan: depth, trem_rate: rate, ..self }
    }

    pub const fn rotary(self, amount: f32, fast: bool) -> FxSettings {
        FxSettings { rotary: amount, fast, ..self }
    }

    pub const fn lofi(self, amount: f32) -> FxSettings {
        FxSettings { lofi: amount, ..self }
    }

    pub const fn width(self, width: f32) -> FxSettings {
        FxSettings { width, ..self }
    }
}

impl Default for FxSettings {
    fn default() -> Self {
        FxSettings::new()
    }
}

/// The longest echo and the modulated lines' length, in seconds.
const ECHO_MAX: f32 = 2.5;
const MOD_MAX: f32 = 0.05;
/// Below this an amount counts as off.
const OFF: f32 = 0.001;

fn pair(secs: f32, sr: f32) -> [Delay; 2] {
    let n = (secs * sr) as usize + 8;
    [Delay::new(n), Delay::new(n)]
}

#[inline]
fn wrap(p: &mut f32, inc: f32) {
    *p += inc;
    if *p >= 1.0 {
        *p -= 1.0;
    }
}

/// The amp: a filter into the clipper, the clipper, a tone filter, then the speaker cabinet.
#[derive(Clone, Copy, Debug, Default)]
struct Amp {
    on: bool,
    kind: Drive,
    pre: f32,
    post: f32,
    hp: [Biquad; 2],
    hump: [Biquad; 2],
    tone: [Biquad; 2],
    dc: [Biquad; 2],
    cab_on: bool,
    cab: [[Biquad; 4]; 2],
}

impl Amp {
    fn set(&mut self, s: &FxSettings, sr: f32) {
        self.on = s.drive != Drive::Off || s.cab;
        self.kind = s.drive;
        self.cab_on = s.cab;
        // Gain into the clipper (dB, at no and full gain), the high-pass before it, the mid hump it is pushed with
        // and the tone filter after it.
        let (lo, hi, hp, hump_hz, hump_db, tone) = match s.drive {
            Drive::Off => (0.0, 0.0, 20.0, 800.0, 0.0, 16_000.0),
            Drive::Warm => (0.0, 12.0, 25.0, 800.0, 0.0, 12_000.0),
            Drive::Tape => (2.0, 16.0, 30.0, 800.0, 0.0, 9_000.0),
            Drive::Crunch => (8.0, 30.0, 80.0, 900.0, 3.0, 6_500.0),
            Drive::Lead => (18.0, 40.0, 100.0, 750.0, 5.0, 5_500.0),
            Drive::Metal => (24.0, 48.0, 160.0, 900.0, 6.0, 6_500.0),
            Drive::Fuzz => (20.0, 44.0, 60.0, 600.0, 2.0, 3_800.0),
        };
        let g = s.gain.clamp(0.0, 1.0);
        self.pre = db(lo + (hi - lo) * g);
        // A driven amp is louder however hard it is pushed: bring it back to about the clean level.
        self.post = self.pre.powf(-0.38);
        for c in 0..2 {
            self.hp[c].retune(Biquad::highpass(hp, 0.7, sr));
            self.hump[c].retune(Biquad::peak(hump_hz, 0.8, hump_db, sr));
            self.tone[c].retune(Biquad::lowpass(tone, 0.6, sr));
            self.dc[c].retune(Biquad::highpass(20.0, 0.7, sr));
            self.cab[c][0].retune(Biquad::highpass(75.0, 0.8, sr));
            self.cab[c][1].retune(Biquad::peak(110.0, 1.2, 3.0, sr));
            self.cab[c][2].retune(Biquad::peak(2600.0, 1.0, 2.5, sr));
            self.cab[c][3].retune(Biquad::lowpass(4800.0, 0.9, sr));
        }
    }

    #[inline]
    fn clip(&self, x: f32) -> f32 {
        match self.kind {
            Drive::Off => x,
            Drive::Warm => soft(x),
            // Tape and the crunchy amp clip one side earlier than the other: the even harmonics of tubes and tape.
            Drive::Tape => soft(x + 0.12 * x * x),
            Drive::Crunch => {
                if x > 0.0 {
                    soft(x)
                } else {
                    soft(x * 0.8) * 1.1
                }
            }
            Drive::Lead => soft(soft(x) * 2.0),
            Drive::Metal => soft(soft(x) * 3.0),
            Drive::Fuzz => {
                let y = soft(x * 2.0);
                0.8 * y + 0.35 * y.abs() - 0.2
            }
        }
    }

    #[inline]
    fn run(&mut self, c: usize, x: f32) -> f32 {
        let mut y = x;
        if self.kind != Drive::Off {
            let x = self.hump[c].run(self.hp[c].run(x)) * self.pre;
            y = self.dc[c].run(self.clip(x));
            y = self.tone[c].run(y) * self.post;
        }
        if self.cab_on {
            for b in self.cab[c].iter_mut() {
                y = b.run(y);
            }
        }
        y
    }
}

/// A three-band equalizer.
#[derive(Clone, Copy, Debug, Default)]
struct Eq {
    on: bool,
    b: [[Biquad; 3]; 2],
}

impl Eq {
    fn set(&mut self, s: &FxSettings, sr: f32) {
        self.on = s.low.abs() > 0.05 || s.mid.abs() > 0.05 || s.high.abs() > 0.05;
        for c in 0..2 {
            self.b[c][0].retune(Biquad::low_shelf(120.0, s.low, sr));
            self.b[c][1].retune(Biquad::peak(s.mid_hz.clamp(80.0, 8000.0), 0.9, s.mid, sr));
            self.b[c][2].retune(Biquad::high_shelf(5000.0, s.high, sr));
        }
    }

    #[inline]
    fn run(&mut self, c: usize, x: f32) -> f32 {
        let [a, b, d] = &mut self.b[c];
        d.run(b.run(a.run(x)))
    }
}

/// A chorus: two copies a side, each a few milliseconds late by a slowly moving amount.
#[derive(Clone, Debug)]
struct Chorus {
    line: [Delay; 2],
    phase: f32,
}

impl Chorus {
    #[inline]
    fn run(&mut self, l: f32, r: f32, mix: f32, rate: f32, sr: f32) -> (f32, f32) {
        self.line[0].push(l);
        self.line[1].push(r);
        wrap(&mut self.phase, rate / sr);
        let ms = sr * 0.001;
        let p = self.phase;
        let tap = |line: &Delay, ph: f32, base: f32| line.read(ms * (base + 3.5 * sin_turns(ph)));
        let wl = 0.5 * (tap(&self.line[0], p, 11.0) + tap(&self.line[0], p + 0.5, 16.0));
        let wr = 0.5 * (tap(&self.line[1], p + 0.25, 12.0) + tap(&self.line[1], p + 0.75, 17.0));
        let dry = 1.0 - 0.35 * mix;
        (l * dry + wl * mix * 0.9, r * dry + wr * mix * 0.9)
    }
}

/// A flanger: a very short, sweeping delay fed back on itself.
#[derive(Clone, Debug)]
struct Flanger {
    line: [Delay; 2],
    phase: f32,
}

impl Flanger {
    #[inline]
    fn run(&mut self, l: f32, r: f32, mix: f32, rate: f32, sr: f32) -> (f32, f32) {
        wrap(&mut self.phase, rate * 0.4 / sr);
        let ms = sr * 0.001;
        let wl = self.line[0].read(ms * (2.6 + 2.2 * sin_turns(self.phase)));
        let wr = self.line[1].read(ms * (2.6 + 2.2 * sin_turns(self.phase + 0.25)));
        self.line[0].push(ftz(l + 0.6 * wl));
        self.line[1].push(ftz(r + 0.6 * wr));
        let k = 1.0 / (1.0 + 0.6 * mix);
        ((l + mix * wl) * k, (r + mix * wr) * k)
    }
}

/// A phaser: six all-pass stages sweeping up and down, fed back a little.
#[derive(Clone, Copy, Debug, Default)]
struct Phaser {
    ap: [[Allpass; 6]; 2],
    fb: [f32; 2],
    phase: f32,
    count: u32,
}

impl Phaser {
    #[inline]
    fn run(&mut self, l: f32, r: f32, mix: f32, rate: f32, sr: f32) -> (f32, f32) {
        if self.count % 16 == 0 {
            for c in 0..2 {
                let s = 0.5 + 0.5 * sin_turns(self.phase + 0.25 * c as f32);
                let hz = 250.0 * (2400.0f32 / 250.0).powf(s);
                let t = (PI * hz / sr).tan();
                let k = (t - 1.0) / (t + 1.0);
                for a in self.ap[c].iter_mut() {
                    a.c = k;
                }
            }
        }
        self.count = self.count.wrapping_add(1);
        wrap(&mut self.phase, rate * 0.5 / sr);
        let mut out = [l, r];
        for (c, o) in out.iter_mut().enumerate() {
            let x = *o;
            let mut y = x + 0.45 * self.fb[c];
            for a in self.ap[c].iter_mut() {
                y = a.run(y);
            }
            self.fb[c] = ftz(y);
            *o = x * (1.0 - 0.5 * mix) + y * 0.5 * mix;
        }
        (out[0], out[1])
    }
}

/// Tremolo and auto-pan on one slow wave.
#[derive(Clone, Copy, Debug, Default)]
struct Trem {
    phase: f32,
}

impl Trem {
    #[inline]
    fn run(&mut self, l: f32, r: f32, depth: f32, pan: f32, rate: f32, sr: f32) -> (f32, f32) {
        wrap(&mut self.phase, rate / sr);
        let s = sin_turns(self.phase);
        let g = 1.0 - depth * (0.5 + 0.5 * s);
        (l * g * (1.0 - pan * (0.5 + 0.5 * s)), r * g * (1.0 - pan * (0.5 - 0.5 * s)))
    }
}

/// A spinning speaker: a treble horn whirling past the listener (louder, then softer, and a little sharp, then flat)
/// over a slower bass drum. Switched between speeds, the horn takes about a second to get there, the heavy drum longer.
#[derive(Clone, Debug)]
struct Rotary {
    line: Delay,
    cross: Biquad,
    horn: f32,
    drum: f32,
    horn_hz: f32,
    drum_hz: f32,
}

impl Rotary {
    #[inline]
    fn run(&mut self, l: f32, r: f32, amount: f32, fast: bool, sr: f32) -> (f32, f32) {
        let (ht, dt) = if fast { (6.8, 5.9) } else { (0.8, 0.7) };
        self.horn_hz += (ht - self.horn_hz) * 1.6 / sr;
        self.drum_hz += (dt - self.drum_hz) * 0.5 / sr;
        wrap(&mut self.horn, self.horn_hz / sr);
        wrap(&mut self.drum, self.drum_hz / sr);
        let m = 0.5 * (l + r);
        let low = self.cross.run(m);
        self.line.push(m - low);
        let ms = sr * 0.001;
        let (hs, hc) = (sin_turns(self.horn), sin_turns(self.horn + 0.25));
        let hl = self.line.read(ms * (1.2 + 0.6 * hs)) * (1.0 - 0.35 * (0.5 + 0.5 * hc));
        let hr = self.line.read(ms * (1.2 - 0.6 * hs)) * (1.0 - 0.35 * (0.5 - 0.5 * hc));
        let ds = sin_turns(self.drum);
        let wl = hl + low * (1.0 - 0.2 * (0.5 + 0.5 * ds));
        let wr = hr + low * (1.0 - 0.2 * (0.5 - 0.5 * ds));
        (l + (wl - l) * amount, r + (wr - r) * amount)
    }
}

/// A worn tape or a dusty record: the pitch wobbles, the highs and lows go, fewer bits, a lower rate, hiss and the
/// odd crackle.
#[derive(Clone, Debug)]
struct Lofi {
    line: [Delay; 2],
    wow: f32,
    flutter: f32,
    hold: [f32; 2],
    hold_t: f32,
    q: f32,
    lp: [Biquad; 2],
    hp: [Biquad; 2],
    rng: Rng,
    crackle: f32,
}

impl Lofi {
    fn set(&mut self, amount: f32, sr: f32) {
        let a = amount.clamp(0.0, 1.0);
        self.q = (15.0 - 6.0 * a).exp2();
        for c in 0..2 {
            self.lp[c].retune(Biquad::lowpass(16_000.0 * (4_500.0f32 / 16_000.0).powf(a), 0.7, sr));
            self.hp[c].retune(Biquad::highpass(30.0 * 5.0f32.powf(a), 0.7, sr));
        }
    }

    #[inline]
    fn run(&mut self, l: f32, r: f32, amount: f32, sr: f32) -> (f32, f32) {
        wrap(&mut self.wow, 0.55 / sr);
        wrap(&mut self.flutter, 6.3 / sr);
        let ms = sr * 0.001;
        let d = ms * (6.0 + amount * (1.8 * sin_turns(self.wow) + 0.12 * sin_turns(self.flutter)));
        self.line[0].push(l);
        self.line[1].push(r);
        let x = [self.line[0].read(d), self.line[1].read(d)];
        let step = 1.0 + 2.0 * amount;
        self.hold_t += 1.0;
        if self.hold_t >= step {
            self.hold_t -= step;
            self.hold = x;
        }
        let hiss = self.rng.noise() * 0.003 * amount;
        if self.rng.unit() < amount * 4.0 / sr {
            let sign = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
            self.crackle = (0.02 + 0.08 * self.rng.unit()) * sign;
        }
        let crack = self.crackle;
        self.crackle *= 0.6;
        let mut out = [0.0; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let y = (self.hold[c] * self.q).round() / self.q;
            let y = soft(y * 1.1) / 1.1;
            *o = self.lp[c].run(self.hp[c].run(y)) + hiss + crack;
        }
        (out[0], out[1])
    }
}

/// An echo in time with the song, darker and thinner each time it comes back.
#[derive(Clone, Debug)]
struct Echo {
    line: [Delay; 2],
    lp: [OnePole; 2],
    hp: [OnePole; 2],
    len: f32,
    target: f32,
}

impl Echo {
    fn set(&mut self, s: &FxSettings, tempo: f32, sr: f32) {
        let secs = (s.beats * 60.0 / tempo.max(20.0)).clamp(0.02, ECHO_MAX - 0.05);
        self.target = secs * sr;
        if self.len <= 0.0 {
            self.len = self.target;
        }
        for c in 0..2 {
            self.lp[c].set(4500.0, sr);
            self.hp[c].set(150.0, sr);
        }
    }

    #[inline]
    fn run(&mut self, l: f32, r: f32, s: &FxSettings) -> (f32, f32) {
        // A new tempo glides the time rather than jumping (no click).
        self.len += (self.target - self.len) * 0.0005;
        let dl = self.line[0].read(self.len);
        let dr = self.line[1].read(self.len);
        let fb = s.feedback.clamp(0.0, 0.92);
        let fl = self.hp[0].hp(self.lp[0].lp(dl)) * fb;
        let fr = self.hp[1].hp(self.lp[1].lp(dr)) * fb;
        if s.ping_pong {
            self.line[0].push(ftz(0.5 * (l + r) + fr));
            self.line[1].push(ftz(fl));
        } else {
            self.line[0].push(ftz(l + fl));
            self.line[1].push(ftz(r + fr));
        }
        (l + s.delay * dl, r + s.delay * dr)
    }
}

/// Lemon Reverb's plate for a size of 0..1. The room stays the same (a new room would empty its lines and allocate):
/// the size is in the decay and the wait before the plate starts.
fn plate(size: f32) -> reverb::Settings {
    let s = size.clamp(0.0, 1.0);
    let mut k = reverb::DEFAULTS;
    k[reverb::LOW_CUT] = 200;
    k[reverb::HIGH_CUT] = 90;
    k[reverb::PREDELAY] = (2.0 + 15.0 * s).round() as i32;
    k[reverb::ROOM] = 60;
    k[reverb::DECAY] = (3.0 * (60.0f32 / 3.0).powf(s)).round() as i32;
    k[reverb::DAMPING] = 70;
    k[reverb::BASS] = 60;
    k[reverb::CROSSOVER] = 400;
    k[reverb::DRY] = 0;
    k[reverb::EARLY] = 64;
    k[reverb::WET] = 128;
    k[reverb::MOD_DEPTH] = 300;
    reverb::Settings { knobs: k, tempo_sync: false, mid_side: false }
}

/// The effects of one sound.
pub struct Fx {
    s: FxSettings,
    sr: f32,
    tempo: f32,
    amp: Amp,
    eq: Eq,
    chorus: Chorus,
    flanger: Flanger,
    phaser: Phaser,
    trem: Trem,
    rotary: Rotary,
    lofi: Lofi,
    echo: Echo,
    verb: Reverb,
    verb_size: f32,
    /// The reverb has had sound since it was last emptied.
    verb_used: bool,
}

impl Fx {
    /// Makes the effects (allocates their lines: call it off the audio thread).
    pub fn new(s: &FxSettings, sr: f32, tempo: f32) -> Fx {
        let mut fx = Fx {
            s: *s,
            sr,
            tempo,
            amp: Amp::default(),
            eq: Eq::default(),
            chorus: Chorus { line: pair(MOD_MAX, sr), phase: 0.0 },
            flanger: Flanger { line: pair(MOD_MAX, sr), phase: 0.0 },
            phaser: Phaser::default(),
            trem: Trem::default(),
            rotary: Rotary {
                line: Delay::new((MOD_MAX * sr) as usize),
                cross: Biquad::lowpass(800.0, 0.7, sr),
                horn: 0.0,
                drum: 0.3,
                horn_hz: 0.8,
                drum_hz: 0.7,
            },
            lofi: Lofi {
                line: pair(MOD_MAX, sr),
                wow: 0.0,
                flutter: 0.0,
                hold: [0.0; 2],
                hold_t: 0.0,
                q: 32768.0,
                lp: [Biquad::default(); 2],
                hp: [Biquad::default(); 2],
                rng: Rng::new(0x51DE),
                crackle: 0.0,
            },
            echo: Echo { line: pair(ECHO_MAX, sr), lp: [OnePole::default(); 2], hp: [OnePole::default(); 2], len: 0.0, target: 0.0 },
            // Made at the largest size, so a later size never needs a longer pre-delay line.
            verb: Reverb::new(sr.max(1.0) as u32, plate(1.0), f64::from(tempo)),
            verb_size: 1.0,
            verb_used: false,
        };
        fx.set(s, tempo);
        fx
    }

    pub fn settings(&self) -> &FxSettings {
        &self.s
    }

    /// New settings (no allocation).
    pub fn set(&mut self, s: &FxSettings, tempo: f32) {
        let sr = self.sr;
        self.s = *s;
        self.tempo = tempo;
        self.amp.set(s, sr);
        self.eq.set(s, sr);
        self.lofi.set(s.lofi, sr);
        self.echo.set(s, tempo, sr);
        if (s.size - self.verb_size).abs() > 0.005 {
            self.verb_size = s.size;
            self.verb.set(plate(s.size));
        }
    }

    pub fn set_tempo(&mut self, tempo: f32) {
        if (tempo - self.tempo).abs() > 0.001 {
            self.tempo = tempo;
            self.echo.set(&self.s, tempo, self.sr);
        }
    }

    /// Empties every line (the tails stop at once).
    pub fn clear(&mut self) {
        for line in self.chorus.line.iter_mut().chain(self.flanger.line.iter_mut()).chain(self.lofi.line.iter_mut()) {
            line.clear();
        }
        for line in self.echo.line.iter_mut() {
            line.clear();
        }
        self.rotary.line.clear();
        self.phaser = Phaser::default();
        if self.verb_used {
            self.verb.clear();
            self.verb_used = false;
        }
    }

    /// Runs a stereo block through the effects, in place.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let s = self.s;
        let sr = self.sr;
        let reverb = s.reverb > OFF;
        if reverb {
            self.verb_used = true;
        }
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let (mut x, mut y) = (*a, *b);
            if self.amp.on {
                x = self.amp.run(0, x);
                y = self.amp.run(1, y);
            }
            if self.eq.on {
                x = self.eq.run(0, x);
                y = self.eq.run(1, y);
            }
            if s.phaser > OFF {
                (x, y) = self.phaser.run(x, y, s.phaser, s.mod_rate, sr);
            }
            if s.flanger > OFF {
                (x, y) = self.flanger.run(x, y, s.flanger, s.mod_rate, sr);
            }
            if s.chorus > OFF {
                (x, y) = self.chorus.run(x, y, s.chorus, s.mod_rate, sr);
            }
            if s.tremolo > OFF || s.autopan > OFF {
                (x, y) = self.trem.run(x, y, s.tremolo, s.autopan, s.trem_rate, sr);
            }
            if s.rotary > OFF {
                (x, y) = self.rotary.run(x, y, s.rotary, s.fast, sr);
            }
            if s.lofi > OFF {
                (x, y) = self.lofi.run(x, y, s.lofi, sr);
            }
            if s.delay > OFF {
                (x, y) = self.echo.run(x, y, &s);
            }
            if reverb {
                let (wl, wr) = self.verb.frame(x, y);
                let dry = 1.0 - 0.3 * s.reverb;
                x = x * dry + wl * s.reverb;
                y = y * dry + wr * s.reverb;
            }
            if (s.width - 1.0).abs() > 0.01 {
                let m = 0.5 * (x + y);
                let d = 0.5 * (x - y) * s.width;
                x = m + d;
                y = m - d;
            }
            *a = x;
            *b = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &FxSettings, input: impl Fn(usize) -> f32, n: usize) -> (Vec<f32>, Vec<f32>) {
        let mut fx = Fx::new(s, 48_000.0, 120.0);
        let mut l: Vec<f32> = (0..n).map(&input).collect();
        let mut r = l.clone();
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            fx.process(a, b);
        }
        (l, r)
    }

    #[test]
    fn everything_on_stays_finite_and_bounded() {
        let s = FX
            .amp(Drive::Metal, 1.0, true)
            .eq(4.0, -3.0, 700.0, 3.0)
            .chorus(0.6, 0.8)
            .tremolo(0.5, 6.0)
            .rotary(1.0, true)
            .lofi(1.0)
            .echo(0.5, 0.75, 0.9)
            .ping()
            .verb(0.6, 1.0)
            .width(1.5);
        let s = FxSettings { phaser: 0.7, flanger: 0.5, ..s };
        let (l, r) = run(&s, |i| if i < 4800 { ((i as f32) * 0.05).sin() * 0.8 } else { 0.0 }, 96_000);
        for v in l.iter().chain(r.iter()) {
            assert!(v.is_finite() && v.abs() < 8.0, "{v}");
        }
    }

    #[test]
    fn echo_comes_back_on_the_beat() {
        // 120 BPM, a half-beat echo: 0.25 s later.
        let s = FX.echo(1.0, 0.5, 0.0);
        let (l, _) = run(&s, |i| if i == 0 { 1.0 } else { 0.0 }, 24_000);
        let at = l.iter().enumerate().skip(10).max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap().0;
        assert!((at as i32 - 12_000).abs() < 4, "{at}");
    }

    #[test]
    fn off_is_untouched() {
        let (l, _) = run(&FX, |i| (i as f32 * 0.01).sin(), 1000);
        for (i, v) in l.iter().enumerate() {
            assert!((v - (i as f32 * 0.01).sin()).abs() < 1e-6);
        }
    }
}
