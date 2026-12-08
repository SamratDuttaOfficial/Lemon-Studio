// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The jam's sound, as the audio device plays it: the layers' instruments played live from the keyboard and from what
//! was recorded, round a loop of a few bars, with a metronome and a count-in.
//!
//! The window talks to it through a [`Link`]: commands one way, what was recorded (and things to free) the other, and
//! the loop's position for drawing. [`Audio::render`] never allocates, frees or waits.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use crossbeam_queue::ArrayQueue;

use crate::dsp::core::t60;
use crate::dsp::{Macros, Synth};

/// Ticks in a beat of the jam's loop.
pub const PPQ: u32 = 96;
/// Beats in a bar.
pub const BEATS: u32 = 4;
/// Layers a jam has at most.
pub const MAX_LAYERS: usize = 8;
/// The longest block the device asks for, in frames.
const MAX_FRAMES: usize = 16384;
/// Samples between looks at the clock, the keys and the loop's notes (events land within 0.7 ms at 48 kHz).
const STEP: usize = 32;

/// A recorded note: its start and length in ticks from the loop's start, its key and velocity (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub start: u32,
    pub len: u32,
    pub key: u8,
    pub vel: f32,
}

/// What the window tells the sound.
pub enum Cmd {
    /// A key of a layer goes down (`at` when it was pressed; `after` seconds later: a strum's later strings, an
    /// arpeggio's later notes). `roll`: held, it repeats this many times a beat (0: it does not).
    On { layer: u8, key: u8, vel: f32, at: Instant, after: f32, roll: f32 },
    Off { layer: u8, key: u8, at: Instant, after: f32 },
    /// A key goes up now, and what of it was still to come does not come (an arpeggio let go).
    Cut { layer: u8, key: u8, at: Instant },
    /// A layer's instrument (`None`: the layer is gone). The one it replaces comes back to be freed.
    Synth { layer: u8, synth: Option<Box<Synth>> },
    /// What a layer recorded, sorted by start. The list it replaces comes back to be freed.
    Notes { layer: u8, notes: Box<Vec<Note>> },
    /// A layer's level (linear) and whether it is heard.
    Mix { layer: u8, gain: f32, heard: bool },
    Macros { layer: u8, macros: Macros },
    Sustain { layer: u8, down: bool },
    Tempo(f32),
    /// The loop's length in bars.
    Bars(u32),
    Metronome(bool),
    /// The metronome's level (linear).
    Click(f32),
    /// Plays the loop from its start, or stops it.
    Play(bool),
    /// Records the live notes of a layer from now (stopped: after a bar's count-in, from the loop's start), or stops
    /// recording.
    Record(Option<u8>),
    /// Every note of every layer stops at once.
    Panic,
}

/// What the sound tells the window.
pub enum Event {
    /// A key of the recorded layer went down or up at `tick` of the loop.
    Rec { layer: u8, key: u8, vel: f32, tick: f64, on: bool },
    /// The loop went round while recording (the notes held across are cut at the end and start again).
    Round { layer: u8 },
    /// Things the sound let go of, for the window to free.
    Synth(Box<Synth>),
    Notes(Box<Vec<Note>>),
}

const RUNNING: u32 = 1;
const PLAYING: u32 = 2;
const RECORDING: u32 = 4;
const COUNTING: u32 = 8;

/// What the window and the sound share.
pub struct Link {
    cmds: ArrayQueue<Cmd>,
    events: ArrayQueue<Event>,
    /// The loop's position in ticks (f64 bits; below 0 during the count-in).
    tick: AtomicU64,
    state: AtomicU32,
    /// Blocks played (the window can tell the sound is alive).
    blocks: AtomicU64,
    /// The output's peak since the window last looked (f32 bits).
    peak: AtomicU32,
    /// The window let go of the sound: the device stops playing it.
    gone: AtomicBool,
    /// The sample rate the sound plays at (0 until it is made).
    rate: AtomicU32,
}

