// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The sound of Lemon Jam: a player for recorded instruments (notes and hits from free sample libraries), a handful of
//! synthesis engines (plucked strings, a piano, struck bars and bells, analog and
//! FM synths, an organ, a source-and-resonance engine for winds, brass, bowed strings and voices, and drum kits), a
//! `Sound` that says which engine and how it is set, and a `Synth` that plays a sound: it gives notes voices, glides
//! and bends them, adds vibrato and the small drift of a human player, and runs the effects.
//!
//! Nothing here allocates once a `Synth` is made, so it can run on an audio thread.

pub mod analog;
pub mod core;
pub mod drums;
pub mod fm;
pub mod formant;
pub mod fx;
pub mod modal;
pub mod organ;
pub mod piano;
pub mod pluck;
pub mod recs;
pub mod sampler;

use self::analog::{Analog, AnalogVoice};
use self::core::{db, key_hz, sin_turns, t60, Adsr, Delay, Rng, Svf};
use self::drums::{DrumVoice, Kit};
use self::fm::{Fm, FmVoice};
use self::formant::{Formant, FormantVoice};
use self::fx::{Drive, Fx, FxSettings};
use self::modal::{Modal, ModalVoice};
use self::organ::{Organ, OrganVoice};
use self::piano::{Piano, PianoVoice};
use self::pluck::{Pluck, PluckVoice};
use self::sampler::{Sampled, SampledVoice};

/// The key that asks a wind instrument for a breath in (the lowest key, below anything that sounds).
pub const BREATH_KEY: u8 = 0;

/// What an engine needs to know about a note as it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteInfo {
    /// The key (69 = A 440 Hz) and the velocity, 0..1.
    pub key: u8,
    pub vel: f32,
    /// The pitch it starts at (the key's, moved by a bend or a human touch).
    pub hz: f32,
    /// The level the velocity gives.
    pub level: f32,
    /// The Tone control, -1 (darker) .. 1 (brighter).
    pub tone: f32,
    /// How hard a wind player blows, 0..2 (1 as played).
    pub breath: f32,
    /// Makes each note's noise its own.
    pub seed: u32,
}

/// The engine of a sound, with its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Engine {
    Pluck(Pluck),
    Piano(Piano),
    Modal(Modal),
    Analog(Analog),
    Fm(Fm),
    Organ(Organ),
    Formant(Formant),
    /// A drum kit: its index in `drums::KITS`.
    Drums(u8),
    /// A recorded instrument.
    Sampled(Sampled),
}

/// A vibrato: rate in Hz, depth in cents, and how long a note is held before it starts (seconds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vibrato {
    pub rate: f32,
    pub depth: f32,
    pub delay: f32,
}

impl Vibrato {
    pub const NONE: Vibrato = Vibrato { rate: 5.0, depth: 0.0, delay: 0.0 };
}

/// A playable sound: an engine and how it is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub engine: Engine,
    /// The amplitude envelope of the engines that have one (analog, organ, winds and voices).
    pub amp: Adsr,
    /// Notes at once (1: one at a time, like a flute or a bass synth).
    pub poly: u8,
    /// With one note at a time: a new key slides from the last one instead of starting again.
    pub legato: bool,
    /// Seconds a slide takes.
    pub glide: f32,
    pub vibrato: Vibrato,
    /// How far a human player's pitch wanders, in cents (voices, winds, bowed strings).
    pub drift: f32,
    /// Low keys to the left, high keys to the right, 0..1 (a piano's width).
    pub spread: f32,
    /// How much velocity changes the level, 0..1.
    pub vel: f32,
    /// Semitones the keys are moved by (a bass plays an octave down).
    pub transpose: i8,
    /// A wind instrument, brass or a voice: it breathes.
    pub breath: bool,
    pub fx: FxSettings,
    /// Level in dB.
    pub gain: f32,
}

impl Sound {
    pub const fn new(engine: Engine) -> Sound {
        Sound {
            engine,
            amp: Adsr::new(0.005, 1.0, 1.0, 0.3),
            poly: 16,
            legato: false,
            glide: 0.0,
            vibrato: Vibrato::NONE,
            drift: 0.0,
            spread: 0.3,
            vel: 0.8,
            transpose: 0,
            breath: false,
            fx: FxSettings::new(),
            gain: 0.0,
        }
    }

    pub const fn amp(self, a: f32, d: f32, s: f32, r: f32) -> Sound {
        Sound { amp: Adsr::new(a, d, s, r), ..self }
    }

    pub const fn mono(self, legato: bool, glide: f32) -> Sound {
        Sound { poly: 1, legato, glide, ..self }
    }

    pub const fn poly(self, n: u8) -> Sound {
        Sound { poly: n, ..self }
    }

    pub const fn vibrato(self, rate: f32, depth: f32, delay: f32) -> Sound {
        Sound { vibrato: Vibrato { rate, depth, delay }, ..self }
    }

    pub const fn drift(self, cents: f32) -> Sound {
        Sound { drift: cents, ..self }
    }

    pub const fn spread(self, spread: f32) -> Sound {
        Sound { spread, ..self }
    }

    pub const fn vel(self, vel: f32) -> Sound {
        Sound { vel, ..self }
    }

    pub const fn transpose(self, semis: i8) -> Sound {
        Sound { transpose: semis, ..self }
    }

    pub const fn breathy(self) -> Sound {
        Sound { breath: true, ..self }
    }

    pub const fn fx(self, fx: FxSettings) -> Sound {
        Sound { fx, ..self }
    }

    pub const fn gain(self, db: f32) -> Sound {
        Sound { gain: db, ..self }
    }

