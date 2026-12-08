// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A jam as the window keeps it: its layers and what they recorded, the key, the scale and the octave, and what each
//! key of the computer keyboard plays. It turns key presses into [`Cmd`]s for the sound and what the sound recorded
//! into notes, snapped to the beat, made a little human, with breaths before a wind player's phrases.
//!
//! The number row plays chords; with a layer's chord keys on, so do the letter rows. A chord is played at once,
//! strummed, or as an arpeggio that goes round while the key is held. A layer can drone on the key's root under what it
//! plays (bagpipes always start with their drones).

use std::time::Instant;

use crate::catalog::{self, Chords, Preset};
use crate::dsp::core::{db, Rng};
use crate::dsp::{Macros, Synth, BREATH_KEY};
use crate::jam::{Cmd, Event, Note, BEATS, MAX_LAYERS, PPQ};
use crate::music::{self, ChordKind, Place, Row, Scale};
use crate::styles::Style;

/// How a chord key plays its chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordPlay {
    /// Every note at once.
    Together,
    /// Low to high, quickly, as a hand strums (a chord played again soon after: high to low).
    Strum,
    /// One note after another, low to high and round again while the key is held: eighth notes or sixteenths.
    Arp8,
    Arp16,
}

impl ChordPlay {
    pub const ALL: [ChordPlay; 4] = [ChordPlay::Together, ChordPlay::Strum, ChordPlay::Arp8, ChordPlay::Arp16];

    pub fn name(self) -> &'static str {
        match self {
            ChordPlay::Together => "Together",
            ChordPlay::Strum => "Strum",
            ChordPlay::Arp8 => "Arpeggio 1/8",
            ChordPlay::Arp16 => "Arpeggio 1/16",
        }
    }

    /// What it does, for a tooltip.
    pub fn hint(self) -> &'static str {
        match self {
            ChordPlay::Together => "every note of the chord at once, like a hand on a piano",
            ChordPlay::Strum => "the notes quickly one after another, low to high, as a guitarist strums; play a chord again quickly to strum back up",
            ChordPlay::Arp8 => "the notes one after another in eighth notes, round and round while you hold the key, in time with the tempo",
            ChordPlay::Arp16 => "the notes one after another in sixteenth notes, round and round while you hold the key, in time with the tempo",
        }
    }

    /// Notes a beat of an arpeggio (0: it is no arpeggio).
    pub fn rate(self) -> f32 {
        match self {
            ChordPlay::Arp8 => 2.0,
            ChordPlay::Arp16 => 4.0,
            _ => 0.0,
        }
    }

    /// How a preset's chords are played unless the player picks otherwise: strummed on strings, else at once.
    pub fn natural(p: &Preset) -> ChordPlay {
        if matches!(p.chords, Chords::Strum | Chords::Power) { ChordPlay::Strum } else { ChordPlay::Together }
    }
}

/// What recorded notes are pulled onto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snap {
    Off,
    Quarter,
    Eighth,
    Sixteenth,
    EighthTriplet,
    SixteenthTriplet,
}

impl Snap {
    pub const ALL: [Snap; 6] = [Snap::Off, Snap::Quarter, Snap::Eighth, Snap::Sixteenth, Snap::EighthTriplet, Snap::SixteenthTriplet];

    pub fn name(self) -> &'static str {
        match self {
            Snap::Off => "Off",
            Snap::Quarter => "1/4",
            Snap::Eighth => "1/8",
            Snap::Sixteenth => "1/16",
            Snap::EighthTriplet => "1/8 T",
            Snap::SixteenthTriplet => "1/16 T",
        }
    }

    /// The grid in ticks (0: off).
    pub fn ticks(self) -> u32 {
        match self {
            Snap::Off => 0,
            Snap::Quarter => PPQ,
            Snap::Eighth => PPQ / 2,
            Snap::Sixteenth => PPQ / 4,
            Snap::EighthTriplet => PPQ / 3,
            Snap::SixteenthTriplet => PPQ / 6,
        }
    }

    fn swings(self) -> bool {
        matches!(self, Snap::Eighth | Snap::Sixteenth)
    }
}

/// One layer of the jam: an instrument and what it recorded.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The sound's place in the device's layers (it keeps it while other layers come and go).
    pub slot: u8,
    pub preset: usize,
    /// Tone, space, echo and drive (breath and the human touch are the jam's).
    pub macros: Macros,
    pub notes: Vec<Note>,
    /// Level in dB.
    pub volume: f32,
    pub mute: bool,
    pub solo: bool,
    /// The octave the home row starts in.
    pub octave: i8,
    pub tuning: &'static str,
    /// Held keys repeat this many times a beat (0: they don't).
    pub roll: u8,
    /// The letter rows play chords too, as the number row does (on an instrument that plays chords).
    pub chord_keys: bool,
    /// The chords the chord keys play, and how.
    pub chord: ChordKind,
    pub play: ChordPlay,
    /// A drone on the key's root sounds with what the layer plays (on an instrument that plays more than one note).
    pub drone: bool,
    /// The notes as they were before each take, for undo.
    pub undo: Vec<Vec<Note>>,
}

impl Layer {
    fn new(slot: u8, preset: usize) -> Layer {
        let p = catalog::preset(preset);
        Layer {
            slot,
            preset,
            macros: Macros::NEUTRAL,
            notes: Vec::new(),
            volume: 0.0,
            mute: false,
            solo: false,
            octave: p.octave,
            tuning: p.tuning,
            roll: 0,
            chord_keys: false,
            chord: if p.chords == Chords::Power { ChordKind::Power } else { ChordKind::Triad },
            play: ChordPlay::natural(p),
            drone: p.drone,
            undo: Vec::new(),
        }
    }