impl Link {
    pub fn new() -> Arc<Link> {
        Arc::new(Link {
            cmds: ArrayQueue::new(1024),
            events: ArrayQueue::new(4096),
            tick: AtomicU64::new(0f64.to_bits()),
            state: AtomicU32::new(0),
            blocks: AtomicU64::new(0),
            peak: AtomicU32::new(0),
            gone: AtomicBool::new(false),
            rate: AtomicU32::new(0),
        })
    }

    /// The sample rate the sound plays at, once the device made it (instruments are made at this rate).
    pub fn rate(&self) -> Option<u32> {
        Some(self.rate.load(Ordering::Acquire)).filter(|&r| r > 0)
    }

    /// Sends a command; one that does not fit (the sound is not playing) comes back.
    pub fn send(&self, c: Cmd) -> Result<(), Cmd> {
        self.cmds.push(c)
    }

    pub fn event(&self) -> Option<Event> {
        self.events.pop()
    }

    pub fn tick(&self) -> f64 {
        f64::from_bits(self.tick.load(Ordering::Relaxed))
    }

    fn has(&self, bit: u32) -> bool {
        self.state.load(Ordering::Relaxed) & bit != 0
    }

    /// The clock runs (playing, counting in, or the metronome on its own).
    pub fn running(&self) -> bool {
        self.has(RUNNING)
    }

    pub fn playing(&self) -> bool {
        self.has(PLAYING)
    }

    pub fn recording(&self) -> bool {
        self.has(RECORDING)
    }

    pub fn counting(&self) -> bool {
        self.has(COUNTING)
    }

    pub fn blocks(&self) -> u64 {
        self.blocks.load(Ordering::Relaxed)
    }

    /// The output's peak since the last call.
    pub fn take_peak(&self) -> f32 {
        f32::from_bits(self.peak.swap(0, Ordering::Relaxed))
    }

    /// Lets go of the sound (the device stops playing it).
    pub fn close(&self) {
        self.gone.store(true, Ordering::Release);
    }

    pub fn closed(&self) -> bool {
        self.gone.load(Ordering::Acquire)
    }
}

/// A live key waiting for its moment.
#[derive(Clone, Copy, Debug)]
struct Pending {
    due: u64,
    layer: u8,
    key: u8,
    vel: f32,
    on: bool,
    roll: f32,
}

/// A held key that repeats.
#[derive(Clone, Copy, Debug)]
struct Roll {
    key: u8,
    vel: f32,
    next: u64,
    period: u64,
}

/// A layer as the sound plays it.
struct Lane {
    synth: Option<Box<Synth>>,
    notes: Box<Vec<Note>>,
    gain: f32,
    heard: bool,
    /// Keys the loop holds down, and the tick each goes up at.
    held: Vec<(u8, f64)>,
    /// Keys the player holds down. The loop does not strike or let go of a key the player holds, and the player
    /// letting go of a key the loop holds leaves it to the loop: a drone or a held note goes on under the other.
    live: [bool; 128],
    rolls: Vec<Roll>,
    l: Vec<f32>,
    r: Vec<f32>,
}

impl Lane {
    fn new() -> Lane {
        Lane {
            synth: None,
            notes: Box::new(Vec::new()),
            gain: 1.0,
            heard: true,
            held: Vec::with_capacity(128),
            live: [false; 128],
            rolls: Vec::with_capacity(16),
            l: vec![0.0; STEP],
            r: vec![0.0; STEP],
        }
    }

    /// Lets go of every key the loop holds (those the player holds go on).
    fn release_held(&mut self) {
        if let Some(s) = self.synth.as_deref_mut() {
            for &(k, _) in &self.held {
                if !self.live[usize::from(k & 127)] {
                    s.note_off(k);
                }
            }
        }
        self.held.clear();
    }

    /// The loop holds `key` down now.
    fn holds(&self, key: u8) -> bool {
        self.held.iter().any(|h| h.0 == key)
    }
}

/// The metronome's click: a short sine blip, higher on the bar's first beat.
#[derive(Default)]
struct Click {
    phase: f32,
    inc: f32,
    level: f32,
    fall: f32,
}

impl Click {
    fn hit(&mut self, accent: bool, volume: f32, sr: f32) {
        self.phase = 0.0;
        self.inc = if accent { 1760.0 } else { 1320.0 } / sr;
        self.level = volume * if accent { 1.0 } else { 0.7 };
        self.fall = t60(0.06, sr);
    }