    pub fn is_drums(&self) -> bool {
        matches!(self.engine, Engine::Drums(_))
    }

    /// The drum kit, for a drum sound.
    pub fn kit(&self) -> Option<&'static Kit> {
        match self.engine {
            Engine::Drums(k) => Some(drums::kit(usize::from(k))),
            _ => None,
        }
    }

    /// It plays recordings (a recorded instrument, or a kit with recorded pieces).
    pub fn is_recorded(&self) -> bool {
        match self.engine {
            Engine::Sampled(_) => true,
            Engine::Drums(k) => drums::kit(usize::from(k)).pieces.iter().any(|p| p.hits.is_some()),
            _ => false,
        }
    }
}

/// Decodes the recordings a sound plays, if it plays any. The first time blocks while they decode, so call it off the
/// audio thread (`Synth::new` does).
pub fn prepare(sound: &Sound) {
    match sound.engine {
        Engine::Sampled(p) => sampler::load_inst(p.inst),
        Engine::Drums(k) => {
            for piece in drums::kit(usize::from(k)).pieces {
                if piece.hits.is_some() {
                    sampler::load_hits(&piece.hits);
                }
            }
        }
        _ => {}
    }
}

/// The controls every sound has, each 0..1 with 0.5 meaning "as the preset is".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Macros {
    /// Darker .. brighter.
    pub tone: f32,
    /// The reverb: none .. a lot.
    pub space: f32,
    /// The echo: none .. a lot.
    pub echo: f32,
    /// The amp: clean .. driven hard.
    pub drive: f32,
    /// A wind player's breath: none .. a lot.
    pub breath: f32,
    /// A human player's drift in pitch: none .. a lot.
    pub human: f32,
}

impl Macros {
    pub const NEUTRAL: Macros = Macros { tone: 0.5, space: 0.5, echo: 0.5, drive: 0.5, breath: 0.5, human: 0.5 };
}

impl Default for Macros {
    fn default() -> Self {
        Macros::NEUTRAL
    }
}

/// `preset` moved by a control `m` (0..1): none at 0, the preset at 0.5, `top` (or the preset if higher) at 1.
fn around(preset: f32, m: f32, top: f32) -> f32 {
    let m = m.clamp(0.0, 1.0);
    if m <= 0.5 {
        preset * m * 2.0
    } else {
        preset + (top.max(preset) - preset) * (m - 0.5) * 2.0
    }
}

/// The effects a sound's preset asks for, moved by the controls.
pub fn fx_with(fx: &FxSettings, m: &Macros) -> FxSettings {
    let mut f = *fx;
    f.high += (m.tone - 0.5) * 12.0;
    f.reverb = around(fx.reverb, m.space, 0.7);
    f.delay = around(fx.delay, m.echo, 0.5);
    if fx.delay <= 0.001 && m.echo > 0.5 {
        // An echo where the preset had none: a dotted eighth, the kindest to most playing.
        f.beats = 0.75;
        f.feedback = 0.35;
    }
    if fx.drive == Drive::Off {
        if m.drive > 0.5 {
            f.drive = Drive::Warm;
            f.gain = (m.drive - 0.5) * 2.0;
        }
    } else if m.drive < 0.03 {
        f.drive = Drive::Off;
    } else {
        f.gain = around(fx.gain, m.drive, 1.0);
    }
    f
}

/// Samples rendered between updates of pitch, vibrato and glide.
const CHUNK: usize = 64;
/// Voices a synth has room for (more than any sound plays at once: the rest fade out notes that were taken).
pub const MAX_VOICES: usize = 32;
/// Keys held at once that a one-note sound remembers.
const STACK: usize = 16;

#[derive(Clone, Copy, Debug)]
enum Kind {
    Off,
    Pluck(PluckVoice),
    Piano(PianoVoice),
    Modal(ModalVoice),
    Analog(AnalogVoice),
    Fm(FmVoice),
    Organ(OrganVoice),
    Formant(FormantVoice),
    Drum(DrumVoice),
    Sampled(SampledVoice),
}

#[derive(Clone, Copy, Debug)]
struct Voice {
    kind: Kind,
    on: bool,
    /// The key as played (a key going up finds its voice by it).
    key: u8,
    /// The key is down.
    held: bool,
    /// Let go while the sustain pedal holds it.
    pedal: bool,
    /// Fading out for another note.
    choking: bool,
    /// When it started: the oldest is taken first.
    order: u64,
    /// The pitch as a fractional key, gliding to `to`.
    semi: f32,
    to: f32,
    /// Cents: this note's human touch, and the slow wander on top.
    detune: f32,
    walk: f32,
    /// Seconds since it started, and the vibrato's phase.
    t: f32,
    vib: f32,
    pan: f32,
    level: f32,
    /// The drum piece's choke group.
    group: u8,
    /// The last pitch handed to a string (it is bent only when it moves).
    bent: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            kind: Kind::Off,
            on: false,
            key: 0,
            held: false,
            pedal: false,
            choking: false,
            order: 0,
            semi: 60.0,
            to: 60.0,
            detune: 0.0,
            walk: 0.0,
            t: 0.0,
            vib: 0.0,
            pan: 0.0,
            level: 1.0,
            group: 0,
            bent: 0.0,
        }
    }
}

/// A breath: in before a phrase (a soft, rising hiss through the mouth), or out after one.
#[derive(Clone, Copy, Debug, Default)]
struct Breath {
    on: bool,
    t: f32,
    len: f32,
    level: f32,
    rising: bool,
    f1: Svf,
    f2: Svf,
    rng: Rng,
}