    pub fn preset(&self) -> &'static Preset {
        catalog::preset(self.preset)
    }

    /// Its instrument plays chords (not drums, not one note at a time).
    pub fn plays_chords(&self) -> bool {
        let p = self.preset();
        !p.is_drums() && p.chords != Chords::Root
    }

    /// Its instrument can drone under what it plays (it plays more than one note at a time).
    pub fn can_drone(&self) -> bool {
        let p = self.preset();
        !p.is_drums() && p.sound.poly > 1
    }

    /// The notes that sound (the breaths left out).
    pub fn played(&self) -> usize {
        self.notes.iter().filter(|n| n.key != BREATH_KEY).count()
    }
}

/// A key of the computer keyboard held down, and what it sounds.
#[derive(Clone, Debug)]
struct Held {
    row: Row,
    index: usize,
    slot: u8,
    keys: Vec<u8>,
    /// It plays an arpeggio: let go, the notes still to come are dropped.
    arp: bool,
}

/// A recorded key that has gone down and not yet up.
#[derive(Clone, Copy, Debug)]
struct Open {
    slot: u8,
    key: u8,
    tick: f64,
    vel: f32,
}

/// Velocity of a key, and of one played with Shift.
const SOFT: f32 = 0.72;
const ACCENT: f32 = 1.0;
/// Seconds between a strum's strings.
const STRUM: f32 = 0.016;
/// A pause this long (seconds) before a note starts a new phrase: a wind player breathes in before it.
const PHRASE_GAP: f64 = 0.45;
/// How far ahead of the phrase the breath starts, and how long it lasts (seconds).
const BREATH_LEAD: f64 = 0.32;
const BREATH_LEN: f64 = 0.25;
/// Velocity of a drone, under the playing.
const DRONE_VEL: f32 = 0.6;

pub struct Session {
    pub layers: Vec<Layer>,
    /// The layer the keys play.
    pub current: usize,
    pub scale: &'static Scale,
    /// The key's root, 0 = C.
    pub root: u8,
    pub tempo: f32,
    /// The loop's length in bars.
    pub bars: u32,
    pub metronome: bool,
    /// The metronome's level, 0..1.
    pub click: f32,
    pub snap: Snap,
    /// Off-beats pushed late, 0..0.5.
    pub swing: f32,
    /// The human touch, 0..1: timing, velocity and pitch a little off.
    pub human: f32,
    /// Wind players breathe.
    pub breath: bool,
    /// The style the jam was set up from.
    pub style: Option<&'static str>,
    held: Vec<Held>,
    /// The drones sounding: a layer (slot) and its keys.
    drones: Vec<(u8, Vec<u8>)>,
    open: Vec<Open>,
    /// The layer (slot) a take is going into, and whether it has saved its undo yet.
    take: Option<(u8, bool)>,
    /// The last strum: its key, when and whether it went down (strums alternate down and up).
    strum: Option<(usize, Instant, bool)>,
    rng: Rng,
}

impl Default for Session {
    fn default() -> Self {
        Session::new()
    }
}

impl Session {
    /// A jam with one layer: a piano in C major.
    pub fn new() -> Session {
        let piano = catalog::find("piano-grand").unwrap_or(0);
        Session {
            layers: vec![Layer::new(0, piano)],
            current: 0,
            scale: music::scale("major"),
            root: 0,
            tempo: 100.0,
            bars: 4,
            metronome: false,
            click: 0.5,
            snap: Snap::Sixteenth,
            swing: 0.0,
            human: 0.4,
            breath: true,
            style: None,
            held: Vec::new(),
            drones: Vec::new(),
            open: Vec::new(),
            take: None,
            strum: None,
            rng: Rng::new(0x5EED),
        }
    }

    pub fn layer(&self) -> &Layer {
        &self.layers[self.current.min(self.layers.len() - 1)]
    }

    pub fn layer_mut(&mut self) -> &mut Layer {
        let i = self.current.min(self.layers.len() - 1);
        &mut self.layers[i]
    }

    fn by_slot(&self, slot: u8) -> Option<usize> {
        self.layers.iter().position(|l| l.slot == slot)
    }

    /// The loop's length in ticks.
    pub fn loop_ticks(&self) -> u32 {
        self.bars.max(1) * BEATS * PPQ
    }

    pub fn secs_to_ticks(&self, secs: f64) -> f64 {
        secs * f64::from(self.tempo) / 60.0 * f64::from(PPQ)
    }

    /// Where the keys of layer `i` sit.
    pub fn place(&self, i: usize) -> Place {
        let l = &self.layers[i.min(self.layers.len() - 1)];
        Place { scale: self.scale, root: self.root, octave: l.octave.clamp(0, 9) as u8 }
    }

    // Layers.

    /// Adds a layer playing `preset` and makes it the current one; `None` when the jam is full.
    pub fn add_layer(&mut self, preset: usize) -> Option<usize> {
        if self.layers.len() >= MAX_LAYERS {
            return None;
        }
        let slot = (0..MAX_LAYERS as u8).find(|s| self.layers.iter().all(|l| l.slot != *s))?;
        self.layers.push(Layer::new(slot, preset));
        self.current = self.layers.len() - 1;
        Some(self.current)
    }

    /// Removes layer `i` (a jam keeps one); the commands that silence it.
    pub fn remove_layer(&mut self, i: usize) -> Vec<Cmd> {
        if self.layers.len() <= 1 || i >= self.layers.len() {
            return Vec::new();
        }
        let l = self.layers.remove(i);
        self.held.retain(|h| h.slot != l.slot);
        self.drones.retain(|d| d.0 != l.slot);
        self.open.retain(|o| o.slot != l.slot);
        self.current = self.current.min(self.layers.len() - 1);
        vec![Cmd::Synth { layer: l.slot, synth: None }, Cmd::Notes { layer: l.slot, notes: Box::new(Vec::new()) }]
    }