    fn render(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.level < 1e-4 {
            return;
        }
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let v = (self.phase * std::f32::consts::TAU).sin() * self.level;
            self.phase = (self.phase + self.inc).fract();
            self.level *= self.fall;
            *a += v;
            *b += v;
        }
    }
}

/// The jam's sound.
pub struct Audio {
    link: Arc<Link>,
    sr: f32,
    lanes: Vec<Lane>,
    click: Click,
    tempo: f32,
    bars: u32,
    metronome: bool,
    volume: f32,
    playing: bool,
    rec: Option<u8>,
    running: bool,
    /// Where the clock is (ticks; below 0 while counting in).
    tick: f64,
    /// Samples played since the start, and when and where the last block started.
    samples: u64,
    last: Option<(Instant, u64)>,
    frames: usize,
    pending: Vec<Pending>,
    l: Vec<f32>,
    r: Vec<f32>,
    /// The output limiter's gain.
    limit: f32,
}

impl Audio {
    /// A jam's sound at `sr` Hz (allocates: made off the audio thread).
    pub fn new(link: Arc<Link>, sr: f32) -> Audio {
        link.rate.store(sr.max(8000.0).round() as u32, Ordering::Release);
        Audio {
            link,
            sr: sr.max(8000.0),
            lanes: (0..MAX_LAYERS).map(|_| Lane::new()).collect(),
            click: Click::default(),
            tempo: 100.0,
            bars: 4,
            metronome: false,
            volume: 0.3,
            playing: false,
            rec: None,
            running: false,
            tick: 0.0,
            samples: 0,
            last: None,
            frames: 512,
            pending: Vec::with_capacity(512),
            l: vec![0.0; MAX_FRAMES],
            r: vec![0.0; MAX_FRAMES],
            limit: 1.0,
        }
    }

    pub fn link(&self) -> &Arc<Link> {
        &self.link
    }

    fn loop_ticks(&self) -> f64 {
        f64::from(self.bars.max(1) * BEATS * PPQ)
    }

    fn ticks_per_sample(&self) -> f64 {
        f64::from(self.tempo) / 60.0 * f64::from(PPQ) / f64::from(self.sr)
    }

    /// Hands a thing back for the window to free (kept, silent, if the window is not taking them).
    fn give_back(&mut self, e: Event) {
        let _ = self.link.events.push(e);
    }

    fn lane(&mut self, layer: u8) -> Option<&mut Lane> {
        self.lanes.get_mut(usize::from(layer))
    }