impl Breath {
    fn start(&mut self, inhale: bool, strength: f32, seed: u32, sr: f32) {
        let mut rng = Rng::new(seed);
        self.on = true;
        self.t = 0.0;
        self.rising = inhale;
        self.len = if inhale { 0.28 + 0.12 * rng.unit() } else { 0.35 + 0.1 * rng.unit() };
        self.level = strength.clamp(0.0, 2.0) * if inhale { 0.07 } else { 0.035 };
        let shift = 0.85 + 0.3 * rng.unit();
        self.f1.set(if inhale { 1400.0 } else { 900.0 } * shift, 0.35, sr);
        self.f2.set(if inhale { 3200.0 } else { 2200.0 } * shift, 0.25, sr);
        self.rng = rng;
    }

    fn render(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        if !self.on {
            return;
        }
        let dt = 1.0 / sr;
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = (self.t / self.len).min(1.0);
            // An inhale swells and stops; an exhale starts at once and fades.
            let env = if self.rising { x * x * (1.0 - x) * 6.75 } else { (1.0 - x) * (1.0 - x) * (x * 30.0).min(1.0) };
            let n = self.rng.noise();
            let v = (self.f1.bp(n) + 0.6 * self.f2.bp(n)) * env * self.level;
            *a += v;
            *b += v;
            self.t += dt;
        }
        if self.t >= self.len {
            self.on = false;
        }
    }
}

/// A sound being played.
pub struct Synth {
    sound: Sound,
    macros: Macros,
    sr: f32,
    tempo: f32,
    voices: [Voice; MAX_VOICES],
    /// A plucked string's two lines for each voice (none for the other engines), and room for one pluck's burst.
    lines: Vec<[Delay; 2]>,
    scratch: Vec<f32>,
    mono: [f32; CHUNK],
    vl: [f32; CHUNK],
    vr: [f32; CHUNK],
    ml: [f32; CHUNK],
    mr: [f32; CHUNK],
    fx: Fx,
    order: u64,
    stack: [u8; STACK],
    held: usize,
    pedal: bool,
    /// The pitch wheel in semitones.
    bend: f32,
    rng: Rng,
    breath: Breath,
    /// Seconds until the breath out after a phrase (below 0: none coming).
    exhale_in: f32,
    /// Chunks since anything was heard (the effects' tails count).
    quiet: u32,
}

impl Synth {
    /// Makes a synth playing `sound` at `sr` Hz (allocates, and decodes the sound's recordings the first time: call it
    /// off the audio thread).
    pub fn new(sound: &Sound, sr: f32, tempo: f32) -> Synth {
        prepare(sound);
        let sr = sr.max(8000.0);
        let (lines, scratch) = if matches!(sound.engine, Engine::Pluck(_)) {
            // Room for strings down to about 16 Hz.
            let n = (sr / 16.0) as usize + 16;
            ((0..MAX_VOICES).map(|_| [Delay::new(n), Delay::new(n)]).collect(), vec![0.0; 2 * n.next_power_of_two()])
        } else {
            (Vec::new(), Vec::new())
        };
        let macros = Macros::NEUTRAL;
        Synth {
            sound: *sound,
            macros,
            sr,
            tempo,
            voices: [Voice::default(); MAX_VOICES],
            lines,
            scratch,
            mono: [0.0; CHUNK],
            vl: [0.0; CHUNK],
            vr: [0.0; CHUNK],
            ml: [0.0; CHUNK],
            mr: [0.0; CHUNK],
            fx: Fx::new(&fx_with(&sound.fx, &macros), sr, tempo),
            order: 0,
            stack: [0; STACK],
            held: 0,
            pedal: false,
            bend: 0.0,
            rng: Rng::new(0x1E30_7A11),
            breath: Breath::default(),
            exhale_in: -1.0,
            quiet: u32::MAX / 2,
        }
    }

    pub fn sound(&self) -> &Sound {
        &self.sound
    }

    pub fn macros(&self) -> &Macros {
        &self.macros
    }

    pub fn sample_rate(&self) -> f32 {
        self.sr
    }

    /// New control settings (no allocation).
    pub fn set_macros(&mut self, m: &Macros) {
        if *m != self.macros {
            self.macros = *m;
            self.fx.set(&fx_with(&self.sound.fx, m), self.tempo);
        }
    }

    /// The song's tempo (the echo follows it).
    pub fn set_tempo(&mut self, bpm: f32) {
        let bpm = bpm.clamp(10.0, 999.0);
        if (bpm - self.tempo).abs() > 0.001 {
            self.tempo = bpm;
            self.fx.set_tempo(bpm);
        }
    }

    /// Makes each note's randomness different from another synth's.
    pub fn seed(&mut self, seed: u32) {
        self.rng = Rng::new(seed);
    }

    /// The pitch wheel, in semitones.
    pub fn set_bend(&mut self, semis: f32) {
        self.bend = semis.clamp(-24.0, 24.0);
    }

    /// Anything still sounding (a voice, or the effects' tails).
    pub fn active(&self) -> bool {
        self.breath.on
            || self.exhale_in >= 0.0
            || self.voices.iter().any(|v| v.on)
            || (self.quiet as f32) < 0.3 * self.sr / CHUNK as f32
    }

    /// Voices sounding now.
    pub fn voices(&self) -> usize {
        self.voices.iter().filter(|v| v.on && !v.choking).count()
    }