    /// Layer `i` plays `preset` from now (a new instrument starts in its own octave and tuning, plays its chords its
    /// own way, and drones if it is one that does). Its drone, if one sounded, stopped with the instrument it had.
    pub fn set_preset(&mut self, i: usize, preset: usize) {
        let Some(l) = self.layers.get_mut(i) else { return };
        let (old, new) = (catalog::preset(l.preset), catalog::preset(preset));
        if old.instrument != new.instrument {
            l.octave = new.octave;
            l.tuning = new.tuning;
            if new.is_drums() != old.is_drums() {
                l.roll = 0;
            }
            l.play = ChordPlay::natural(new);
            if new.chords == Chords::Power {
                l.chord = ChordKind::Power;
            } else if old.chords == Chords::Power && l.chord == ChordKind::Power {
                l.chord = ChordKind::Triad;
            }
            l.drone = new.drone;
        }
        l.preset = preset;
        let slot = l.slot;
        self.drones.retain(|d| d.0 != slot);
    }

    /// The macros layer `i` plays with.
    pub fn macros(&self, i: usize) -> Macros {
        let l = &self.layers[i];
        Macros { breath: if self.breath { 0.5 } else { 0.0 }, human: self.human, ..l.macros }
    }

    /// Layer `i`'s instrument, made at `sr` Hz (allocates).
    pub fn synth(&self, i: usize, sr: f32) -> Box<Synth> {
        let l = &self.layers[i];
        let mut s = Box::new(Synth::new(&l.preset().tuned(), sr, self.tempo));
        s.seed(0x1A2B_3C4D ^ (u32::from(l.slot) << 20) ^ l.preset as u32);
        s.set_macros(&self.macros(i));
        s
    }

    /// Layer `i` is heard: not muted, and soloed if any layer is.
    pub fn heard(&self, i: usize) -> bool {
        let soloing = self.layers.iter().any(|l| l.solo);
        let l = &self.layers[i];
        !l.mute && (!soloing || l.solo)
    }

    /// Everything the sound needs to know about layer `i` but its instrument.
    pub fn layer_cmds(&self, i: usize) -> Vec<Cmd> {
        let l = &self.layers[i];
        vec![
            Cmd::Mix { layer: l.slot, gain: db(l.volume), heard: self.heard(i) },
            Cmd::Macros { layer: l.slot, macros: self.macros(i) },
            Cmd::Notes { layer: l.slot, notes: Box::new(l.notes.clone()) },
        ]
    }

    /// The levels of every layer (after a mute or a solo changed).
    pub fn mix_cmds(&self) -> Vec<Cmd> {
        (0..self.layers.len()).map(|i| Cmd::Mix { layer: self.layers[i].slot, gain: db(self.layers[i].volume), heard: self.heard(i) }).collect()
    }

    /// The jam's own settings.
    pub fn global_cmds(&self) -> Vec<Cmd> {
        vec![Cmd::Tempo(self.tempo), Cmd::Bars(self.bars), Cmd::Metronome(self.metronome), Cmd::Click(self.click * 0.6)]
    }

    /// Sets the jam up from a style: its tempo, key and scale, and its band (the layers it had go).
    pub fn apply_style(&mut self, s: &'static Style) -> Vec<Cmd> {
        let mut cmds: Vec<Cmd> = Vec::new();
        for l in &self.layers {
            cmds.push(Cmd::Synth { layer: l.slot, synth: None });
            cmds.push(Cmd::Notes { layer: l.slot, notes: Box::new(Vec::new()) });
        }
        self.layers.clear();
        self.held.clear();
        self.drones.clear();
        self.open.clear();
        for (k, part) in s.parts.iter().take(MAX_LAYERS).enumerate() {
            let preset = catalog::find(part.preset).unwrap_or(0);
            let mut l = Layer::new(k as u8, preset);
            l.octave = (l.octave + part.octave).clamp(1, 8);
            l.roll = part.roll;
            if let Some(kind) = part.chord {
                l.chord = kind;
            }
            self.layers.push(l);
        }
        if self.layers.is_empty() {
            self.layers.push(Layer::new(0, 0));
        }
        self.current = 0;
        self.tempo = s.tempo;
        self.scale = music::scale(s.scale);
        self.root = s.root % 12;
        self.swing = s.swing;
        self.style = Some(s.id);
        cmds.extend(self.global_cmds());
        cmds
    }

    // Keys.

    /// Whether a row plays chords on layer `i`: the number row always, the letter rows with the layer's chord keys on
    /// (never on drums or an instrument that plays one note at a time).
    pub fn chordal(&self, i: usize, row: Row) -> bool {
        let l = &self.layers[i.min(self.layers.len() - 1)];
        l.plays_chords() && (row == Row::Number || l.chord_keys)
    }

    /// What a key of the keyboard plays on layer `i`: its notes, low to high (strummed strings in string order).
    pub fn keys_of(&self, i: usize, row: Row, index: usize) -> Vec<u8> {
        let l = &self.layers[i.min(self.layers.len() - 1)];
        let p = l.preset();
        if p.is_drums() {
            return music::drum_key(row, index).into_iter().collect();
        }
        let place = self.place(i);
        if !self.chordal(i, row) {
            if row == Row::Number {
                // An instrument that plays one note at a time: the chord's root, an octave up.
                return place.chord(index).first().map(|&r| r.saturating_add(12)).into_iter().collect();
            }
            return place.note(row, index).into_iter().collect();
        }
        let Some((root, shape, low)) = place.chord_key(row, index, l.chord) else { return Vec::new() };
        if !matches!(p.chords, Chords::Strum | Chords::Power) {
            return music::smooth(root, &shape, low);
        }
        // On strings: fingered in the tuning as a guitarist would (the row above an octave up, the row below down).
        let t = music::tuning(l.tuning);
        let shift = match row {
            Row::Top => 12,
            Row::Bottom => -12,
            _ => 0,
        };
        let notes: Vec<i32> = if l.chord == ChordKind::Power {
            // On the low strings: the root within an octave of the lowest one, its fifth and octave.
            let lowest = i32::from(t.strings.iter().copied().min().unwrap_or(40));
            let r = lowest + (root - lowest).rem_euclid(12);
            shape.iter().map(|s| r + s).collect()
        } else {
            let chord: Vec<u8> = shape.iter().filter_map(|&s| music::key(root + s)).collect();
            music::voicing(&chord, t).into_iter().map(i32::from).collect()
        };
        notes.into_iter().filter_map(|k| music::key(k + shift)).collect()
    }