    /// The sample a key pressed at `at` sounds on: one block after it was pressed, so keys keep their spacing.
    fn due(&self, at: Instant, after: f32) -> u64 {
        let ahead = match self.last {
            Some((when, _)) => at.saturating_duration_since(when).as_secs_f32().min(0.5),
            None => 0.0,
        };
        self.samples + ((ahead + after.max(0.0)) * self.sr) as u64
    }

    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::On { layer, key, vel, at, after, roll } => {
                let due = self.due(at, after);
                self.queue(Pending { due, layer, key, vel, on: true, roll });
            }
            Cmd::Off { layer, key, at, after } => {
                // Never before its own note (a strum let go before its last strings sounded).
                let on = self.pending.iter().filter(|p| p.on && p.layer == layer && p.key == key).map(|p| p.due).max();
                let due = self.due(at, after).max(on.map_or(0, |d| d + STEP as u64));
                self.queue(Pending { due, layer, key, vel: 0.0, on: false, roll: 0.0 });
            }
            Cmd::Cut { layer, key, at } => {
                self.pending.retain(|p| !(p.on && p.layer == layer && p.key == key));
                let due = self.due(at, 0.0);
                self.queue(Pending { due, layer, key, vel: 0.0, on: false, roll: 0.0 });
            }
            Cmd::Synth { layer, synth } => {
                let tempo = self.tempo;
                let Some(lane) = self.lane(layer) else {
                    if let Some(s) = synth {
                        self.give_back(Event::Synth(s));
                    }
                    return;
                };
                lane.held.clear();
                lane.live = [false; 128];
                lane.rolls.clear();
                let old = std::mem::replace(&mut lane.synth, synth);
                if let Some(s) = lane.synth.as_deref_mut() {
                    s.set_tempo(tempo);
                }
                if let Some(s) = old {
                    self.give_back(Event::Synth(s));
                }
            }
            Cmd::Notes { layer, notes } => {
                let tick = self.tick;
                let Some(lane) = self.lane(layer) else {
                    self.give_back(Event::Notes(notes));
                    return;
                };
                // Notes that were held and are no longer there go up.
                let old = std::mem::replace(&mut lane.notes, notes);
                let keep = |k: u8, n: &[Note]| n.iter().any(|x| x.key == k && f64::from(x.start) <= tick && tick < f64::from(x.start + x.len));
                let mut i = 0;
                while i < lane.held.len() {
                    let k = lane.held[i].0;
                    if keep(k, &lane.notes) {
                        i += 1;
                    } else {
                        if let Some(s) = lane.synth.as_deref_mut().filter(|_| !lane.live[usize::from(k & 127)]) {
                            s.note_off(k);
                        }
                        lane.held.swap_remove(i);
                    }
                }
                self.give_back(Event::Notes(old));
            }
            Cmd::Mix { layer, gain, heard } => {
                if let Some(lane) = self.lane(layer) {
                    lane.gain = gain.clamp(0.0, 4.0);
                    if lane.heard && !heard {
                        lane.release_held();
                    }
                    lane.heard = heard;
                }
            }
            Cmd::Macros { layer, macros } => {
                if let Some(s) = self.lane(layer).and_then(|l| l.synth.as_deref_mut()) {
                    s.set_macros(&macros);
                }
            }
            Cmd::Sustain { layer, down } => {
                if let Some(s) = self.lane(layer).and_then(|l| l.synth.as_deref_mut()) {
                    s.sustain(down);
                }
            }
            Cmd::Tempo(bpm) => {
                self.tempo = bpm.clamp(20.0, 300.0);
                let t = self.tempo;
                for s in self.lanes.iter_mut().filter_map(|l| l.synth.as_deref_mut()) {
                    s.set_tempo(t);
                }
            }
            Cmd::Bars(n) => {
                self.bars = n.clamp(1, 64);
                let len = self.loop_ticks();
                if self.tick >= len {
                    self.tick %= len;
                    self.release_all_held();
                }
            }
            Cmd::Metronome(on) => {
                self.metronome = on;
                if on && !self.running {
                    self.running = true;
                    self.tick = 0.0;
                }
                if !on && !self.playing {
                    self.running = false;
                }
            }
            Cmd::Click(v) => self.volume = v.clamp(0.0, 1.0),
            Cmd::Play(on) => {
                self.release_all_held();
                if on {
                    self.playing = true;
                    self.running = true;
                    self.tick = 0.0;
                } else {
                    self.playing = false;
                    self.rec = None;
                    self.running = self.metronome;
                    self.tick = 0.0;
                }
            }
            Cmd::Record(layer) => match layer {
                Some(l) if usize::from(l) < MAX_LAYERS => {
                    self.rec = Some(l);
                    if !self.playing {
                        // A bar's count-in, then the loop plays from its start.
                        self.release_all_held();
                        self.playing = true;
                        self.running = true;
                        self.tick = -f64::from(BEATS * PPQ);
                    }
                }
                _ => self.rec = None,
            },
            Cmd::Panic => {
                self.pending.clear();
                for lane in &mut self.lanes {
                    lane.held.clear();
                    lane.live = [false; 128];
                    lane.rolls.clear();
                    if let Some(s) = lane.synth.as_deref_mut() {
                        s.kill();
                    }
                }
            }
        }
    }

    fn queue(&mut self, p: Pending) {
        if self.pending.len() < self.pending.capacity() {
            self.pending.push(p);
        }
    }

    fn release_all_held(&mut self) {
        for lane in &mut self.lanes {
            lane.release_held();
        }
    }

    /// The loop's tick a sample of this step sounds at, as the player heard it: the clock moved on by the time the key
    /// was pressed reached us, about two blocks and the device's own delay.
    fn heard_tick(&self, offset: usize) -> f64 {
        let back = 2 * self.frames + (0.005 * self.sr) as usize;
        self.tick + (offset as f64 - back as f64) * self.ticks_per_sample()
    }

    /// A live key now sounds: played, set rolling or stopped from rolling, and kept if its layer records.
    fn sound(&mut self, p: Pending, offset: usize) {
        let period = (60.0 / self.tempo / p.roll.max(0.01) * self.sr).max(1.0) as u64;
        let at = self.samples + offset as u64;
        if let Some(lane) = self.lanes.get_mut(usize::from(p.layer)) {
            lane.rolls.retain(|r| r.key != p.key);
            if p.on && p.roll > 0.0 && lane.rolls.len() < lane.rolls.capacity() {
                lane.rolls.push(Roll { key: p.key, vel: p.vel, next: at + period, period });
            }
        }
        self.key(p.layer, p.key, p.vel, p.on, offset);
    }

    /// A key of a layer goes down or up `offset` samples into this step (played: up, it goes on if the loop holds it),
    /// recorded if the layer records.
    fn key(&mut self, layer: u8, key: u8, vel: f32, on: bool, offset: usize) {
        let tick = self.heard_tick(offset);
        let recording = self.rec == Some(layer) && self.playing && tick > -f64::from(PPQ) / 4.0;
        let len = self.loop_ticks();
        let Some(lane) = self.lanes.get_mut(usize::from(layer)) else { return };
        lane.live[usize::from(key & 127)] = on;
        let looped = lane.holds(key);
        let Some(s) = lane.synth.as_deref_mut() else { return };
        if on {
            s.note_on(key, vel);
        } else if !looped {
            s.note_off(key);
        }
        if recording {
            let at = tick.max(0.0).rem_euclid(len);
            let _ = self.link.events.push(Event::Rec { layer, key, vel, tick: at, on });
        }
    }

    /// Plays the next `frames` frames into `l` and `r` (overwriting them).
    pub fn render_stereo(&mut self, l: &mut [f32], r: &mut [f32]) {
        let frames = l.len().min(r.len());
        let mut n = 0;
        while let Some(c) = self.link.cmds.pop() {
            self.command(c);
            n += 1;
            if n >= 512 {
                break;
            }
        }
        l[..frames].fill(0.0);
        r[..frames].fill(0.0);
        let tps = self.ticks_per_sample();
        let mut at = 0;
        while at < frames {
            let step = STEP.min(frames - at);
            let end = self.samples + step as u64;
            // Live keys due in this step, in order.
            let mut i = 0;
            while i < self.pending.len() {
                if self.pending[i].due < end {
                    let p = self.pending.swap_remove(i);
                    let offset = p.due.saturating_sub(self.samples) as usize;
                    self.sound(p, offset.min(step - 1));
                } else {
                    i += 1;
                }
            }
            self.rolls(end);
            if self.running {
                let len = self.loop_ticks();
                let t1 = self.tick + tps * step as f64;
                if t1 < len {
                    self.clock(self.tick, t1);
                    self.tick = t1;
                } else {
                    // The loop's end: what it holds goes up, and it starts over.
                    self.clock(self.tick, len);
                    for lane in &mut self.lanes {
                        lane.release_held();
                    }
                    if let Some(layer) = self.rec.filter(|_| self.playing) {
                        let _ = self.link.events.push(Event::Round { layer });
                    }
                    self.tick = t1 - len;
                    self.clock(0.0, self.tick);
                }
            }
            for lane in &mut self.lanes {
                let Some(s) = lane.synth.as_deref_mut() else { continue };
                if !s.active() {
                    continue;
                }
                lane.l[..step].fill(0.0);
                lane.r[..step].fill(0.0);
                s.render(&mut lane.l[..step], &mut lane.r[..step]);
                let g = if lane.heard { lane.gain } else { 0.0 };
                for k in 0..step {
                    l[at + k] += lane.l[k] * g;
                    r[at + k] += lane.r[k] * g;
                }
            }
            self.click.render(&mut l[at..at + step], &mut r[at..at + step]);
            self.samples = end;
            at += step;
        }
        // A gentle limiter keeps the sum under full scale.
        let mut peak = 0.0f32;
        let release = 1.0 - 1.0 / (0.25 * self.sr);
        for k in 0..frames {
            let m = l[k].abs().max(r[k].abs());
            let want = if m * self.limit > 0.95 { 0.95 / m } else { 1.0 };
            self.limit = if want < self.limit { want } else { 1.0 - (1.0 - self.limit) * release };
            l[k] *= self.limit;
            r[k] *= self.limit;
            peak = peak.max(m * self.limit);
        }
        let old = f32::from_bits(self.link.peak.load(Ordering::Relaxed));
        if peak > old {
            self.link.peak.store(peak.to_bits(), Ordering::Relaxed);
        }
        self.frames = frames.max(1);
        self.publish();
    }

    /// Plays a block of the device: `width` channels interleaved, the jam on the first pair.
    pub fn render(&mut self, out: &mut [f32], width: usize) {
        let width = width.max(2);
        let frames = (out.len() / width).min(MAX_FRAMES);
        let mut l = std::mem::take(&mut self.l);
        let mut r = std::mem::take(&mut self.r);
        // A block that starts now: keys pressed since the last one land at their places in this one.
        let now = Instant::now();
        self.render_stereo(&mut l[..frames], &mut r[..frames]);
        self.last = Some((now, self.samples - frames as u64));
        for (k, f) in out.chunks_exact_mut(width).enumerate().take(frames) {
            f[0] = l[k];
            f[1] = r[k];
            f[2..].fill(0.0);
        }
        self.l = l;
        self.r = r;
    }

    /// Repeats the rolling keys due before sample `end`: up and down again, softer, recorded as notes of their own.
    fn rolls(&mut self, end: u64) {
        for li in 0..self.lanes.len() {
            let mut j = 0;
            while j < self.lanes[li].rolls.len() {
                let roll = self.lanes[li].rolls[j];
                if roll.next >= end {
                    j += 1;
                    continue;
                }
                self.lanes[li].rolls[j].next += roll.period;
                let offset = roll.next.saturating_sub(self.samples) as usize;
                self.key(li as u8, roll.key, 0.0, false, offset);
                self.key(li as u8, roll.key, (roll.vel * 0.92).max(0.05), true, offset);
            }
        }
    }

    /// What happens on the clock from tick `t0` up to `t1` (within one pass of the loop or the count-in).
    fn clock(&mut self, t0: f64, t1: f64) {
        let beat = f64::from(PPQ);
        // The metronome (and always the count-in).
        let first = (t0 / beat).ceil();
        let mut b = first;
        while b * beat < t1 {
            let counting = b * beat < 0.0;
            if self.metronome || counting {
                let accent = (b as i64).rem_euclid(i64::from(BEATS)) == 0;
                self.click.hit(accent, self.volume, self.sr);
            }
            b += 1.0;
        }
        if !self.playing || t1 <= 0.0 {
            return;
        }
        let (t0, t1) = (t0.max(0.0), t1);
        for lane in &mut self.lanes {
            let Some(s) = lane.synth.as_deref_mut() else { continue };
            // Keys held to their end (one the player holds goes on).
            let mut i = 0;
            while i < lane.held.len() {
                if lane.held[i].1 <= t1 {
                    let k = lane.held[i].0;
                    if !lane.live[usize::from(k & 127)] {
                        s.note_off(k);
                    }
                    lane.held.swap_remove(i);
                } else {
                    i += 1;
                }
            }
            if !lane.heard {
                continue;
            }
            // Notes starting now (the list is sorted by start); a key the player holds is not struck again.
            let from = lane.notes.partition_point(|n| f64::from(n.start) < t0);
            for n in lane.notes[from..].iter().take_while(|n| f64::from(n.start) < t1) {
                if !lane.live[usize::from(n.key & 127)] {
                    s.note_on(n.key, n.vel);
                }
                if lane.held.len() < lane.held.capacity() {
                    lane.held.push((n.key, f64::from(n.start + n.len.max(1))));
                }
            }
        }
    }

    fn publish(&self) {
        let mut state = 0;
        if self.running {
            state |= RUNNING;
        }
        if self.playing {
            state |= PLAYING;
        }
        if self.rec.is_some() {
            state |= RECORDING;
        }
        if self.tick < 0.0 {
            state |= COUNTING;
        }
        self.link.state.store(state, Ordering::Relaxed);
        self.link.tick.store(self.tick.to_bits(), Ordering::Relaxed);
        self.link.blocks.fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    fn synth(id: &str) -> Box<Synth> {
        let p = catalog::preset(catalog::find(id).unwrap());
        Box::new(Synth::new(&p.tuned(), 48_000.0, 120.0))
    }

    fn run(a: &mut Audio, secs: f32) -> f32 {
        let n = (secs * 48_000.0) as usize;
        let mut peak = 0.0f32;
        let (mut l, mut r) = (vec![0.0; 480], vec![0.0; 480]);
        for _ in 0..n / 480 {
            a.render_stereo(&mut l, &mut r);
            peak = peak.max(l.iter().fold(0.0, |m, v| m.max(v.abs())));
        }
        peak
    }

    fn events(link: &Link) -> Vec<(u8, f64, bool)> {
        let mut v = Vec::new();
        while let Some(e) = link.event() {
            if let Event::Rec { key, tick, on, .. } = e {
                v.push((key, tick, on));
            }
        }
        v
    }

    #[test]
    fn a_live_key_sounds_at_once() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("piano-grand")) }).ok();
        link.send(Cmd::On { layer: 0, key: 60, vel: 0.8, at: Instant::now(), after: 0.0, roll: 0.0 }).ok();
        assert!(run(&mut a, 0.2) > 0.01);
    }

    #[test]
    fn the_metronome_clicks_on_the_beat() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Tempo(120.0)).ok();
        link.send(Cmd::Metronome(true)).ok();
        assert!(run(&mut a, 0.1) > 0.05, "the first beat clicks");
        assert!(link.running() && !link.playing());
        // Half a second a beat at 120: after a second, two beats on.
        run(&mut a, 0.9);
        assert!((link.tick() - 2.0 * f64::from(PPQ)).abs() < 5.0, "{}", link.tick());
    }

    #[test]
    fn recording_counts_in_then_keeps_what_is_played() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Tempo(120.0)).ok();
        link.send(Cmd::Synth { layer: 1, synth: Some(synth("bass-finger")) }).ok();
        link.send(Cmd::Record(Some(1))).ok();
        run(&mut a, 0.01);
        assert!(link.counting() && link.recording());
        // The count-in is a bar: two seconds at 120.
        run(&mut a, 2.2);
        assert!(!link.counting() && link.tick() > 0.0);
        link.send(Cmd::On { layer: 1, key: 40, vel: 0.8, at: Instant::now(), after: 0.0, roll: 0.0 }).ok();
        run(&mut a, 0.5);
        link.send(Cmd::Off { layer: 1, key: 40, at: Instant::now(), after: 0.0 }).ok();
        run(&mut a, 0.1);
        let ev = events(&link);
        assert_eq!(ev.len(), 2, "{ev:?}");
        assert!(ev[0].2 && !ev[1].2);
        // Played about 0.2 s (≈ 38 ticks) into the loop; a beat is 96 ticks.
        assert!(ev[0].1 < 60.0, "{ev:?}");
        assert!(ev[1].1 > ev[0].1 + 60.0, "{ev:?}");
    }

    #[test]
    fn the_loop_plays_its_notes_and_goes_round() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Tempo(120.0)).ok();
        link.send(Cmd::Bars(1)).ok();
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("kit-rock")) }).ok();
        let notes = vec![Note { start: 0, len: 24, key: 36, vel: 0.9 }, Note { start: 192, len: 24, key: 38, vel: 0.9 }];
        link.send(Cmd::Notes { layer: 0, notes: Box::new(notes) }).ok();
        link.send(Cmd::Play(true)).ok();
        assert!(run(&mut a, 0.3) > 0.05, "the kick plays at the start");
        // A bar is two seconds: after 2.5 the loop has gone round.
        run(&mut a, 2.2);
        assert!(link.tick() < f64::from(2 * PPQ), "{}", link.tick());
        link.send(Cmd::Play(false)).ok();
        run(&mut a, 0.05);
        assert!(!link.playing() && !link.running());
    }

    #[test]
    fn a_held_key_rolls() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Tempo(120.0)).ok();
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("kit-rock")) }).ok();
        link.send(Cmd::Record(Some(0))).ok();
        run(&mut a, 2.05);
        // Four a beat at 120 bpm: eight a second.
        link.send(Cmd::On { layer: 0, key: 38, vel: 0.8, at: Instant::now(), after: 0.0, roll: 4.0 }).ok();
        run(&mut a, 0.5);
        link.send(Cmd::Off { layer: 0, key: 38, at: Instant::now(), after: 0.0 }).ok();
        run(&mut a, 0.05);
        let ons = events(&link).iter().filter(|e| e.2).count();
        assert!((4..=6).contains(&ons), "{ons}");
    }

    #[test]
    fn the_loop_and_the_player_hold_a_key_together() {
        // The loop holds C for a second; the player plays C over it and lets go early: the loop's C goes on. Then the
        // player holds C past the end of a short loop note: the player's C goes on.
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Tempo(120.0)).ok();
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("organ-soft")) }).ok();
        link.send(Cmd::Notes { layer: 0, notes: Box::new(vec![Note { start: 0, len: 192, key: 60, vel: 0.8 }]) }).ok();
        link.send(Cmd::Play(true)).ok();
        run(&mut a, 0.1);
        link.send(Cmd::On { layer: 0, key: 60, vel: 0.8, at: Instant::now(), after: 0.0, roll: 0.0 }).ok();
        run(&mut a, 0.1);
        link.send(Cmd::Off { layer: 0, key: 60, at: Instant::now(), after: 0.0 }).ok();
        run(&mut a, 0.3);
        assert!(run(&mut a, 0.1) > 0.02, "the loop's note still sounds");
        link.send(Cmd::Play(false)).ok();
        link.send(Cmd::Notes { layer: 0, notes: Box::new(vec![Note { start: 0, len: 24, key: 60, vel: 0.8 }]) }).ok();
        run(&mut a, 0.5);
        link.send(Cmd::Play(true)).ok();
        link.send(Cmd::On { layer: 0, key: 60, vel: 0.8, at: Instant::now(), after: 0.0, roll: 0.0 }).ok();
        run(&mut a, 0.6);
        assert!(run(&mut a, 0.1) > 0.02, "the player's note still sounds after the loop's has ended");
    }

    #[test]
    fn cut_drops_what_was_still_to_come() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Tempo(120.0)).ok();
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("piano-grand")) }).ok();
        link.send(Cmd::Record(Some(0))).ok();
        run(&mut a, 2.05);
        let now = Instant::now();
        link.send(Cmd::On { layer: 0, key: 60, vel: 0.8, at: now, after: 0.0, roll: 1.0 }).ok();
        link.send(Cmd::On { layer: 0, key: 64, vel: 0.8, at: now, after: 0.25, roll: 1.0 }).ok();
        run(&mut a, 0.1);
        link.send(Cmd::Cut { layer: 0, key: 60, at: Instant::now() }).ok();
        link.send(Cmd::Cut { layer: 0, key: 64, at: Instant::now() }).ok();
        run(&mut a, 1.0);
        let ev = events(&link);
        assert_eq!(ev.iter().filter(|e| e.2).map(|e| e.0).collect::<Vec<_>>(), vec![60], "{ev:?}");
    }

    #[test]
    fn replaced_things_come_back_to_be_freed() {
        let link = Link::new();
        let mut a = Audio::new(link.clone(), 48_000.0);
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("flute")) }).ok();
        link.send(Cmd::Synth { layer: 0, synth: Some(synth("flute")) }).ok();
        link.send(Cmd::Notes { layer: 0, notes: Box::new(vec![]) }).ok();
        run(&mut a, 0.01);
        let mut back = 0;
        while let Some(e) = link.event() {
            if matches!(e, Event::Synth(_) | Event::Notes(_)) {
                back += 1;
            }
        }
        assert_eq!(back, 2);
    }
}