    fn note_info(&mut self, key: u8, vel: f32, hz: f32) -> NoteInfo {
        let v = vel.clamp(0.0, 1.0);
        NoteInfo {
            key,
            vel: v,
            hz,
            level: db(self.sound.vel.clamp(0.0, 1.0) * 24.0 * (v - 0.8)),
            tone: (self.macros.tone - 0.5) * 2.0,
            breath: self.macros.breath * 2.0,
            seed: self.rng.next_u32(),
        }
    }

    /// The drift of this sound with the Human control applied, in cents.
    fn drift(&self) -> f32 {
        self.sound.drift * self.macros.human * 2.0
    }

    /// The pitch of a voice now, in Hz.
    fn voice_hz(&self, v: &Voice) -> f32 {
        let vib = &self.sound.vibrato;
        let mut cents = v.detune + v.walk;
        if vib.depth > 0.0 && v.t > vib.delay {
            let fade = ((v.t - vib.delay) / 0.4).min(1.0);
            cents += vib.depth * fade * sin_turns(v.vib);
        }
        key_hz(v.semi + self.bend + cents / 100.0)
    }

    /// The key a played key sounds at.
    fn sounding(&self, key: u8) -> u8 {
        (i16::from(key) + i16::from(self.sound.transpose)).clamp(0, 127) as u8
    }

    /// Fades a voice out quickly (its slot is wanted).
    fn choke(&mut self, i: usize, secs: f32) {
        let v = &mut self.voices[i];
        if !v.on {
            return;
        }
        v.choking = true;
        v.held = false;
        v.pedal = false;
        match &mut v.kind {
            Kind::Off => v.on = false,
            Kind::Pluck(x) => x.choke(secs),
            Kind::Piano(x) => x.choke(secs),
            Kind::Modal(x) => x.choke(secs),
            Kind::Analog(x) => x.choke(secs),
            Kind::Fm(x) => x.choke(secs),
            Kind::Organ(x) => x.choke(secs),
            Kind::Formant(x) => x.choke(secs),
            Kind::Drum(x) => x.choke(secs),
            Kind::Sampled(x) => x.choke(secs),
        }
    }

    /// Lets a voice ring out as its key goes up.
    fn release(&mut self, i: usize) {
        let sound = self.sound;
        let v = &mut self.voices[i];
        v.held = false;
        v.pedal = false;
        match (&mut v.kind, &sound.engine) {
            (Kind::Pluck(x), Engine::Pluck(p)) => x.release(p),
            (Kind::Piano(x), Engine::Piano(p)) => x.release(p),
            (Kind::Modal(x), Engine::Modal(p)) => x.release(p),
            (Kind::Analog(x), _) => x.release(),
            (Kind::Fm(x), _) => x.release(),
            (Kind::Organ(x), _) => x.release(),
            (Kind::Formant(x), _) => x.release(),
            (Kind::Sampled(x), Engine::Sampled(_)) => x.release(),
            // A drum rings out whatever the key does.
            _ => {}
        }
    }