    /// What a key's cap says on layer `i`: the note, the chord or the drum.
    pub fn label(&self, i: usize, row: Row, index: usize) -> String {
        let l = &self.layers[i.min(self.layers.len() - 1)];
        let keys = self.keys_of(i, row, index);
        let Some(&first) = keys.first() else { return String::new() };
        if let Some(kit) = l.preset().sound.kit() {
            return kit.piece(first).map_or_else(String::new, |p| p.name.to_string());
        }
        if self.chordal(i, row) {
            return music::chord_name(&keys);
        }
        music::key_name(first)
    }

    /// A key goes down: the notes it plays on the current layer (Shift: accented, and a strum goes up), and the layer's
    /// drone if it drones and is not yet.
    pub fn press(&mut self, row: Row, index: usize, accent: bool, at: Instant) -> Vec<Cmd> {
        if self.held.iter().any(|h| h.row == row && h.index == index) {
            return Vec::new();
        }
        let i = self.current.min(self.layers.len() - 1);
        let keys = self.keys_of(i, row, index);
        if keys.is_empty() {
            return Vec::new();
        }
        let mut cmds = if self.layers[i].drone { self.start_drone(i, at) } else { Vec::new() };
        let l = &self.layers[i];
        let (slot, roll) = (l.slot, l.roll);
        let play = if self.chordal(i, row) { l.play } else { ChordPlay::Together };
        let power = l.chord == ChordKind::Power;
        let vel = if accent { ACCENT } else { SOFT };
        let n = keys.len();
        match play {
            ChordPlay::Strum => {
                // A chord played again soon after strums the other way, as a player's hand goes down and up.
                let down = match self.strum {
                    Some((k, when, was_down)) if k == index && at.saturating_duration_since(when).as_secs_f32() < 0.6 => !was_down,
                    _ => true,
                };
                self.strum = Some((index, at, down));
                let gap = if power { STRUM * 0.5 } else if down { STRUM } else { STRUM * 0.75 };
                for (k, &key) in keys.iter().enumerate() {
                    let order = if down { k } else { n - 1 - k };
                    let v = if down { vel } else { vel * 0.85 };
                    cmds.push(Cmd::On { layer: slot, key, vel: v, at, after: order as f32 * gap, roll: 0.0 });
                }
            }
            ChordPlay::Arp8 | ChordPlay::Arp16 => {
                // Each note on its step, and again every time round: the whole chord takes `n` steps.
                let rate = play.rate();
                let step = 60.0 / self.tempo.max(20.0) / rate;
                for (k, &key) in keys.iter().enumerate() {
                    let v = if k == 0 { vel } else { vel * 0.88 };
                    cmds.push(Cmd::On { layer: slot, key, vel: v, at, after: k as f32 * step, roll: rate / n as f32 });
                }
            }
            ChordPlay::Together => {
                for &key in &keys {
                    cmds.push(Cmd::On { layer: slot, key, vel, at, after: 0.0, roll: f32::from(roll) });
                }
            }
        }
        let arp = play.rate() > 0.0;
        self.held.push(Held { row, index, slot, keys, arp });
        cmds
    }

    /// A key of layer `slot` that a key still held or the drone holds down.
    fn held_elsewhere(&self, slot: u8, key: u8) -> bool {
        self.held.iter().any(|h| h.slot == slot && h.keys.contains(&key)) || self.drones.iter().any(|d| d.0 == slot && d.1.contains(&key))
    }

    /// A key goes up: its notes stop (those another key or the drone still holds go on; an arpeggio's notes still to
    /// come are dropped).
    pub fn release(&mut self, row: Row, index: usize, at: Instant) -> Vec<Cmd> {
        let Some(k) = self.held.iter().position(|h| h.row == row && h.index == index) else { return Vec::new() };
        let h = self.held.remove(k);
        h.keys
            .iter()
            .filter(|&&key| !self.held_elsewhere(h.slot, key))
            .map(|&key| if h.arp { Cmd::Cut { layer: h.slot, key, at } } else { Cmd::Off { layer: h.slot, key, at, after: 0.0 } })
            .collect()
    }

    /// Every key up and every drone stopped (the window lost the keyboard, Esc).
    pub fn release_all(&mut self, at: Instant) -> Vec<Cmd> {
        let held = std::mem::take(&mut self.held);
        let drones = std::mem::take(&mut self.drones);
        let mut cmds: Vec<Cmd> = held.iter().flat_map(|h| h.keys.iter().map(move |&key| Cmd::Cut { layer: h.slot, key, at })).collect();
        cmds.extend(drones.iter().flat_map(|(slot, keys)| keys.iter().map(move |&key| Cmd::Off { layer: *slot, key, at, after: 0.0 })));
        cmds
    }

    // Drones.

    /// The keys of layer `i`'s drone: the key's root an octave and two octaves under where its home row starts (as a
    /// bagpipe's drones sit under its chanter).
    pub fn drone_keys(&self, i: usize) -> Vec<u8> {
        let b = self.place(i).base();
        [b - 24, b - 12].into_iter().filter_map(music::key).collect()
    }

    /// Layer `i`'s drone sounds.
    pub fn droning(&self, i: usize) -> bool {
        self.layers.get(i).is_some_and(|l| self.drones.iter().any(|d| d.0 == l.slot))
    }

    /// Starts layer `i`'s drone (if it can drone and is not droning yet).
    fn start_drone(&mut self, i: usize, at: Instant) -> Vec<Cmd> {
        if !self.layers[i].can_drone() || self.droning(i) {
            return Vec::new();
        }
        let keys = self.drone_keys(i);
        let slot = self.layers[i].slot;
        let cmds = keys.iter().map(|&key| Cmd::On { layer: slot, key, vel: DRONE_VEL, at, after: 0.0, roll: 0.0 }).collect();
        self.drones.push((slot, keys));
        cmds
    }

    /// Stops layer `slot`'s drone (a key held that plays one of its notes goes on).
    fn stop_drone(&mut self, slot: u8, at: Instant) -> Vec<Cmd> {
        let Some(k) = self.drones.iter().position(|d| d.0 == slot) else { return Vec::new() };
        let (_, keys) = self.drones.remove(k);
        keys.iter().filter(|&&key| !self.held_elsewhere(slot, key)).map(|&key| Cmd::Off { layer: slot, key, at, after: 0.0 }).collect()
    }

    /// The current layer's Drone switch: on starts the drone now, off stops it.
    pub fn toggle_drone(&mut self, at: Instant) -> Vec<Cmd> {
        let i = self.current.min(self.layers.len() - 1);
        let l = &mut self.layers[i];
        l.drone = !l.drone;
        if l.drone {
            self.start_drone(i, at)
        } else {
            let slot = l.slot;
            self.stop_drone(slot, at)
        }
    }

    /// The drones sounding move to the key's root as it is now (the key or a layer's octave changed).
    pub fn redrone(&mut self, at: Instant) -> Vec<Cmd> {
        let mut cmds = Vec::new();
        for i in 0..self.layers.len() {
            if self.droning(i) && self.drone_keys(i) != self.drones.iter().find(|d| d.0 == self.layers[i].slot).map(|d| d.1.clone()).unwrap_or_default() {
                cmds.extend(self.stop_drone(self.layers[i].slot, at));
                cmds.extend(self.start_drone(i, at));
            }
        }
        cmds
    }

    /// A take on layer `slot` begins at `tick` with the drone sounding: the drone's notes are recorded from there, as
    /// if their keys went down then.
    pub fn record_drone(&mut self, slot: u8, tick: f64) {
        let Some(keys) = self.drones.iter().find(|d| d.0 == slot).map(|d| d.1.clone()) else { return };
        for key in keys {
            self.open.retain(|o| !(o.slot == slot && o.key == key));
            self.open.push(Open { slot, key, tick: tick.max(0.0), vel: DRONE_VEL });
        }
    }