    /// A free voice, taking the oldest when the sound already plays as many notes as it may.
    fn take(&mut self) -> usize {
        let poly = usize::from(self.sound.poly.max(1));
        let live = self.voices.iter().filter(|v| v.on && !v.choking).count();
        if live >= poly {
            // Let go of the oldest note: a released one first.
            let pick = |held: bool| {
                self.voices
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.on && !v.choking && (v.held || v.pedal) == held)
                    .min_by_key(|(_, v)| v.order)
                    .map(|(i, _)| i)
            };
            if let Some(i) = pick(false).or_else(|| pick(true)) {
                self.choke(i, 0.015);
            }
        }
        if let Some(i) = self.voices.iter().position(|v| !v.on) {
            return i;
        }
        // Every slot busy fading: cut the oldest.
        let i = self.voices.iter().enumerate().min_by_key(|(_, v)| v.order).map(|(i, _)| i).unwrap_or(0);
        self.voices[i].on = false;
        i
    }

    fn push_key(&mut self, key: u8) {
        self.pop_key(key);
        if self.held == STACK {
            self.stack.copy_within(1.., 0);
            self.held -= 1;
        }
        self.stack[self.held] = key;
        self.held += 1;
    }

    fn pop_key(&mut self, key: u8) {
        if let Some(i) = self.stack[..self.held].iter().position(|&k| k == key) {
            self.stack.copy_within(i + 1..self.held, i);
            self.held -= 1;
        }
    }

    /// The voice a one-note sound is playing (the newest that is not fading).
    fn mono_voice(&self) -> Option<usize> {
        self.voices.iter().enumerate().filter(|(_, v)| v.on && !v.choking).max_by_key(|(_, v)| v.order).map(|(i, _)| i)
    }

    /// A one-note sound plays `key` instead of what voice `i` plays: an engine that can goes on from where it is (no
    /// click), the others start a new note; either slides there if the sound glides and the last key was still down.
    fn restart(&mut self, i: usize, key: u8, vel: f32, following: bool) {
        let from = self.voices[i].semi;
        let keeps = matches!(self.voices[i].kind, Kind::Analog(_) | Kind::Fm(_) | Kind::Organ(_) | Kind::Formant(_));
        let j = if keeps {
            i
        } else {
            self.choke(i, 0.01);
            self.take()
        };
        self.start_voice(j, key, vel, keeps);
        if self.sound.glide > 0.0 && following {
            self.voices[j].semi = from;
        }
    }

    /// A one-note recorded instrument slurs to `key`: the note sounding fades out as the new one fades in from its
    /// recording's steady part (no second attack), sliding there from the old pitch if the sound glides.
    fn slur(&mut self, i: usize, key: u8, vel: f32) {
        let from = self.voices[i].semi;
        self.choke(i, 0.08);
        let j = self.take();
        self.start_voice(j, key, vel, true);
        if self.sound.glide > 0.0 {
            self.voices[j].semi = from;
        }
    }

    /// Starts an engine voice in slot `i` (`legato`: the voice was sounding and goes on from where it is; for a
    /// recorded instrument, a slur from another note).
    fn start_voice(&mut self, i: usize, key: u8, vel: f32, legato: bool) {
        let sounding = self.sounding(key);
        let drift = self.drift();
        let detune = self.rng.soft_noise() * drift * 0.5;
        let semi = f32::from(sounding);
        let sr = self.sr;
        let sound = self.sound;
        let hz = key_hz(semi + self.bend + detune / 100.0);
        let note = self.note_info(sounding, vel, hz);
        self.order += 1;
        let order = self.order;
        let spread = sound.spread * ((semi - 64.0) / 40.0).clamp(-1.0, 1.0);
        let vib = self.rng.unit();
        let v = &mut self.voices[i];
        let was = if legato { v.kind } else { Kind::Off };
        *v = Voice {
            on: true,
            key,
            held: true,
            order,
            semi,
            to: semi,
            detune,
            pan: spread,
            level: note.level,
            vib,
            bent: hz,
            ..Voice::default()
        };
        v.kind = match &sound.engine {
            Engine::Pluck(p) => {
                let mut x = PluckVoice::default();
                if let Some(lines) = self.lines.get_mut(i) {
                    x.start(p, &note, lines, &mut self.scratch, sr);
                }
                Kind::Pluck(x)
            }
            Engine::Piano(p) => {
                let mut x = PianoVoice::default();
                x.start(p, &note, sr);
                Kind::Piano(x)
            }
            Engine::Modal(p) => {
                let mut x = ModalVoice::default();
                x.start(p, &note, sr);
                Kind::Modal(x)
            }
            Engine::Analog(p) => {
                let mut x = if let Kind::Analog(x) = was { x } else { AnalogVoice::default() };
                x.start(p, &sound.amp, &note, sr, legato && matches!(was, Kind::Analog(_)));
                Kind::Analog(x)
            }
            Engine::Fm(p) => {
                let mut x = if let Kind::Fm(x) = was { x } else { FmVoice::default() };
                x.start(p, &note, sr, legato && matches!(was, Kind::Fm(_)));
                Kind::Fm(x)
            }
            Engine::Organ(p) => {
                let mut x = if let Kind::Organ(x) = was { x } else { OrganVoice::default() };
                x.start(p, &sound.amp, &note, sr, legato && matches!(was, Kind::Organ(_)));
                Kind::Organ(x)
            }
            Engine::Formant(p) => {
                let mut x = if let Kind::Formant(x) = was { x } else { FormantVoice::default() };
                x.start(p, &sound.amp, &note, sr, legato && matches!(was, Kind::Formant(_)));
                Kind::Formant(x)
            }
            Engine::Sampled(p) => {
                let mut x = SampledVoice::default();
                x.start(p, &sound.amp, &note, sr, legato);
                Kind::Sampled(x)
            }
            Engine::Drums(_) => Kind::Off,
        };
        if let Kind::Off = v.kind {
            v.on = false;
        }
    }

    /// A key goes down (`vel` 0..1).
    pub fn note_on(&mut self, key: u8, vel: f32) {
        if vel <= 0.0 {
            self.note_off(key);
            return;
        }
        if key == BREATH_KEY {
            if self.sound.breath {
                let seed = self.rng.next_u32();
                self.breath.start(true, vel * self.macros.breath * 2.0, seed, self.sr);
            }
            return;
        }
        self.quiet = 0;
        if let Engine::Drums(k) = self.sound.engine {
            self.drum_on(drums::kit(usize::from(k)), key, vel);
            return;
        }
        self.exhale_in = -1.0;
        let mono = self.sound.poly <= 1;
        self.push_key(key);
        if mono {
            match self.mono_voice() {
                Some(i) => {
                    let v = self.voices[i];
                    // Another key is still down (or the pedal holds the note): this one follows on from it.
                    let following = v.held || v.pedal;
                    if following && self.sound.legato && matches!(v.kind, Kind::Sampled(_)) {
                        self.slur(i, key, vel);
                    } else if following && self.sound.legato {
                        // A slur: the note keeps sounding and slides (or steps) to the new key.
                        let to = f32::from(self.sounding(key));
                        let v = &mut self.voices[i];
                        v.key = key;
                        v.to = to;
                        v.held = true;
                        if self.sound.glide <= 0.0 {
                            v.semi = to;
                        }
                    } else {
                        self.restart(i, key, vel, following);
                    }
                }
                None => {
                    let i = self.take();
                    self.start_voice(i, key, vel, false);
                }
            }
            return;
        }
        // The same key again: the old note stops (a string plucked again, a key struck again).
        for i in 0..MAX_VOICES {
            let v = &self.voices[i];
            if v.on && !v.choking && v.key == key {
                self.choke(i, 0.03);
            }
        }
        let i = self.take();
        self.start_voice(i, key, vel, false);
    }

    fn drum_on(&mut self, kit: &'static Kit, key: u8, vel: f32) {
        let Some(piece) = kit.piece(key) else { return };
        // Pieces of a choke group cut each other (a closed hi-hat stops an open one); the same piece rings over itself
        // twice at most.
        let mut same = 0;
        let mut oldest: Option<usize> = None;
        for i in 0..MAX_VOICES {
            let v = self.voices[i];
            if !v.on || v.choking {
                continue;
            }
            if piece.choke != 0 && v.group == piece.choke && v.key != key {
                self.choke(i, 0.02);
            } else if v.key == key {
                same += 1;
                if oldest.is_none_or(|o| self.voices[o].order > v.order) {
                    oldest = Some(i);
                }
            }
        }
        if same >= 2 {
            if let Some(o) = oldest {
                self.choke(o, 0.03);
            }
        }
        let i = self.take();
        let drift = self.drift();
        let detune = self.rng.soft_noise() * drift * 0.3;
        let note = self.note_info(key, vel, key_hz(f32::from(key) + detune / 100.0));
        self.order += 1;
        let kind = if piece.hits.is_some() {
            let mut x = SampledVoice::default();
            // As loud as a made piece at the same level (a made one is scaled by its level like this as it plays).
            x.hit(&piece.hits, piece.level * 0.8, &note, self.sr);
            Kind::Sampled(x)
        } else {
            let mut x = DrumVoice::default();
            x.start(piece, &note, self.sr);
            Kind::Drum(x)
        };
        self.voices[i] = Voice {
            kind,
            on: true,
            key,
            held: false,
            order: self.order,
            semi: f32::from(key),
            to: f32::from(key),
            pan: piece.pan,
            level: note.level,
            group: piece.choke,
            ..Voice::default()
        };
    }

    /// A key goes up.
    pub fn note_off(&mut self, key: u8) {
        if key == BREATH_KEY || self.sound.is_drums() {
            return;
        }
        let was_held = self.held;
        self.pop_key(key);
        if self.sound.poly <= 1 {
            let Some(i) = self.mono_voice() else { return };
            if self.voices[i].key != key {
                return;
            }
            if self.held > 0 {
                // Back to the key still held.
                let back = self.stack[self.held - 1];
                if self.sound.legato && matches!(self.voices[i].kind, Kind::Sampled(_)) {
                    self.slur(i, back, 0.75);
                } else if self.sound.legato {
                    let to = f32::from(self.sounding(back));
                    let v = &mut self.voices[i];
                    v.key = back;
                    v.to = to;
                    if self.sound.glide <= 0.0 {
                        v.semi = to;
                    }
                } else if matches!(self.voices[i].kind, Kind::Analog(_) | Kind::Fm(_) | Kind::Organ(_) | Kind::Formant(_)) {
                    self.restart(i, back, 0.75, true);
                } else {
                    self.release(i);
                }
                return;
            }
            if self.pedal {
                self.voices[i].pedal = true;
                self.voices[i].held = false;
            } else {
                self.release(i);
                self.phrase_end(was_held);
            }
            return;
        }
        for i in 0..MAX_VOICES {
            let v = &self.voices[i];
            if v.on && v.held && v.key == key {
                if self.pedal {
                    let v = &mut self.voices[i];
                    v.held = false;
                    v.pedal = true;
                } else {
                    self.release(i);
                }
            }
        }
        if self.held == 0 && !self.pedal {
            self.phrase_end(was_held);
        }
    }

    /// The last key of a phrase went up: a wind player breathes out.
    fn phrase_end(&mut self, was_held: usize) {
        if self.sound.breath && was_held > 0 && self.macros.breath > 0.05 {
            // Only if nothing follows soon: staccato notes are not phrases.
            self.exhale_in = 0.2;
        }
    }

    /// A breath in before a phrase (wind instruments, brass and voices only).
    pub fn breath_in(&mut self, strength: f32) {
        if self.sound.breath {
            let seed = self.rng.next_u32();
            self.breath.start(true, strength * self.macros.breath * 2.0, seed, self.sr);
        }
    }

    /// The sustain pedal.
    pub fn sustain(&mut self, down: bool) {
        self.pedal = down;
        if !down {
            for i in 0..MAX_VOICES {
                if self.voices[i].on && self.voices[i].pedal {
                    self.release(i);
                }
            }
        }
    }

    /// Every key up (the pedal too).
    pub fn all_off(&mut self) {
        self.held = 0;
        self.pedal = false;
        for i in 0..MAX_VOICES {
            if self.voices[i].on && (self.voices[i].held || self.voices[i].pedal) {
                self.release(i);
            }
        }
    }

    /// Silence now: every voice fades in a few milliseconds and the effects' tails stop.
    pub fn kill(&mut self) {
        self.held = 0;
        self.pedal = false;
        for i in 0..MAX_VOICES {
            self.choke(i, 0.004);
        }
        self.breath.on = false;
        self.exhale_in = -1.0;
        self.fx.clear();
    }

    /// Adds the sound of the next `l.len()` samples to `l` and `r`.
    pub fn render(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        let mut at = 0;
        while at < n {
            let len = (n - at).min(CHUNK);
            self.chunk(len);
            let g = db(self.sound.gain);
            for k in 0..len {
                // A blow-up (it should never happen) must not reach the speakers.
                let (a, b) = (self.ml[k] * g, self.mr[k] * g);
                l[at + k] += if a.is_finite() { a.clamp(-4.0, 4.0) } else { 0.0 };
                r[at + k] += if b.is_finite() { b.clamp(-4.0, 4.0) } else { 0.0 };
            }
            at += len;
        }
    }

    /// Renders one chunk into `ml` / `mr`.
    fn chunk(&mut self, len: usize) {
        self.ml[..len].fill(0.0);
        self.mr[..len].fill(0.0);
        let sr = self.sr;
        let dt = len as f32 / sr;
        let sound = self.sound;
        let glide = if sound.glide > 0.0 { t60(sound.glide, sr / len as f32) } else { 0.0 };
        let drift = self.drift();
        // The wander's pull back and push (an Ornstein-Uhlenbeck walk whose spread is about `drift` cents).
        let theta = (dt / 0.6).min(1.0);
        let sigma = drift * (2.0 * theta).sqrt();
        let mut any = false;
        for i in 0..MAX_VOICES {
            if !self.voices[i].on {
                continue;
            }
            any = true;
            {
                let noise = self.rng.soft_noise() * 1.2;
                let v = &mut self.voices[i];
                v.semi = v.to + (v.semi - v.to) * glide;
                if drift > 0.0 {
                    v.walk += -v.walk * theta + sigma * noise;
                }
                v.t += dt;
                v.vib += sound.vibrato.rate * dt;
                v.vib -= v.vib.floor();
            }
            let v = self.voices[i];
            let hz = self.voice_hz(&v);
            let level = v.level;
            let bend_to = (hz - v.bent).abs() > 0.01;
            let mut stereo = false;
            self.mono[..len].fill(0.0);
            let alive = match (&mut self.voices[i].kind, &sound.engine) {
                (Kind::Pluck(x), Engine::Pluck(p)) => match self.lines.get_mut(i) {
                    Some(lines) => {
                        if bend_to {
                            x.bend(hz);
                        }
                        x.render(p, lines, level, &mut self.mono[..len])
                    }
                    None => false,
                },
                (Kind::Piano(x), Engine::Piano(p)) => x.render(level, p, &mut self.mono[..len]),
                (Kind::Modal(x), Engine::Modal(p)) => x.render(level, p, &mut self.mono[..len]),
                (Kind::Analog(x), Engine::Analog(p)) => {
                    stereo = true;
                    self.vl[..len].fill(0.0);
                    self.vr[..len].fill(0.0);
                    x.render(p, hz, level, &mut self.vl[..len], &mut self.vr[..len])
                }
                (Kind::Fm(x), Engine::Fm(p)) => x.render(p, hz, level, &mut self.mono[..len]),
                (Kind::Organ(x), Engine::Organ(p)) => x.render(p, hz, level, &mut self.mono[..len]),
                (Kind::Formant(x), Engine::Formant(p)) => {
                    stereo = true;
                    self.vl[..len].fill(0.0);
                    self.vr[..len].fill(0.0);
                    x.render(p, hz, level, &mut self.vl[..len], &mut self.vr[..len])
                }
                (Kind::Drum(x), _) => x.render(level, &mut self.mono[..len]),
                (Kind::Sampled(x), _) => {
                    stereo = true;
                    self.vl[..len].fill(0.0);
                    self.vr[..len].fill(0.0);
                    x.render(hz, level, &mut self.vl[..len], &mut self.vr[..len])
                }
                _ => false,
            };
            if bend_to {
                self.voices[i].bent = hz;
            }
            // Balance: the far side keeps all of it, the near side gives some up.
            let pan = v.pan.clamp(-1.0, 1.0);
            let (gl, gr) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
            if stereo {
                for k in 0..len {
                    self.ml[k] += self.vl[k] * gl;
                    self.mr[k] += self.vr[k] * gr;
                }
            } else {
                for k in 0..len {
                    self.ml[k] += self.mono[k] * gl;
                    self.mr[k] += self.mono[k] * gr;
                }
            }
            if !alive {
                self.voices[i].on = false;
                self.voices[i].kind = Kind::Off;
            }
        }
        if self.exhale_in >= 0.0 {
            self.exhale_in -= dt;
            if self.exhale_in < 0.0 && self.held == 0 {
                let seed = self.rng.next_u32();
                self.breath.start(false, self.macros.breath * 2.0, seed, sr);
            }
        }
        if self.breath.on {
            any = true;
            self.breath.render(&mut self.ml[..len], &mut self.mr[..len], sr);
        }
        if any || (self.quiet as f32) < 0.3 * sr / CHUNK as f32 {
            self.fx.process(&mut self.ml[..len], &mut self.mr[..len]);
            let peak = self.ml[..len].iter().chain(self.mr[..len].iter()).fold(0.0f32, |m, x| m.max(x.abs()));
            if any || peak > 1e-5 {
                self.quiet = 0;
            } else {
                self.quiet = self.quiet.saturating_add(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints how much louder each made drum piece is than the recorded one that replaced it (the same piece without
    /// its recordings), as dB for its recordings' `Hits::gain`. Loudness as `catalog::tests::loudness` hears it, a hit
    /// as loud as its loudest 100 ms.
    #[test]
    #[ignore]
    fn recorded_pieces_balance() {
        use self::core::Biquad;
        let sr = 48_000.0;
        let loud = |l: &[f32], r: &[f32]| -> f32 {
            let mut hp = [Biquad::highpass(60.0, 0.7, sr), Biquad::highpass(60.0, 0.7, sr)];
            let mut shelf = [Biquad::high_shelf(1500.0, 4.0, sr), Biquad::high_shelf(1500.0, 4.0, sr)];
            let w: Vec<f32> = l
                .iter()
                .zip(r)
                .map(|(a, b)| {
                    let (a, b) = (shelf[0].run(hp[0].run(*a)), shelf[1].run(hp[1].run(*b)));
                    (a * a + b * b) * 0.5
                })
                .collect();
            let best = w.chunks((sr * 0.1) as usize).map(|c| c.iter().sum::<f32>() / c.len() as f32).fold(0.0, f32::max);
            10.0 * best.max(1e-12).log10()
        };
        sampler::load_all();
        let n = (sr * 1.5) as usize;
        for kit in drums::KITS.iter() {
            for piece in kit.pieces.iter().filter(|p| p.hits.is_some()) {
                let (mut made, mut recorded) = (0.0, 0.0);
                for seed in 1..=4 {
                    let note = NoteInfo { key: piece.key, vel: 0.8, hz: key_hz(f32::from(piece.key)), level: 1.0, tone: 0.0, breath: 1.0, seed };
                    let mut d = DrumVoice::default();
                    d.start(piece, &note, sr);
                    let mut mono = vec![0.0f32; n];
                    for c in mono.chunks_mut(64) {
                        d.render(1.0, c);
                    }
                    made += loud(&mono, &mono) / 4.0;
                    let mut x = SampledVoice::default();
                    x.hit(&piece.hits, piece.level * 0.8, &note, sr);
                    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
                    for (cl, cr) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
                        x.render(note.hz, 1.0, cl, cr);
                    }
                    recorded += loud(&l, &r) / 4.0;
                }
                println!("balance {} {} {:.1} {:.1} {:+.1}", kit.id, piece.key, made, recorded, made - recorded);
            }
        }
    }

    fn play(sound: &Sound, keys: &[u8], secs: f32) -> (Vec<f32>, Vec<f32>) {
        let sr = 48_000.0;
        let mut s = Synth::new(sound, sr, 120.0);
        for &k in keys {
            s.note_on(k, 0.8);
        }
        let n = (secs * sr) as usize;
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        let half = n / 2;
        s.render(&mut l[..half], &mut r[..half]);
        for &k in keys {
            s.note_off(k);
        }
        s.render(&mut l[half..], &mut r[half..]);
        (l, r)
    }

    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0.0, |m, v| m.max(v.abs()))
    }

    #[test]
    fn every_engine_makes_sound() {
        let engines = [
            Engine::Pluck(Pluck { body: pluck::GUITAR_BODY, body_mix: 0.5, ..Pluck::new() }),
            Engine::Piano(Piano::new()),
            Engine::Modal(Modal::new(modal::MARIMBA, modal::count(&modal::MARIMBA))),
            Engine::Analog(Analog::new()),
            Engine::Organ(Organ::new([1.0, 0.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0])),
            Engine::Formant(Formant { peaks: formant::AH, air: 0.3, ..Formant::new() }),
        ];
        for e in engines {
            let (l, r) = play(&Sound::new(e), &[60, 64, 67], 1.0);
            let p = peak(&l).max(peak(&r));
            assert!(p > 0.01 && p < 4.0, "{e:?}: {p}");
            assert!(l.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn drums_play_their_pieces() {
        for k in 0..drums::KITS.len() {
            let sound = Sound::new(Engine::Drums(k as u8));
            let kit = drums::kit(k);
            for piece in kit.pieces {
                let (l, _) = play(&sound, &[piece.key], 0.3);
                let p = peak(&l);
                assert!(p > 0.005 && p < 4.0, "{} {}: {p}", kit.name, piece.name);
            }
        }
    }

    #[test]
    fn a_drum_hit_ends_and_frees_its_voice() {
        let mut s = Synth::new(&Sound::new(Engine::Drums(0)), 48_000.0, 120.0);
        s.note_on(42, 0.8);
        let (mut l, mut r) = (vec![0.0; 48_000], vec![0.0; 48_000]);
        s.render(&mut l, &mut r);
        assert_eq!(s.voices(), 0);
    }

    #[test]
    fn voices_are_limited_to_the_sound() {
        let sound = Sound::new(Engine::Piano(Piano::new())).poly(4);
        let mut s = Synth::new(&sound, 48_000.0, 120.0);
        for k in 50..60 {
            s.note_on(k, 0.8);
        }
        assert!(s.voices() <= 4);
    }

    #[test]
    fn a_legato_line_keeps_one_voice() {
        let sound = Sound::new(Engine::Analog(Analog::new())).mono(true, 0.05);
        let mut s = Synth::new(&sound, 48_000.0, 120.0);
        s.note_on(60, 0.8);
        s.note_on(62, 0.8);
        s.note_on(64, 0.8);
        assert_eq!(s.voices(), 1);
        s.note_off(64);
        let i = s.mono_voice().unwrap();
        assert_eq!(s.voices[i].key, 62);
    }

    #[test]
    fn a_breath_is_heard_on_a_wind_only() {
        let wind = Sound::new(Engine::Formant(Formant::new())).breathy();
        let mut s = Synth::new(&wind, 48_000.0, 120.0);
        s.note_on(BREATH_KEY, 0.8);
        let (mut l, mut r) = (vec![0.0; 24_000], vec![0.0; 24_000]);
        s.render(&mut l, &mut r);
        assert!(peak(&l) > 0.001);
        let mut s = Synth::new(&Sound::new(Engine::Piano(Piano::new())), 48_000.0, 120.0);
        s.note_on(BREATH_KEY, 0.8);
        let (mut l, mut r) = (vec![0.0; 24_000], vec![0.0; 24_000]);
        s.render(&mut l, &mut r);
        assert_eq!(peak(&l), 0.0);
    }

    #[test]
    fn macros_move_around_the_preset() {
        assert_eq!(around(0.2, 0.5, 0.7), 0.2);
        assert_eq!(around(0.2, 0.0, 0.7), 0.0);
        assert!((around(0.2, 1.0, 0.7) - 0.7).abs() < 1e-6);
        let f = fx_with(&fx::FX, &Macros { drive: 1.0, ..Macros::NEUTRAL });
        assert_eq!(f.drive, Drive::Warm);
    }
}