    /// The keys held down now, by row and place.
    pub fn held_keys(&self) -> impl Iterator<Item = (Row, usize)> + '_ {
        self.held.iter().map(|h| (h.row, h.index))
    }

    // Recording.

    /// Takes in what the sound sent: the notes the recording layer gets come back as commands.
    pub fn event(&mut self, e: Event) -> Vec<Cmd> {
        match e {
            Event::Rec { layer, key, vel, tick, on } => self.rec(layer, key, vel, tick, on),
            Event::Round { layer } => {
                // Notes held across the loop's end are cut there and go on from its start.
                let end = f64::from(self.loop_ticks());
                let open: Vec<Open> = self.open.iter().filter(|o| o.slot == layer).copied().collect();
                self.open.retain(|o| o.slot != layer);
                let mut changed = false;
                for o in &open {
                    changed |= self.add(layer, o.key, o.vel, o.tick, end);
                    self.open.push(Open { tick: 0.0, ..*o });
                }
                if changed { self.notes_cmd(layer) } else { Vec::new() }
            }
            Event::Synth(_) | Event::Notes(_) => Vec::new(),
        }
    }

    fn rec(&mut self, slot: u8, key: u8, vel: f32, tick: f64, on: bool) -> Vec<Cmd> {
        let Some(i) = self.by_slot(slot) else { return Vec::new() };
        // The first note of a take keeps what was there for undo.
        if self.take.is_none_or(|(s, saved)| s != slot || !saved) {
            let before = self.layers[i].notes.clone();
            self.layers[i].undo.push(before);
            if self.layers[i].undo.len() > 32 {
                self.layers[i].undo.remove(0);
            }
            self.take = Some((slot, true));
        }
        if on {
            self.open.retain(|o| !(o.slot == slot && o.key == key));
            self.open.push(Open { slot, key, tick, vel });
            return Vec::new();
        }
        let Some(k) = self.open.iter().position(|o| o.slot == slot && o.key == key) else { return Vec::new() };
        let o = self.open.remove(k);
        let end = if tick >= o.tick { tick } else { f64::from(self.loop_ticks()) };
        if self.add(slot, key, o.vel, o.tick, end) { self.notes_cmd(slot) } else { Vec::new() }
    }

    /// Recording on layer `slot` begins (a new take: its undo is kept with its first note).
    pub fn take_begins(&mut self, slot: u8) {
        self.take = Some((slot, false));
        self.open.clear();
    }

    /// Recording stops at `tick`: the notes still held end there, and a drone still sounding drones through the whole
    /// loop (it goes on sounding: the loop leaves the keys the player holds alone, so the two hold it together).
    pub fn take_ends(&mut self, tick: f64) -> Vec<Cmd> {
        let mut open = std::mem::take(&mut self.open);
        let mut changed: Vec<u8> = Vec::new();
        if let Some((slot, saved)) = self.take.take() {
            let drone = self.drones.iter().find(|d| d.0 == slot).map(|d| d.1.clone());
            if let (Some(keys), Some(i)) = (drone, self.by_slot(slot)) {
                let len = self.loop_ticks();
                let l = &mut self.layers[i];
                if !saved {
                    l.undo.push(l.notes.clone());
                }
                l.notes.retain(|n| !keys.contains(&n.key));
                for &key in keys.iter().rev() {
                    l.notes.insert(0, Note { start: 0, len, key, vel: DRONE_VEL });
                }
                open.retain(|o| !(o.slot == slot && keys.contains(&o.key)));
                changed.push(slot);
            }
        }
        for o in open {
            let end = if tick > o.tick { tick } else { f64::from(self.loop_ticks()) };
            if self.add(o.slot, o.key, o.vel, o.tick, end) && !changed.contains(&o.slot) {
                changed.push(o.slot);
            }
        }
        changed.iter().flat_map(|&slot| self.notes_cmd(slot)).collect()
    }

    /// Adds a recorded note to layer `slot`: snapped, made a little human, and with a breath before it if it starts a
    /// wind player's phrase. Whether the layer changed.
    fn add(&mut self, slot: u8, key: u8, vel: f32, start: f64, end: f64) -> bool {
        let Some(i) = self.by_slot(slot) else { return false };
        let len = f64::from(self.loop_ticks());
        let grid = f64::from(self.snap.ticks());
        let (mut s, mut e) = (start.clamp(0.0, len - 1.0), end.clamp(0.0, len));
        let mut v = vel;
        if grid > 0.0 {
            let swing = if self.snap.swings() { f64::from(self.swing) * grid } else { 0.0 };
            let snap = |t: f64| {
                let k = (t / grid).round();
                k * grid + if (k as i64) % 2 == 1 { swing } else { 0.0 }
            };
            let snapped = snap(s);
            e = snap(e).max(snapped + grid * 0.5);
            s = snapped;
            // The human touch: a few milliseconds either way, and a little softer or harder.
            if self.human > 0.0 {
                let ms = self.secs_to_ticks(0.006 * f64::from(self.human));
                let d = f64::from(self.rng.soft_noise()) * ms;
                s = (s + d).max(0.0);
                e = (e + d).max(s + 1.0);
            }
        }
        if self.human > 0.0 {
            v = (v * (1.0 + 0.12 * self.human * self.rng.soft_noise())).clamp(0.05, 1.0);
        }
        let s = (s.round() as u32).min(len as u32 - 1);
        let e = (e.round() as u32).clamp(s + 1, len as u32);
        let note = Note { start: s, len: e - s, key, vel: v };
        let layer = &mut self.layers[i];
        // A note on another at the same place is played again: the new one stays.
        layer.notes.retain(|n| !(n.key == key && n.start.abs_diff(s) < 2));
        let at = layer.notes.partition_point(|n| n.start <= s);
        layer.notes.insert(at, note);
        self.breaths(i);
        true
    }

    /// Breaths in before each phrase of a wind layer (or none, when the jam doesn't breathe).
    fn breaths(&mut self, i: usize) {
        let ticks = |s: f64| self.secs_to_ticks(s);
        let (gap, lead, blen) = (ticks(PHRASE_GAP), ticks(BREATH_LEAD), ticks(BREATH_LEN));
        let len = f64::from(self.loop_ticks());
        let breathe = self.breath && self.layers[i].preset().sound.breath;
        let layer = &mut self.layers[i];
        layer.notes.retain(|n| n.key != BREATH_KEY);
        if !breathe || layer.notes.is_empty() {
            return;
        }
        let mut add = Vec::new();
        let mut last_end: Option<f64> = None;
        for n in &layer.notes {
            let start = f64::from(n.start);
            let phrase = last_end.is_none_or(|e| start - e >= gap);
            if phrase && start >= lead {
                add.push(Note { start: (start - lead) as u32, len: blen.max(1.0) as u32, key: BREATH_KEY, vel: 0.7 });
            } else if phrase && last_end.is_none() {
                // The loop's first phrase: the breath at the end of the loop before it, if there is room.
                let tail = layer.notes.iter().map(|x| f64::from(x.start + x.len)).fold(0.0, f64::max);
                if len - tail >= gap {
                    let at = len - (lead - start);
                    add.push(Note { start: at as u32, len: blen.min(len - at).max(1.0) as u32, key: BREATH_KEY, vel: 0.7 });
                }
            }
            let end = start + f64::from(n.len);
            last_end = Some(last_end.map_or(end, |e: f64| e.max(end)));
        }
        for b in add {
            let at = layer.notes.partition_point(|n| n.start <= b.start);
            layer.notes.insert(at, b);
        }
    }

    /// Every wind layer's breaths again (the Breath switch moved).
    pub fn rebreathe(&mut self) -> Vec<Cmd> {
        let mut cmds = Vec::new();
        for i in 0..self.layers.len() {
            let before = self.layers[i].notes.len();
            self.breaths(i);
            if self.layers[i].notes.len() != before {
                cmds.extend(self.notes_cmd(self.layers[i].slot));
            }
        }
        cmds
    }

    fn notes_cmd(&self, slot: u8) -> Vec<Cmd> {
        self.by_slot(slot).map(|i| Cmd::Notes { layer: slot, notes: Box::new(self.layers[i].notes.clone()) }).into_iter().collect()
    }

    /// Takes back the current layer's last take.
    pub fn undo(&mut self) -> Vec<Cmd> {
        let l = self.layer_mut();
        let Some(before) = l.undo.pop() else { return Vec::new() };
        l.notes = before;
        let slot = l.slot;
        self.notes_cmd(slot)
    }

    /// Empties the current layer (undo brings it back).
    pub fn clear(&mut self) -> Vec<Cmd> {
        let l = self.layer_mut();
        if l.notes.is_empty() {
            return Vec::new();
        }
        let before = std::mem::take(&mut l.notes);
        l.undo.push(before);
        let slot = l.slot;
        self.notes_cmd(slot)
    }

    /// The loop is shorter or longer: notes past its end go (undo brings them back).
    pub fn set_bars(&mut self, bars: u32) -> Vec<Cmd> {
        self.bars = bars.clamp(1, 16);
        let len = self.loop_ticks();
        let mut cmds = vec![Cmd::Bars(self.bars)];
        for i in 0..self.layers.len() {
            let l = &mut self.layers[i];
            if l.notes.iter().any(|n| n.start + n.len > len) {
                l.undo.push(l.notes.clone());
                l.notes.retain(|n| n.start < len);
                for n in &mut l.notes {
                    n.len = n.len.min(len - n.start);
                }
                let slot = l.slot;
                cmds.extend(self.notes_cmd(slot));
            }
        }
        cmds
    }

    /// Any layer has notes.
    pub fn has_notes(&self) -> bool {
        self.layers.iter().any(|l| l.played() > 0)
    }

    /// The layers that go to the song (those with notes that are heard), as (layer, its notes).
    pub fn song_layers(&self) -> Vec<(usize, &[Note])> {
        (0..self.layers.len()).filter(|&i| self.layers[i].played() > 0 && self.heard(i)).map(|i| (i, self.layers[i].notes.as_slice())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session_with(id: &str) -> Session {
        let mut s = Session::new();
        let p = catalog::find(id).unwrap();
        s.set_preset(0, p);
        s
    }

    fn ons(cmds: &[Cmd]) -> Vec<(u8, f32)> {
        cmds.iter().filter_map(|c| if let Cmd::On { key, after, .. } = c { Some((*key, *after)) } else { None }).collect()
    }

    #[test]
    fn the_home_row_plays_the_scale_and_shift_accents() {
        let mut s = session_with("piano-grand");
        let now = Instant::now();
        let c = s.press(Row::Home, 0, false, now);
        assert_eq!(ons(&c), vec![(60, 0.0)]);
        assert!(s.press(Row::Home, 0, false, now).is_empty(), "a held key repeats nothing");
        let off = s.release(Row::Home, 0, now);
        assert!(matches!(off[..], [Cmd::Off { key: 60, .. }]));
        let c = s.press(Row::Home, 1, true, now);
        assert!(matches!(c[..], [Cmd::On { key: 62, vel, .. }] if vel == ACCENT));
        assert_eq!(s.label(0, Row::Home, 2), "E5");
        assert_eq!(s.label(0, Row::Number, 5), "Am");
    }

    #[test]
    fn a_guitar_strums_down_then_up() {
        let mut s = session_with("acoustic-steel");
        let now = Instant::now();
        let down = ons(&s.press(Row::Number, 0, false, now));
        s.release(Row::Number, 0, now);
        assert_eq!(down.iter().map(|x| x.0).collect::<Vec<_>>(), vec![48, 52, 55, 60, 64]);
        assert!(down[0].1 < down[4].1, "low string first");
        let up = ons(&s.press(Row::Number, 0, false, now));
        assert!(up[0].1 > up[4].1, "the high string first on the way up");
    }

    #[test]
    fn a_driven_guitar_plays_power_chords_and_a_flute_one_note() {
        let mut s = session_with("electric-metal");
        let keys: Vec<u8> = ons(&s.press(Row::Number, 0, false, Instant::now())).iter().map(|x| x.0).collect();
        assert_eq!(keys, vec![48, 55, 60]);
        let s = session_with("flute");
        assert_eq!(s.keys_of(0, Row::Number, 0).len(), 1);
    }

    #[test]
    fn drums_play_their_pieces() {
        let s = session_with("kit-rock");
        assert_eq!(s.keys_of(0, Row::Home, 0), vec![36]);
        assert_eq!(s.label(0, Row::Home, 1), "Snare");
    }

    #[test]
    fn a_take_snaps_and_can_be_undone() {
        let mut s = session_with("piano-grand");
        s.human = 0.0;
        let slot = s.layers[0].slot;
        s.take_begins(slot);
        s.event(Event::Rec { layer: slot, key: 60, vel: 0.8, tick: 26.0, on: true });
        let cmds = s.event(Event::Rec { layer: slot, key: 60, vel: 0.8, tick: 70.0, on: false });
        assert_eq!(cmds.len(), 1);
        assert_eq!(s.layers[0].notes, vec![Note { start: 24, len: 48, key: 60, vel: 0.8 }]);
        s.take_ends(100.0);
        s.undo();
        assert!(s.layers[0].notes.is_empty());
    }

    #[test]
    fn a_wind_breathes_before_its_phrases() {
        let mut s = session_with("flute");
        s.human = 0.0;
        s.tempo = 60.0;
        let slot = s.layers[0].slot;
        s.take_begins(slot);
        // Two phrases: notes at 2 s and 2.5 s, then one at 5 s (a second of rest before it).
        for (on, off) in [(192.0, 230.0), (240.0, 280.0), (480.0, 520.0)] {
            s.event(Event::Rec { layer: slot, key: 72, vel: 0.8, tick: on, on: true });
            s.event(Event::Rec { layer: slot, key: 72, vel: 0.8, tick: off, on: false });
        }
        let breaths: Vec<u32> = s.layers[0].notes.iter().filter(|n| n.key == BREATH_KEY).map(|n| n.start).collect();
        assert_eq!(breaths.len(), 2, "{:?}", s.layers[0].notes);
        assert!(breaths[0] < 192 && breaths[1] < 480 && breaths[1] > 400);
        s.breath = false;
        s.rebreathe();
        assert!(s.layers[0].notes.iter().all(|n| n.key != BREATH_KEY));
    }

    #[test]
    fn a_style_sets_up_the_band() {
        let mut s = Session::new();
        let st = crate::styles::style("pink-floyd").unwrap();
        s.apply_style(st);
        assert_eq!(s.layers.len(), st.parts.len());
        assert_eq!(s.scale.id, "dorian");
        assert_eq!(s.root, 4);
        assert!((s.tempo - 64.0).abs() < 1e-3);
    }

    fn keys(cmds: &[Cmd]) -> Vec<u8> {
        ons(cmds).iter().map(|x| x.0).collect()
    }

    fn offs(cmds: &[Cmd]) -> Vec<u8> {
        cmds.iter()
            .filter_map(|c| match c {
                Cmd::Off { key, .. } | Cmd::Cut { key, .. } => Some(*key),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn chord_keys_play_the_keys_chords_on_every_row() {
        let mut s = session_with("piano-grand");
        assert_eq!(s.keys_of(0, Row::Home, 0), vec![60], "off: one note");
        s.layers[0].chord_keys = true;
        assert_eq!(s.keys_of(0, Row::Home, 0), vec![48, 60, 64, 67]);
        assert_eq!(s.label(0, Row::Home, 0), "C");
        assert_eq!(s.label(0, Row::Home, 1), "Dm");
        assert_eq!(s.label(0, Row::Top, 0), "C");
        assert!(s.keys_of(0, Row::Top, 0).last() > s.keys_of(0, Row::Home, 0).last(), "the row above is higher");
        s.layers[0].chord = ChordKind::Seventh;
        assert_eq!(s.label(0, Row::Home, 4), "G7");
        // In A minor the same keys play its chords.
        s.root = 9;
        s.scale = music::scale("minor");
        s.layers[0].chord = ChordKind::Triad;
        assert_eq!(s.label(0, Row::Home, 0), "Am");
        // A flute plays one note at a time: its chord keys stay single notes.
        let mut f = session_with("flute");
        f.layers[0].chord_keys = true;
        assert!(!f.chordal(0, Row::Home));
        assert_eq!(f.keys_of(0, Row::Home, 0).len(), 1);
    }

    #[test]
    fn an_arpeggio_steps_through_the_chord_and_stops_when_let_go() {
        let mut s = session_with("piano-grand");
        s.tempo = 120.0;
        s.layers[0].chord_keys = true;
        s.layers[0].play = ChordPlay::Arp16;
        let now = Instant::now();
        let c = s.press(Row::Home, 0, false, now);
        let steps: Vec<f32> = ons(&c).iter().map(|x| x.1).collect();
        assert_eq!(steps, vec![0.0, 0.125, 0.25, 0.375], "sixteenths at 120");
        assert!(c.iter().all(|c| matches!(c, Cmd::On { roll, .. } if (*roll - 1.0).abs() < 1e-6)), "each note comes round once a beat");
        let up = s.release(Row::Home, 0, now);
        assert_eq!(up.len(), 4);
        assert!(up.iter().all(|c| matches!(c, Cmd::Cut { .. })), "the notes to come are dropped");
    }

    #[test]
    fn a_note_two_keys_share_goes_on_until_both_are_up() {
        let mut s = session_with("piano-grand");
        s.layers[0].chord_keys = true;
        let now = Instant::now();
        s.press(Row::Home, 0, false, now);
        assert_eq!(keys(&s.press(Row::Home, 2, false, now)), vec![52, 64, 67, 71]);
        assert_eq!(offs(&s.release(Row::Home, 0, now)), vec![48, 60], "E and G go on under the E minor chord");
        assert_eq!(offs(&s.release(Row::Home, 2, now)), vec![52, 64, 67, 71]);
    }

    #[test]
    fn bagpipes_drone_from_the_first_key_until_the_drone_stops() {
        let mut s = session_with("bagpipes-highland");
        assert!(s.layers[0].drone && s.layers[0].can_drone());
        let now = Instant::now();
        let c = s.press(Row::Home, 0, false, now);
        assert_eq!(keys(&c), vec![36, 48, 60], "two drones under the tune");
        assert!(s.droning(0));
        assert_eq!(offs(&s.release(Row::Home, 0, now)), vec![60], "the drones go on");
        assert!(keys(&s.press(Row::Home, 1, false, now)) == vec![62], "already droning");
        s.release(Row::Home, 1, now);
        // A new key moves the drone with it.
        s.root = 2;
        let moved = s.redrone(now);
        assert_eq!(offs(&moved), vec![36, 48]);
        assert_eq!(keys(&moved), vec![38, 50]);
        // The switch stops it, and Esc does too.
        assert_eq!(offs(&s.toggle_drone(now)), vec![38, 50]);
        assert!(!s.droning(0));
        assert_eq!(keys(&s.toggle_drone(now)), vec![38, 50]);
        assert_eq!(offs(&s.release_all(now)), vec![38, 50]);
        assert!(!s.droning(0));
        // A piano can drone too, once its switch is on; a flute cannot.
        let mut p = session_with("piano-grand");
        assert!(!p.layers[0].drone);
        assert_eq!(keys(&p.toggle_drone(now)), vec![36, 48]);
        let mut f = session_with("flute");
        assert!(f.toggle_drone(now).is_empty());
    }

    #[test]
    fn a_drone_recorded_in_a_take_drones_through_the_loop() {
        let mut s = session_with("bagpipes-highland");
        let now = Instant::now();
        s.toggle_drone(now);
        s.toggle_drone(now);
        assert!(s.droning(0));
        let slot = s.layers[0].slot;
        s.take_begins(slot);
        s.record_drone(slot, 0.0);
        s.take_ends(200.0);
        let len = s.loop_ticks();
        let drone: Vec<(u8, u32, u32)> = s.layers[0].notes.iter().map(|n| (n.key, n.start, n.len)).collect();
        assert_eq!(drone, vec![(36, 0, len), (48, 0, len)]);
        assert!(s.droning(0), "and goes on sounding");
        s.undo();
        assert!(s.layers[0].notes.is_empty(), "undo takes it back");
    }

    #[test]
    fn a_new_instrument_plays_its_chords_its_own_way() {
        let mut s = session_with("piano-grand");
        assert_eq!(s.layers[0].play, ChordPlay::Together);
        s.set_preset(0, catalog::find("acoustic-steel").unwrap());
        assert_eq!(s.layers[0].play, ChordPlay::Strum);
        s.set_preset(0, catalog::find("electric-metal").unwrap());
        assert_eq!(s.layers[0].chord, ChordKind::Power);
        s.set_preset(0, catalog::find("piano-grand").unwrap());
        assert_eq!((s.layers[0].chord, s.layers[0].play), (ChordKind::Triad, ChordPlay::Together));
        // A strummed chord key on the row above sounds an octave up.
        let mut g = session_with("acoustic-steel");
        g.layers[0].chord_keys = true;
        let home = g.keys_of(0, Row::Home, 0);
        let top = g.keys_of(0, Row::Top, 0);
        assert_eq!(top, home.iter().map(|k| k + 12).collect::<Vec<_>>());
    }

    #[test]
    fn layers_keep_their_slots() {
        let mut s = Session::new();
        s.add_layer(1);
        s.add_layer(2);
        s.remove_layer(1);
        let slots: Vec<u8> = s.layers.iter().map(|l| l.slot).collect();
        assert_eq!(slots, vec![0, 2]);
        assert_eq!(s.add_layer(3), Some(2));
        assert_eq!(s.layers[2].slot, 1);
    }
}
