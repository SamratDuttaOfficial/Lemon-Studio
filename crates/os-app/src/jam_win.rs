// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Lemon Jam, the easy instrument player (VIEW > Lemon Jam, Alt+J, the toolbar's Jam button). Pick an instrument and
//! one of its presets (or the style of a band, a composer or a genre), a key and a scale, and play the computer
//! keyboard: the home row plays the scale from its root, the row above an octave up, the row below an octave down and
//! the number row the scale's chords. With chord keys on (the ` key) every letter key plays a chord of the key too:
//! together, strummed or as an arpeggio, triads, sevenths, add nines, suspended or power chords. A drone on the key's
//! root can sound under it all (the \ key; bagpipes drone by themselves). Every key is a note of the scale, so nothing
//! played is out of key. Layers record round a loop of a few bars with a metronome and a count-in; Add to song puts
//! them on the playlist, each layer on a channel of its own played by the Lemon Jam instrument. The window is
//! `views/jam.rs`; the sounds and the jam's rules are the `lemon-jam` crate.

use std::sync::Arc;
use std::time::{Duration, Instant};

use lemon_jam::catalog::{self, Chords, Group};
use lemon_jam::jam::{Audio, Cmd, Event, Link, PPQ as JAM_PPQ};
use lemon_jam::music::{self, ChordKind, Row};
use lemon_jam::session::{ChordPlay, Snap};
use lemon_jam::styles::STYLES;
use winit::keyboard::KeyCode;

use crate::app::{App, Win};
use crate::playlist::{Cmd as PCmd, Mark, PItem};

/// What the window's controls do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JamAct {
    /// The left side shows the instruments (false) or the styles (true).
    Tab(bool),
    /// A family of instruments (its place in `Group::ALL`).
    Group(u8),
    /// An instrument of the family shown, by its first preset (a place in `catalog::PRESETS`): the current layer plays
    /// it.
    Instrument(u16),
    /// A preset: the current layer plays it.
    Preset(u16),
    /// A style (a place in `styles::STYLES`).
    Style(u8),
    /// The key's root, 0 = C.
    Root(u8),
    Menu(Menu),
    /// The current layer's octave, one down or up.
    Octave(i8),
    /// The tempo a step slower or faster; the value box takes the wheel.
    Tempo(i8),
    TempoBox,
    /// The loop a bar shorter or longer.
    Bars(i8),
    Metronome,
    Breath,
    /// The current layer's letter rows play chords too (the ` key).
    ChordKeys,
    /// The current layer's drone on or off (the \ key).
    Drone,
    Slider(Slider),
    /// A key of the keyboard picture, played while the mouse holds it.
    Key(Row, u8),
    Play,
    Record,
    Undo,
    Clear,
    AddToSong,
    AddLayer,
    /// A layer's row: the keys play that layer.
    Layer(u8),
    Mute(u8),
    Solo(u8),
    Remove(u8),
    /// A label that only explains (a row of the keyboard picture, the loop bar).
    Info,
}

/// The window's menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Scale,
    Tuning,
    Snap,
    Repeat,
    /// The current layer's chords, and how its chord keys play them.
    Chord,
    Play,
}

/// A slider: dragged along, or a notch of the wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slider {
    /// The jam's human touch, swing and metronome level.
    Human,
    Swing,
    Click,
    /// The current layer's sound round its preset's: tone, space (reverb), echo and drive.
    Tone,
    Space,
    Echo,
    Drive,
    /// A layer's level.
    Volume(u8),
}

impl Slider {
    /// Its value now, 0..1 (the sound's sliders: 0.5 is the preset's own).
    pub fn value(self, s: &crate::app::State) -> f32 {
        let j = &s.jam.session;
        let m = j.layer().macros;
        match self {
            Slider::Human => j.human,
            Slider::Swing => j.swing * 2.0,
            Slider::Click => j.click,
            Slider::Tone => (m.tone + 1.0) / 2.0,
            Slider::Space => (m.space + 1.0) / 2.0,
            Slider::Echo => (m.echo + 1.0) / 2.0,
            Slider::Drive => (m.drive + 1.0) / 2.0,
            Slider::Volume(i) => j.layers.get(usize::from(i)).map_or(0.0, |l| volume_pos(l.volume)),
        }
    }

    /// Whether 0.5 is its middle (the sound's sliders go either way from the preset's).
    pub fn bipolar(self) -> bool {
        matches!(self, Slider::Tone | Slider::Space | Slider::Echo | Slider::Drive)
    }
}

/// What the window's menus pick (`playlist::Cmd::Jam`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JCmd {
    Scale(u8),
    Tuning(u8),
    Snap(u8),
    Repeat(u8),
    /// A place in `ChordKind::ALL`, and in `ChordPlay::ALL`.
    Chord(u8),
    Play(u8),
}

/// How often a held key can repeat in a beat (0: it doesn't).
pub const REPEATS: [u8; 6] = [0, 2, 3, 4, 6, 8];

/// The rows of the keyboard picture, top to bottom.
pub const ROWS: [Row; 4] = [Row::Number, Row::Top, Row::Home, Row::Bottom];

/// How long the sound may play no block before it is made again (the device let go of it), at first and at most.
const PATIENCE: Duration = Duration::from_millis(1500);
const PATIENCE_MAX: Duration = Duration::from_secs(20);

/// The window: where it is, the jam, and the sound that plays it while it is open.
pub struct JamUi {
    pub pos: (f32, f32),
    pub placed: bool,
    pub session: lemon_jam::session::Session,
    /// The left side shows the styles (else the instruments).
    pub styles: bool,
    /// The family shown, and the instrument whose presets are listed (`None`: the current layer's).
    pub group: Group,
    pub instrument: Option<&'static str>,
    /// The sound, while the window is open.
    pub link: Option<Arc<Link>>,
    /// Layers (slots) whose instrument the sound still needs: made once the device's rate is known.
    pending: Vec<u8>,
    /// The sound's block count when it last moved, and when; how long it may stand still before it is made again.
    seen: (u64, Instant),
    patience: Duration,
    /// Keys of the computer keyboard the window took that are down.
    pub down: Vec<KeyCode>,
    /// The key of the keyboard picture the mouse holds.
    pub mouse_key: Option<(Row, u8)>,
    /// The slider being dragged and its track (window coordinates of the screen).
    pub sliding: Option<(Slider, os_ui::Rect)>,
    /// The loop's position as last drawn (ticks), so the window repaints only when it moves.
    drawn: f64,
    /// The output's level for the meter, falling back.
    pub level: f32,
}

impl Default for JamUi {
    fn default() -> Self {
        let session = lemon_jam::session::Session::new();
        let group = session.layer().preset().group;
        JamUi {
            pos: (0.0, 0.0),
            placed: false,
            session,
            styles: false,
            group,
            instrument: None,
            link: None,
            pending: Vec::new(),
            seen: (0, Instant::now()),
            patience: PATIENCE,
            down: Vec::new(),
            mouse_key: None,
            sliding: None,
            drawn: -1.0,
            level: 0.0,
        }
    }
}

impl JamUi {
    /// The instrument whose presets the browser lists.
    pub fn shown_instrument(&self) -> &'static str {
        self.instrument.unwrap_or_else(|| self.session.layer().preset().instrument)
    }

    /// The loop plays (or counts in).
    pub fn playing(&self) -> bool {
        self.link.as_ref().is_some_and(|l| l.playing())
    }

    /// Recording, or counting in to record.
    pub fn recording(&self) -> bool {
        self.link.as_ref().is_some_and(|l| l.recording() || l.counting())
    }

    pub fn counting(&self) -> bool {
        self.link.as_ref().is_some_and(|l| l.counting())
    }

    /// The loop's position (ticks of `lemon_jam::jam::PPQ`; below 0 while counting in) while its clock runs.
    pub fn position(&self) -> Option<f64> {
        self.link.as_ref().filter(|l| l.running()).map(|l| l.tick())
    }

    /// The current layer plays chords strummed across strings: its tuning counts.
    pub fn strummed(&self) -> bool {
        matches!(self.session.layer().preset().chords, Chords::Strum | Chords::Power)
    }
}

/// The key of the keyboard picture a physical key plays, by its place on a US keyboard (other layouts play by place
/// too).
pub fn key_place(code: KeyCode) -> Option<(Row, u8)> {
    const NUMBER: [KeyCode; 12] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
        KeyCode::Minus,
        KeyCode::Equal,
    ];
    const TOP: [KeyCode; 12] = [
        KeyCode::KeyQ,
        KeyCode::KeyW,
        KeyCode::KeyE,
        KeyCode::KeyR,
        KeyCode::KeyT,
        KeyCode::KeyY,
        KeyCode::KeyU,
        KeyCode::KeyI,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::BracketLeft,
        KeyCode::BracketRight,
    ];
    const HOME: [KeyCode; 11] =
        [KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD, KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyH, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL, KeyCode::Semicolon, KeyCode::Quote];
    const BOTTOM: [KeyCode; 10] = [KeyCode::KeyZ, KeyCode::KeyX, KeyCode::KeyC, KeyCode::KeyV, KeyCode::KeyB, KeyCode::KeyN, KeyCode::KeyM, KeyCode::Comma, KeyCode::Period, KeyCode::Slash];
    let rows: [(Row, &[KeyCode]); 4] = [(Row::Number, &NUMBER), (Row::Top, &TOP), (Row::Home, &HOME), (Row::Bottom, &BOTTOM)];
    rows.iter().find_map(|(row, keys)| keys.iter().position(|&k| k == code).map(|i| (*row, i as u8)))
}

/// The label printed on a key of the keyboard picture.
pub fn key_cap(row: Row, i: u8) -> &'static str {
    let r = ROWS.iter().position(|&x| x == row).unwrap_or(0);
    music::ROW_LABELS[r].get(usize::from(i)).copied().unwrap_or("")
}

/// A layer's level in dB from a volume slider's place (0..1; 0.71 is 0 dB, the top +6 dB).
pub fn volume_db(pos: f32) -> f32 {
    let gain = 2.0 * pos.clamp(0.0, 1.0).powi(2);
    if gain <= 1e-4 { -80.0 } else { 20.0 * gain.log10() }
}

/// A volume slider's place for a level in dB.
pub fn volume_pos(db: f32) -> f32 {
    if db <= -79.0 { 0.0 } else { (10f32.powf(db / 20.0) / 2.0).sqrt().clamp(0.0, 1.0) }
}

/// How a level reads: "-3.5 dB", "0 dB", "Off".
pub fn db_text(db: f32) -> String {
    if db <= -79.0 {
        "Off".into()
    } else if db.abs() < 0.05 {
        "0 dB".into()
    } else {
        format!("{db:+.1} dB")
    }
}

/// A repeat setting as the window says it.
pub fn repeat_text(n: u8) -> String {
    if n == 0 { "Off".into() } else { format!("{n} a beat") }
}

/// What a family of instruments holds, for its tooltip.
pub fn group_hint(g: Group) -> &'static str {
    match g {
        Group::Drums => "drum kits, drum machines, percussion and Indian drums. Each key plays a drum",
        Group::Keys => "pianos, electric pianos, organs, harpsichord and clavinet",
        Group::Guitars => "acoustic and electric guitars (clean, crunch, metal, fuzz, ambient...), ukulele, mandolin and banjo",
        Group::Bass => "bass guitars and synth basses",
        Group::Strings => "violin, viola, cello, double bass, string sections (also trembling and low) and harp",
        Group::Winds => "flutes, piccolo, recorder, pan flute, clarinets, oboe, bassoon, saxophones, harmonica, ocarina and tin whistles. They breathe",
        Group::Brass => "trumpets, trombone, French horns, tuba and brass sections",
        Group::Synths => "synth leads, pads, keys and plucks",
        Group::Mallets => "marimba, xylophone, vibraphone, bells, music box, kalimba, steel pan, handpan and more",
        Group::World => "sitar, santoor, tanpura, koto, guzheng, shamisen, oud, kora, harmonium, accordion, bamboo and cane flutes (bansuri, dizi, xiao, shakuhachi, ney, quena...), bagpipes, duduk, shehnai, erhu and didgeridoo",
        Group::Voices => "choirs (epic, boys, dark, whispered, gospel...), solo voices (soprano, tenor, bass, breathy, throat singing) and synth voices",
        Group::Cinematic => "metal hits and chains, trailer hits, risers and booms, struck and bowed metal, braams and tension, for film music",
    }
}

/// A short name for a family on its button ("Bells and mallets" is "Mallets").
pub fn group_short(g: Group) -> &'static str {
    match g {
        Group::Mallets => "Mallets",
        Group::Cinematic => "Film",
        g => g.name(),
    }
}

/// Why an instrument plays no chords, for a tooltip and the status line.
pub fn no_chords(p: &catalog::Preset) -> String {
    if p.is_drums() {
        format!("{}: each key plays a sound of its own, so no chords", p.instrument)
    } else {
        format!("{}: one note at a time, so no chords (the number row plays each chord's root)", p.instrument)
    }
}

/// Why an instrument can't drone.
pub fn no_drone(p: &catalog::Preset) -> String {
    if p.is_drums() {
        format!("{}: each key plays a sound of its own, so no drone", p.instrument)
    } else {
        format!("{}: one note at a time, so no drone under it", p.instrument)
    }
}

/// The instruments of a family, as (name, its presets), in the catalog's order.
pub fn instruments_of(g: Group) -> Vec<(&'static str, Vec<usize>)> {
    catalog::instruments().into_iter().filter(|i| i.group == g).map(|i| (i.name, i.presets)).collect()
}

/// The presets of an instrument.
pub fn presets_of(name: &str) -> Vec<usize> {
    catalog::instruments().into_iter().find(|i| i.name == name).map(|i| i.presets).unwrap_or_default()
}

/// Plays a jam's sound on the output device (`Transport::add_source`).
struct JamSource(Audio);

impl crate::device::Source for JamSource {
    fn play(&mut self, out: &mut [f32], width: usize) {
        self.0.render(out, width);
    }

    fn detached(&self) -> bool {
        self.0.link().closed()
    }
}

impl App {
    /// VIEW > Lemon Jam, Alt+J and the toolbar button: open it (or bring it to the front), centred over the main window
    /// the first time (then where it was left, also in later runs: `layout`); close it when it is in front. While it is
    /// open its sound plays on the output beside the song.
    pub(crate) fn toggle_jam(&mut self) {
        let s = &mut self.state;
        if s.shown(Win::Jam) && s.in_front(Win::Jam) {
            self.close_jam();
            return;
        }
        if !s.jam.placed {
            let (w, h) = crate::views::jam::SIZE;
            s.jam.pos = (((s.screen.0 - w) / 2.0).max(0.0).round(), ((s.screen.1 - h) / 2.0).max(crate::views::work_y(s)).round());
            s.jam.placed = true;
        }
        s.raise(Win::Jam);
        if s.jam.link.is_none() {
            self.jam_sound();
        }
        self.invalidate();
    }

    /// The window closes: its keys go up, the loop stops and its sound is let go of. The jam stays for the next time.
    pub(crate) fn close_jam(&mut self) {
        self.jam_release_all();
        let jam = &mut self.state.jam;
        if let Some(link) = jam.link.take() {
            if link.recording() || link.counting() {
                // What was being recorded is kept; the sound is going.
                let _ = jam.session.take_ends(link.tick());
            }
            link.close();
        }
        jam.sliding = None;
        jam.pending.clear();
        self.state.hide(Win::Jam);
        self.invalidate();
    }

    /// Starts the jam's sound: a link to it, made on the output at the device's rate and told everything about the jam
    /// (the instruments follow once the rate is known).
    fn jam_sound(&mut self) {
        let link = Link::new();
        let (made, alive) = (link.clone(), link.clone());
        self.transport.add_source(
            Box::new(move |rate| Box::new(JamSource(Audio::new(made, rate as f32))) as Box<dyn crate::device::Source>),
            Box::new(move || !alive.closed()),
        );
        let jam = &mut self.state.jam;
        jam.link = Some(link);
        jam.seen = (0, Instant::now());
        jam.pending = jam.session.layers.iter().map(|l| l.slot).collect();
        let mut cmds = jam.session.global_cmds();
        for i in 0..jam.session.layers.len() {
            cmds.extend(jam.session.layer_cmds(i));
        }
        self.jam_send(cmds);
    }

    /// Commands for the sound (none while there is no sound: it is told everything when it starts).
    fn jam_send(&mut self, cmds: Vec<Cmd>) {
        let Some(link) = &self.state.jam.link else { return };
        for c in cmds {
            if link.send(c).is_err() {
                break;
            }
        }
    }

    /// Layer `slot`'s instrument goes to the sound: made at once when the device's rate is known, else once it is.
    fn jam_synth(&mut self, slot: u8) {
        let jam = &mut self.state.jam;
        if !jam.pending.contains(&slot) {
            jam.pending.push(slot);
        }
        self.jam_make_pending();
    }

    fn jam_make_pending(&mut self) {
        let jam = &mut self.state.jam;
        let Some(link) = jam.link.clone() else { return };
        let Some(rate) = link.rate() else { return };
        for slot in std::mem::take(&mut jam.pending) {
            let Some(i) = jam.session.layers.iter().position(|l| l.slot == slot) else { continue };
            let synth = jam.session.synth(i, rate as f32);
            let _ = link.send(Cmd::Synth { layer: slot, synth: Some(synth) });
        }
    }

    /// Every layer's sound settings again (the human touch or the breath changed: every layer plays with them).
    fn jam_macros_all(&mut self) {
        let jam = &self.state.jam;
        let cmds: Vec<Cmd> = (0..jam.session.layers.len()).map(|i| Cmd::Macros { layer: jam.session.layers[i].slot, macros: jam.session.macros(i) }).collect();
        self.jam_send(cmds);
    }

    /// Every tick while the window is open: what the sound recorded comes in, instruments waiting for the device's rate
    /// are made, a sound the device let go of (new audio settings, a device that went away, Auto close, an export) is
    /// made again, and the window follows the loop.
    pub(crate) fn jam_tick(&mut self, now: Instant) {
        if !self.state.shown(Win::Jam) {
            return;
        }
        let Some(link) = self.state.jam.link.clone() else {
            self.jam_sound();
            return;
        };
        let mut cmds = Vec::new();
        let mut changed = false;
        while let Some(e) = link.event() {
            match e {
                // What the sound let go of is freed here, off the audio thread.
                Event::Synth(_) | Event::Notes(_) => {}
                e => {
                    cmds.extend(self.state.jam.session.event(e));
                    changed = true;
                }
            }
        }
        if !cmds.is_empty() {
            self.jam_send(cmds);
        }
        self.jam_make_pending();
        let jam = &mut self.state.jam;
        let blocks = link.blocks();
        if blocks != jam.seen.0 {
            jam.seen = (blocks, now);
            jam.patience = PATIENCE;
        } else if now.duration_since(jam.seen.1) >= jam.patience {
            // Made again, less and less often while it does not play.
            jam.patience = (jam.patience * 2).min(PATIENCE_MAX);
            if link.recording() || link.counting() {
                let _ = jam.session.take_ends(link.tick());
            }
            let _ = jam.session.release_all(now);
            link.close();
            jam.link = None;
            self.jam_sound();
            changed = true;
        }
        let jam = &mut self.state.jam;
        let peak = jam.link.as_ref().map_or(0.0, |l| l.take_peak());
        let level = peak.max(jam.level * 0.82);
        let level = if level < 0.005 { 0.0 } else { level };
        let moved = (level - jam.level).abs() > 0.004;
        jam.level = level;
        let at = jam.position().unwrap_or(-1.0e9);
        if changed || moved || (at - jam.drawn).abs() >= 1.0 {
            jam.drawn = at;
            self.damage_win(Win::Jam);
        }
    }

    /// The window animates while its loop or metronome runs, or its sound rings out.
    pub(crate) fn jam_animating(&self) -> bool {
        let j = &self.state.jam;
        self.state.shown(Win::Jam) && (j.link.as_ref().is_some_and(|l| l.running()) || j.level > 0.0)
    }

    /// A key of the computer keyboard while the window is in front: the letter, number and punctuation keys play (with
    /// Shift: harder), ` turns the chord keys on and off and \ the drone, Space plays or stops the loop, Enter records,
    /// Up and Down change the octave, Left and Right the preset, Tab the layer (Shift+Tab back), Backspace takes back the
    /// last take and Esc stops everything. A key it took goes up wherever the focus went meanwhile. Returns whether it
    /// took the key.
    pub(crate) fn jam_key(&mut self, code: KeyCode, pressed: bool, ctrl: bool, alt: bool) -> bool {
        if !pressed {
            let jam = &mut self.state.jam;
            let Some(k) = jam.down.iter().position(|&c| c == code) else { return false };
            jam.down.remove(k);
            if let Some((row, i)) = key_place(code) {
                let cmds = jam.session.release(row, usize::from(i), Instant::now());
                if !cmds.is_empty() {
                    self.jam_send(cmds);
                    self.damage_win(Win::Jam);
                }
            }
            return true;
        }
        let s = &self.state;
        if !s.shown(Win::Jam) || !s.in_front(Win::Jam) || ctrl || alt || s.playlist.popup.is_some() || s.menu_open.is_some() {
            return false;
        }
        if s.jam.down.contains(&code) {
            return true; // held: the key repeats
        }
        match code {
            KeyCode::Space => self.jam_act(JamAct::Play),
            KeyCode::Enter | KeyCode::NumpadEnter => self.jam_act(JamAct::Record),
            KeyCode::ArrowUp => self.jam_act(JamAct::Octave(1)),
            KeyCode::ArrowDown => self.jam_act(JamAct::Octave(-1)),
            KeyCode::ArrowLeft => self.jam_step_preset(-1),
            KeyCode::ArrowRight => self.jam_step_preset(1),
            KeyCode::Tab => self.jam_step_layer(if self.shift { -1 } else { 1 }),
            KeyCode::Backspace => self.jam_act(JamAct::Undo),
            KeyCode::Backquote => self.jam_act(JamAct::ChordKeys),
            KeyCode::Backslash => self.jam_act(JamAct::Drone),
            KeyCode::Escape => self.jam_stop_all(),
            _ => {
                let Some((row, i)) = key_place(code) else { return false };
                let accent = self.shift;
                let cmds = self.state.jam.session.press(row, usize::from(i), accent, Instant::now());
                self.jam_send(cmds);
                self.damage_win(Win::Jam);
            }
        }
        self.state.jam.down.push(code);
        true
    }

    /// Every key the window holds goes up (the main window lost the keyboard, the window closed).
    pub(crate) fn jam_release_all(&mut self) {
        let jam = &mut self.state.jam;
        jam.down.clear();
        jam.mouse_key = None;
        let cmds = jam.session.release_all(Instant::now());
        if !cmds.is_empty() {
            self.jam_send(cmds);
            self.damage_win(Win::Jam);
        }
    }

    /// Esc: the loop and the recording stop, and every note at once.
    fn jam_stop_all(&mut self) {
        let mut cmds = self.jam_end_take();
        let jam = &mut self.state.jam;
        cmds.push(Cmd::Play(false));
        cmds.extend(jam.session.release_all(Instant::now()));
        cmds.push(Cmd::Panic);
        jam.mouse_key = None;
        self.jam_send(cmds);
        self.damage_win(Win::Jam);
    }

    /// Ends a take under way (the notes still held end where the loop is): the commands that stop recording and keep it.
    fn jam_end_take(&mut self) -> Vec<Cmd> {
        let jam = &mut self.state.jam;
        let Some(link) = jam.link.clone() else { return Vec::new() };
        if !(link.recording() || link.counting()) {
            return Vec::new();
        }
        let mut cmds = vec![Cmd::Record(None)];
        cmds.extend(jam.session.take_ends(link.tick()));
        cmds
    }

    /// The next or previous preset of the current layer's instrument (Left and Right).
    fn jam_step_preset(&mut self, d: i32) {
        let l = self.state.jam.session.layer();
        let list = presets_of(l.preset().instrument);
        let Some(k) = list.iter().position(|&p| p == l.preset) else { return };
        let next = (k as i32 + d).rem_euclid(list.len() as i32) as usize;
        self.jam_act(JamAct::Preset(list[next] as u16));
    }

    /// The next or previous layer (Tab, Shift+Tab).
    fn jam_step_layer(&mut self, d: i32) {
        let n = self.state.jam.session.layers.len() as i32;
        let next = (self.state.jam.session.current as i32 + d).rem_euclid(n.max(1));
        self.jam_act(JamAct::Layer(next as u8));
    }

    /// A control of the window, pressed (keys and sliders) or released over (the others).
    pub(crate) fn jam_act(&mut self, a: JamAct) {
        let now = Instant::now();
        match a {
            JamAct::Tab(styles) => self.state.jam.styles = styles,
            JamAct::Group(g) => {
                let jam = &mut self.state.jam;
                let Some(&g) = Group::ALL.get(usize::from(g)) else { return };
                jam.group = g;
                let current = jam.session.layer().preset();
                jam.instrument = if current.group == g { None } else { instruments_of(g).first().map(|i| i.0) };
            }
            JamAct::Instrument(first) => {
                let p = catalog::preset(usize::from(first));
                if self.state.jam.session.layer().preset().instrument == p.instrument {
                    self.state.jam.instrument = None;
                } else {
                    self.jam_act(JamAct::Preset(first));
                    return;
                }
            }
            JamAct::Preset(p) => {
                let jam = &mut self.state.jam;
                let p = usize::from(p).min(catalog::PRESETS.len() - 1);
                let i = jam.session.current.min(jam.session.layers.len() - 1);
                jam.session.set_preset(i, p);
                jam.instrument = None;
                jam.group = catalog::preset(p).group;
                let slot = jam.session.layers[i].slot;
                let preset = catalog::preset(p);
                self.state.message = Some(format!("Layer {}: {} \u{2013} {}", i + 1, preset.instrument, preset.name));
                self.jam_synth(slot);
            }
            JamAct::Style(i) => self.jam_style(usize::from(i)),
            JamAct::Root(r) => {
                self.state.jam.session.root = r % 12;
                let cmds = self.state.jam.session.redrone(now);
                self.jam_send(cmds);
                self.state.message = Some(format!("Key: {} {}", music::NOTE_NAMES[usize::from(r % 12)], self.state.jam.session.scale.name));
            }
            JamAct::Menu(m) => {
                let items = self.jam_menu(m);
                let (x, y) = self.mouse;
                self.state.playlist.popup = Some(crate::playlist::Popup { x, y, items, sub: None, scroll: [0; 2] });
            }
            JamAct::Octave(d) => {
                let l = self.state.jam.session.layer_mut();
                if l.preset().is_drums() {
                    return;
                }
                l.octave = (l.octave + d).clamp(1, 8);
                let o = l.octave;
                let cmds = self.state.jam.session.redrone(now);
                self.jam_send(cmds);
                self.state.message = Some(format!("Octave {o}: the home row starts on {}", music::key_name(self.state.jam.session.place(self.state.jam.session.current).base().clamp(0, 127) as u8)));
            }
            JamAct::Tempo(d) => {
                let step = if self.shift { 5.0 } else { 1.0 };
                self.jam_set_tempo(self.state.jam.session.tempo + f32::from(d) * step);
            }
            JamAct::TempoBox | JamAct::Info => return,
            JamAct::Bars(d) => {
                let bars = (self.state.jam.session.bars as i32 + i32::from(d)).clamp(1, 16) as u32;
                let cmds = self.state.jam.session.set_bars(bars);
                self.jam_send(cmds);
            }
            JamAct::Metronome => {
                let jam = &mut self.state.jam;
                jam.session.metronome = !jam.session.metronome;
                let on = jam.session.metronome;
                self.jam_send(vec![Cmd::Metronome(on)]);
            }
            JamAct::Breath => {
                let jam = &mut self.state.jam;
                jam.session.breath = !jam.session.breath;
                let cmds = jam.session.rebreathe();
                self.jam_send(cmds);
                self.jam_macros_all();
            }
            JamAct::ChordKeys => {
                let l = self.state.jam.session.layer_mut();
                if !l.plays_chords() {
                    self.state.message = Some(no_chords(l.preset()));
                    return;
                }
                l.chord_keys = !l.chord_keys;
                self.state.message = Some(if l.chord_keys {
                    format!("Chords on every key: each letter key plays a chord of the key ({}). Try A, G, H, F; ` turns them off", l.chord.name().to_lowercase())
                } else {
                    "Chords off: the letter keys play single notes again, the number row chords".into()
                });
            }
            JamAct::Drone => {
                let ses = &mut self.state.jam.session;
                if !ses.layer().can_drone() {
                    self.state.message = Some(no_drone(ses.layer().preset()));
                    return;
                }
                let cmds = ses.toggle_drone(now);
                let root = music::NOTE_NAMES[usize::from(ses.root % 12)];
                self.state.message = Some(if ses.layer().drone {
                    format!("Drone on: a low {root}, the key's root, sounds under what you play (\\ stops it)")
                } else {
                    "Drone off".into()
                });
                self.jam_send(cmds);
            }
            JamAct::Slider(sl) => {
                // Sets the value under the mouse and follows the drag.
                self.drag = Some(crate::app::Drag::Jam);
                let r = self.top_hit(self.mouse.0, self.mouse.1).map(|h| h.rect).unwrap_or_default();
                self.state.jam.sliding = Some((sl, r));
                self.jam_slide(self.mouse.0);
            }
            JamAct::Key(row, i) => {
                self.drag = Some(crate::app::Drag::Jam);
                self.jam_mouse_key(Some((row, i)), now);
            }
            JamAct::Play => {
                let mut cmds = self.jam_end_take();
                let playing = self.state.jam.playing();
                cmds.push(Cmd::Play(!playing));
                self.jam_send(cmds);
            }
            JamAct::Record => {
                if self.state.jam.recording() {
                    let cmds = self.jam_end_take();
                    self.jam_send(cmds);
                } else {
                    let jam = &mut self.state.jam;
                    let slot = jam.session.layer().slot;
                    jam.session.take_begins(slot);
                    let counting = !jam.playing();
                    // After a count-in the take starts at the loop's start.
                    let tick = if counting { 0.0 } else { jam.link.as_ref().map_or(0.0, |l| l.tick()) };
                    jam.session.record_drone(slot, tick);
                    self.jam_send(vec![Cmd::Record(Some(slot))]);
                    if counting {
                        self.state.message = Some("Count-in: a bar of clicks, then play".into());
                    }
                }
            }
            JamAct::Undo => {
                let cmds = self.state.jam.session.undo();
                if cmds.is_empty() {
                    self.state.message = Some("Nothing to take back on this layer".into());
                }
                self.jam_send(cmds);
            }
            JamAct::Clear => {
                let cmds = self.state.jam.session.clear();
                self.jam_send(cmds);
            }
            JamAct::AddToSong => {
                let m = crate::control::edit_app(self, crate::history::ADD_JAM, crate::control::command::Region::Project, |app| app.jam_to_song());
                self.state.message = Some(m);
            }
            JamAct::AddLayer => {
                let jam = &mut self.state.jam;
                let preset = jam.session.layer().preset;
                match jam.session.add_layer(preset) {
                    Some(i) => {
                        let slot = jam.session.layers[i].slot;
                        let cmds = jam.session.layer_cmds(i);
                        jam.instrument = None;
                        self.state.message = Some(format!("Layer {} added: pick its instrument on the left", i + 1));
                        self.jam_send(cmds);
                        self.jam_synth(slot);
                    }
                    None => self.state.message = Some(format!("A jam has at most {} layers", lemon_jam::jam::MAX_LAYERS)),
                }
            }
            JamAct::Layer(i) => {
                let jam = &mut self.state.jam;
                if usize::from(i) < jam.session.layers.len() {
                    jam.session.current = usize::from(i);
                    jam.instrument = None;
                    jam.group = jam.session.layer().preset().group;
                }
            }
            JamAct::Mute(i) | JamAct::Solo(i) => {
                let jam = &mut self.state.jam;
                let Some(l) = jam.session.layers.get_mut(usize::from(i)) else { return };
                if matches!(a, JamAct::Mute(_)) {
                    l.mute = !l.mute;
                } else {
                    l.solo = !l.solo;
                }
                let cmds = jam.session.mix_cmds();
                self.jam_send(cmds);
            }
            JamAct::Remove(i) => {
                let jam = &mut self.state.jam;
                let i = usize::from(i);
                let Some(slot) = jam.session.layers.get(i).map(|l| l.slot) else { return };
                let cmds = jam.session.remove_layer(i);
                if !cmds.is_empty() {
                    jam.pending.retain(|&s| s != slot);
                    jam.instrument = None;
                    self.jam_send(cmds);
                }
            }
        }
        self.damage_win(Win::Jam);
    }

    /// The tempo of the jam (20 to 300 BPM).
    fn jam_set_tempo(&mut self, bpm: f32) {
        let t = bpm.round().clamp(20.0, 300.0);
        self.state.jam.session.tempo = t;
        self.jam_send(vec![Cmd::Tempo(t)]);
        self.damage_win(Win::Jam);
    }

    /// The key of the keyboard picture the mouse holds (None: none): the one held before goes up.
    fn jam_mouse_key(&mut self, key: Option<(Row, u8)>, now: Instant) {
        let jam = &mut self.state.jam;
        if jam.mouse_key == key {
            return;
        }
        let mut cmds = Vec::new();
        if let Some((row, i)) = jam.mouse_key.take() {
            cmds.extend(jam.session.release(row, usize::from(i), now));
        }
        if let Some((row, i)) = key {
            cmds.extend(jam.session.press(row, usize::from(i), self.shift, now));
            jam.mouse_key = Some((row, i));
        }
        self.jam_send(cmds);
        self.damage_win(Win::Jam);
    }

    /// A drag that began in the window: a slider follows the mouse; a key held by the mouse gives way to the one under it.
    pub(crate) fn jam_drag(&mut self, x: f32, y: f32) {
        if self.state.jam.sliding.is_some() {
            self.jam_slide(x);
            return;
        }
        let under = self.top_hit(x, y).and_then(|h| match h.action {
            crate::app::Action::Jam(JamAct::Key(row, i)) => Some((row, i)),
            _ => None,
        });
        self.jam_mouse_key(under, Instant::now());
    }

    /// The drag ends: the key held by the mouse goes up.
    pub(crate) fn jam_mouse_up(&mut self) {
        self.state.jam.sliding = None;
        self.jam_mouse_key(None, Instant::now());
    }

    /// The slider being dragged takes the value under `x`.
    fn jam_slide(&mut self, x: f32) {
        let Some((sl, r)) = self.state.jam.sliding else { return };
        let v = if r.w > 1.0 { ((x - r.x) / r.w).clamp(0.0, 1.0) } else { 0.5 };
        // The sound's sliders snap to the preset's own in the middle.
        let v = if sl.bipolar() && (v - 0.5).abs() < 0.03 { 0.5 } else { v };
        self.jam_set_slider(sl, v);
    }

    /// Sets a slider (0..1).
    fn jam_set_slider(&mut self, sl: Slider, v: f32) {
        let v = v.clamp(0.0, 1.0);
        let jam = &mut self.state.jam;
        match sl {
            Slider::Human => {
                jam.session.human = v;
                self.jam_macros_all();
            }
            Slider::Swing => jam.session.swing = v / 2.0,
            Slider::Click => {
                jam.session.click = v;
                let level = v * 0.6;
                self.jam_send(vec![Cmd::Click(level)]);
            }
            Slider::Tone | Slider::Space | Slider::Echo | Slider::Drive => {
                let b = v * 2.0 - 1.0;
                let l = jam.session.layer_mut();
                match sl {
                    Slider::Tone => l.macros.tone = b,
                    Slider::Space => l.macros.space = b,
                    Slider::Echo => l.macros.echo = b,
                    _ => l.macros.drive = b,
                }
                let i = jam.session.current.min(jam.session.layers.len() - 1);
                let cmd = Cmd::Macros { layer: jam.session.layers[i].slot, macros: jam.session.macros(i) };
                self.jam_send(vec![cmd]);
            }
            Slider::Volume(i) => {
                let Some(l) = jam.session.layers.get_mut(usize::from(i)) else { return };
                l.volume = volume_db(v);
                let cmds = jam.session.mix_cmds();
                self.jam_send(cmds);
            }
        }
        self.damage_win(Win::Jam);
    }

    /// A notch of the wheel over a control: sliders a step, the tempo a BPM (Shift: 5), the octave and the loop's length
    /// a step.
    pub(crate) fn jam_wheel(&mut self, a: JamAct, d: f32) {
        if d == 0.0 {
            return;
        }
        let up = d > 0.0;
        let s = if up { 1i8 } else { -1 };
        match a {
            JamAct::Slider(sl) => {
                let v = sl.value(&self.state) + if up { 0.02 } else { -0.02 };
                self.jam_set_slider(sl, v);
            }
            JamAct::Tempo(_) | JamAct::TempoBox => self.jam_act(JamAct::Tempo(s)),
            JamAct::Octave(_) => self.jam_act(JamAct::Octave(s)),
            JamAct::Bars(_) => self.jam_act(JamAct::Bars(s)),
            JamAct::Root(r) => self.jam_act(JamAct::Root(((i32::from(r) + i32::from(s)).rem_euclid(12)) as u8)),
            _ => {}
        }
    }

    /// The window's menus: the scale (by family, in columns), the guitar tuning, the snap, the repeat of held keys, and
    /// the chords and how they play.
    fn jam_menu(&self, m: Menu) -> Vec<PItem> {
        let s = &self.state.jam.session;
        match m {
            Menu::Scale => {
                let mut items = Vec::new();
                let mut family = "";
                for (k, sc) in music::SCALES.iter().enumerate() {
                    if sc.family != family {
                        if matches!(sc.family, "Indian" | "Japanese") {
                            items.push(PItem::col());
                        }
                        items.push(PItem::head(sc.family));
                        family = sc.family;
                    }
                    let on = std::ptr::eq(s.scale, sc) || s.scale.id == sc.id;
                    items.push(PItem::new(sc.name, PCmd::Jam(JCmd::Scale(k as u8))).mark(Mark::Radio(on)).tip(format!("{}: {}", sc.name, sc.hint)));
                }
                items
            }
            Menu::Tuning => {
                let cur = s.layer().tuning;
                music::TUNINGS
                    .iter()
                    .enumerate()
                    .map(|(k, t)| PItem::new(t.name, PCmd::Jam(JCmd::Tuning(k as u8))).mark(Mark::Radio(t.id == cur)).tip("The strings' notes: the chords are voiced on them"))
                    .collect()
            }
            Menu::Snap => Snap::ALL
                .iter()
                .enumerate()
                .map(|(k, sn)| {
                    let tip = if *sn == Snap::Off { "Recorded notes stay exactly where they were played".to_string() } else { format!("Recorded notes move to the nearest {}", sn.name()) };
                    PItem::new(sn.name(), PCmd::Jam(JCmd::Snap(k as u8))).mark(Mark::Radio(s.snap == *sn)).tip(tip)
                })
                .collect(),
            Menu::Repeat => REPEATS
                .iter()
                .map(|&n| {
                    let tip = if n == 0 { "A held key plays once".to_string() } else { format!("A held key plays {n} times a beat, for drum rolls and tremolo") };
                    PItem::new(repeat_text(n), PCmd::Jam(JCmd::Repeat(n))).mark(Mark::Radio(s.layer().roll == n)).tip(tip)
                })
                .collect(),
            Menu::Chord => ChordKind::ALL
                .iter()
                .enumerate()
                .map(|(k, &c)| PItem::new(c.name(), PCmd::Jam(JCmd::Chord(k as u8))).mark(Mark::Radio(s.layer().chord == c)).tip(format!("{}: {}", c.name(), c.hint())))
                .collect(),
            Menu::Play => ChordPlay::ALL
                .iter()
                .enumerate()
                .map(|(k, &p)| PItem::new(p.name(), PCmd::Jam(JCmd::Play(k as u8))).mark(Mark::Radio(s.layer().play == p)).tip(format!("{}: {}", p.name(), p.hint())))
                .collect(),
        }
    }

    /// Something picked in one of the window's menus.
    pub(crate) fn jam_command(&mut self, c: JCmd) {
        let jam = &mut self.state.jam;
        match c {
            JCmd::Scale(k) => {
                if let Some(sc) = music::SCALES.get(usize::from(k)) {
                    jam.session.scale = sc;
                    self.state.message = Some(format!("Scale: {} \u{2013} {}", sc.name, sc.hint));
                }
            }
            JCmd::Tuning(k) => {
                if let Some(t) = music::TUNINGS.get(usize::from(k)) {
                    jam.session.layer_mut().tuning = t.id;
                }
            }
            JCmd::Snap(k) => {
                if let Some(&sn) = Snap::ALL.get(usize::from(k)) {
                    jam.session.snap = sn;
                }
            }
            JCmd::Repeat(n) => jam.session.layer_mut().roll = n,
            JCmd::Chord(k) => {
                if let Some(&c) = ChordKind::ALL.get(usize::from(k)) {
                    let l = jam.session.layer_mut();
                    l.chord = c;
                    let where_ = if l.chord_keys { "" } else { " The number row plays them; ` puts them on every key" };
                    self.state.message = Some(format!("Chords: {} \u{2013} {}.{where_}", c.name(), c.hint()));
                }
            }
            JCmd::Play(k) => {
                if let Some(&p) = ChordPlay::ALL.get(usize::from(k)) {
                    jam.session.layer_mut().play = p;
                    self.state.message = Some(format!("How chords play: {} \u{2013} {}", p.name(), p.hint()));
                }
            }
        }
        self.damage_win(Win::Jam);
    }

    /// A style picked: the jam is set up as it says. Layers with notes are replaced only after asking.
    fn jam_style(&mut self, i: usize) {
        use crate::dialog::{Answer, Kind, Msg, Then};
        let Some(st) = STYLES.get(i) else { return };
        if self.state.jam.session.has_notes() {
            let text = vec![
                ("Set the jam up in the style of ".to_string(), false),
                (st.name.to_string(), true),
                ("?\nIts band replaces your layers and the notes they recorded.".to_string(), false),
            ];
            self.show_msg(Msg::new(Kind::Question, "Lemon Jam", text, &[Answer::Yes, Answer::No], Then::JamStyle(i)));
            return;
        }
        self.jam_style_now(i);
    }

    /// Sets the jam up from style `i`: its tempo, key, scale and band.
    pub(crate) fn jam_style_now(&mut self, i: usize) {
        let Some(st) = STYLES.get(i) else { return };
        self.jam_release_all();
        let mut cmds = self.jam_end_take();
        let jam = &mut self.state.jam;
        cmds.extend(jam.session.apply_style(st));
        for k in 0..jam.session.layers.len() {
            cmds.extend(jam.session.layer_cmds(k));
        }
        jam.pending = jam.session.layers.iter().map(|l| l.slot).collect();
        jam.instrument = None;
        jam.group = jam.session.layer().preset().group;
        let band: Vec<&str> = jam.session.layers.iter().map(|l| l.preset().instrument).collect();
        let key = format!("{} {}", music::NOTE_NAMES[usize::from(jam.session.root % 12)], jam.session.scale.name);
        self.state.message = Some(format!("In the style of {}: {} BPM, {key}; layers: {}. Tab moves between them", st.name, st.tempo, band.join(", ")));
        self.jam_send(cmds);
        self.jam_make_pending();
        self.damage_win(Win::Jam);
    }

    /// Add to song: the layers that are heard and have notes go on the playlist at the song position. Each gets a
    /// channel played by the Lemon Jam instrument with its preset and sound (on a mixer insert of its own), and one new
    /// pattern holds all their notes, on a free track below the ones in use. An empty song takes the jam's tempo. One
    /// undo step (`JamAct::AddToSong`). What it says.
    fn jam_to_song(&mut self) -> String {
        use os_model::{ChannelKind, Clip, ClipSource, Note, Pattern, PluginRef};
        let jam = &self.state.jam;
        let layers: Vec<(usize, Vec<lemon_jam::jam::Note>)> = jam.session.song_layers().into_iter().map(|(i, n)| (i, n.to_vec())).collect();
        if layers.is_empty() {
            return "Record something first: Add to song puts the layers you recorded on the playlist".into();
        }
        let loop_ticks = jam.session.loop_ticks();
        let tempo = jam.session.tempo;
        let style = jam.session.style;
        let made: Vec<(String, Vec<u8>)> = layers
            .iter()
            .map(|(i, _)| {
                let l = &jam.session.layers[*i];
                let p = l.preset();
                let macros = jam.session.macros(*i);
                (format!("{} ({})", p.instrument, p.name), lemon_jam::state_for(l.preset, &macros))
            })
            .collect();
        let volumes: Vec<f32> = layers.iter().map(|(i, _)| jam.session.layers[*i].volume).collect();
        let s = &mut self.state;
        let empty_song = s.project.arrangements.iter().all(|a| a.clips.is_empty()) && s.project.patterns.iter().all(|p| p.notes.is_empty());
        if empty_song {
            s.tempo = f64::from(tempo).clamp(10.0, 522.0);
        }
        let ppq = u32::from(s.project.ppq.max(1));
        let to_ppq = |t: u32| (u64::from(t) * u64::from(ppq) / u64::from(JAM_PPQ)) as u32;
        let path = os_clap::standard_dirs().into_iter().next().map(|d| d.join(format!("{}.clap", crate::plugins::LEMON_JAM))).unwrap_or_default();
        let mut notes = Vec::new();
        let mut names = Vec::new();
        for (((_, layer_notes), (name, state)), db) in layers.iter().zip(made).zip(volumes) {
            let row = crate::app::add_channel(&mut s.project);
            let name = crate::playlist::unique_channel_name(s, &name);
            let ch = &mut s.project.channels[row];
            ch.kind = ChannelKind::Plugin;
            ch.name = Some(name.clone());
            ch.sample_path = None;
            // The channel's volume carries the layer's level (0.78 is the channel default, 0 dB).
            ch.volume = (0.78125 * 10f32.powf(db / 20.0)).clamp(0.0, 1.0) as _;
            let r = PluginRef {
                format: "CLAP".into(),
                id: String::new(),
                name: crate::plugins::LEMON_JAM.into(),
                vendor: "Lemon Studio".into(),
                path: path.to_string_lossy().into_owned(),
                state,
            };
            ch.plugin_state = Some(os_flp::wrapper::encode(None, &r));
            ch.plugin = Some(os_flp::wrapper::WRAPPER.into());
            let channel = ch.index;
            for n in layer_notes {
                let start = to_ppq(n.start);
                let len = to_ppq(n.len).max(1);
                let velocity = (n.vel * 127.0).round().clamp(1.0, 127.0) as u8;
                notes.push(Note { length: len, key: u16::from(n.key), velocity, ..Note::step(channel, start) });
            }
            names.push(name);
        }
        notes.sort_by_key(|n| (n.position, n.channel, n.key));
        let number = s.project.patterns.iter().map(|p| p.number).max().unwrap_or(0) + 1;
        let base = match style.and_then(lemon_jam::styles::style) {
            Some(st) => format!("Jam: {}", st.name),
            None => "Jam".to_string(),
        };
        let taken = |n: &str| s.project.patterns.iter().any(|p| p.name.as_deref() == Some(n));
        let name = if taken(&base) { (2..).map(|k| format!("{base} #{k}")).find(|n| !taken(n)).unwrap_or(base) } else { base };
        let length = to_ppq(loop_ticks);
        s.project.patterns.push(Pattern { number, name: Some(name.clone()), notes, length: Some(length), ..Pattern::default() });
        let at = s.playlist.pos;
        let track = crate::playlist::track_after_used(s);
        let track = crate::playlist::free_track(s, track, at, at + length);
        let arr = crate::playlist::arr_mut(s);
        let k = arr.clips.partition_point(|c| c.position <= at);
        arr.clips.insert(k, Clip::new(at, length, track, ClipSource::Pattern(number)));
        s.pattern = number;
        s.piano.dirty = true;
        self.invalidate();
        let bar = {
            let (beats, _) = self.state.project.bar();
            let bar_ticks = (ppq * u32::from(beats.max(1))).max(1);
            at / bar_ticks + 1
        };
        let tempo_note = if empty_song {
            format!("; the song takes the jam's {tempo} BPM")
        } else if (self.state.tempo - f64::from(tempo)).abs() > 0.5 {
            format!("; it plays at the song's {} BPM", self.state.tempo)
        } else {
            String::new()
        };
        format!("Added \"{name}\" at bar {bar}, track {}: {}{tempo_note}", track + 1, names.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{test_project, Action};
    use os_ui::{Canvas, Rect};

    fn hit_rect(app: &App, a: &Action) -> Rect {
        app.hits.iter().rev().find(|h| &h.action == a).map(|h| h.rect).unwrap_or_else(|| panic!("no hit for {a:?}"))
    }

    fn hint(app: &App, a: &Action) -> String {
        app.hits.iter().rev().find(|h| &h.action == a).map(|h| h.hint.to_string()).unwrap_or_default()
    }

    fn click(app: &mut App, a: &Action) {
        let r = hit_rect(app, a);
        app.mouse_move(r.cx(), r.cy());
        app.mouse_down();
        app.mouse_up();
    }

    /// Physical keys map to the keyboard picture by place; volume places and levels go both ways.
    #[test]
    fn keys_and_levels() {
        assert_eq!(key_place(KeyCode::KeyA), Some((Row::Home, 0)));
        assert_eq!(key_place(KeyCode::Quote), Some((Row::Home, 10)));
        assert_eq!(key_place(KeyCode::Digit0), Some((Row::Number, 9)));
        assert_eq!(key_place(KeyCode::BracketRight), Some((Row::Top, 11)));
        assert_eq!(key_place(KeyCode::Slash), Some((Row::Bottom, 9)));
        assert_eq!(key_place(KeyCode::Space), None);
        assert_eq!(key_cap(Row::Home, 3), "F");
        assert!((volume_db(volume_pos(0.0))).abs() < 0.01);
        assert!((volume_db(volume_pos(-12.0)) + 12.0).abs() < 0.01);
        assert!((volume_db(1.0) - 6.02).abs() < 0.05);
        assert_eq!(db_text(-80.0), "Off");
        // Every family has instruments, every instrument presets.
        for g in Group::ALL {
            let list = instruments_of(g);
            assert!(!list.is_empty(), "{g:?}");
            assert!(list.iter().all(|(n, p)| !p.is_empty() && presets_of(n) == *p));
        }
    }

    /// The Jam window with a band in it and notes in its layers, then its Styles tab, then chords on every key with the
    /// drone and the film sounds, in both skins, for looking at: `OS_JAM_SHOT=<folder>` writes `jam_<skin>.png`,
    /// `jam_<skin>_styles.png` and `jam_<skin>_chords.png` there.
    #[test]
    fn jam_shot() {
        let Some(out) = std::env::var_os("OS_JAM_SHOT") else { return };
        let out = std::path::PathBuf::from(out);
        let Ok(mut c) = Canvas::new(1600, 900, 1.0) else { return };
        for design in [os_theme::design::Design::Lemon, os_theme::design::Design::Citrus] {
            let mut app = App::new(None);
            app.set_design(design, false);
            app.state.project = test_project();
            app.paint(&mut c, None);
            app.toggle_jam();
            app.jam_style_now(0);
            let beat = u32::from(JAM_PPQ);
            for (k, l) in app.state.jam.session.layers.iter_mut().enumerate() {
                l.notes = (0..8u32).map(|i| lemon_jam::jam::Note { start: i * beat * 2 + (k as u32 % 2) * beat, len: beat, key: 52 + 3 * k as u8 + (i % 4) as u8 * 2, vel: 0.5 + 0.06 * i as f32 }).collect();
            }
            app.jam_key(KeyCode::KeyD, true, false, false);
            app.invalidate();
            app.paint(&mut c, None);
            c.pixmap.save_png(out.join(format!("jam_{}.png", design.name()))).unwrap();
            app.jam_key(KeyCode::KeyD, false, false, false);
            app.jam_act(JamAct::Layer(3));
            app.jam_key(KeyCode::KeyF, true, false, false);
            app.state.jam.styles = true;
            app.invalidate();
            app.paint(&mut c, None);
            c.pixmap.save_png(out.join(format!("jam_{}_styles.png", design.name()))).unwrap();
            app.jam_key(KeyCode::KeyF, false, false, false);
            app.state.jam.styles = false;
            app.jam_act(JamAct::Layer(2));
            app.jam_act(JamAct::ChordKeys);
            app.jam_act(JamAct::Drone);
            app.jam_act(JamAct::Group(Group::ALL.iter().position(|&g| g == Group::Cinematic).unwrap() as u8));
            app.jam_key(KeyCode::KeyH, true, false, false);
            app.invalidate();
            app.paint(&mut c, None);
            c.pixmap.save_png(out.join(format!("jam_{}_chords.png", design.name()))).unwrap();
            app.jam_key(KeyCode::KeyH, false, false, false);
            app.close_jam();
        }
    }

    /// On a computer with an output device: the jam's sound plays on it at the device's rate, a key is heard, the loop
    /// runs, the sound comes back after the device fails, and a closed window is no longer played. Plays one quiet
    /// piano note: `cargo test -p os-app --bin lemonstudio --release jam_on_the_device -- --ignored`.
    #[test]
    #[ignore]
    fn jam_on_the_device() {
        let wait = |app: &mut App, ms: u64, done: &dyn Fn(&App) -> bool| -> bool {
            let end = Instant::now() + Duration::from_millis(ms);
            while Instant::now() < end {
                app.jam_tick(Instant::now());
                if done(app) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            false
        };
        let mut app = App::new(None);
        app.state.project = test_project();
        app.toggle_jam();
        let opened = wait(&mut app, 5000, &|a| a.state.jam.link.as_ref().is_some_and(|l| l.rate().is_some() && l.blocks() > 10));
        assert!(opened, "the output device plays the jam's sound (device: {:?})", app.transport.opened());
        let link = app.state.jam.link.clone().unwrap();
        eprintln!("device: {:?}, rate {:?}", app.transport.opened().map(|d| d.name), link.rate());
        // Quiet, without the metronome.
        let jam = &mut app.state.jam;
        jam.session.metronome = false;
        jam.session.layers[0].volume = -18.0;
        let mut cmds = jam.session.global_cmds();
        cmds.extend(jam.session.layer_cmds(0));
        app.jam_send(cmds);
        assert!(wait(&mut app, 3000, &|a| a.state.jam.pending.is_empty()), "the instruments are made at the device's rate");

        // A key is heard.
        assert!(app.jam_key(KeyCode::KeyA, true, false, false));
        assert!(wait(&mut app, 2000, &|a| a.state.jam.level > 0.0), "the key is heard");
        eprintln!("level after a key: {:.3}", app.state.jam.level);
        app.jam_key(KeyCode::KeyA, false, false, false);

        // The loop runs, and stops.
        app.jam_act(JamAct::Play);
        assert!(wait(&mut app, 2000, &|a| a.state.jam.position().is_some_and(|p| p > f64::from(JAM_PPQ))), "the loop runs past its first beat");
        app.jam_act(JamAct::Play);
        assert!(wait(&mut app, 1000, &|a| !a.state.jam.playing()), "the loop stops");

        // The device fails: the jam plays again (the same sound, or one made again by the watchdog).
        let b = link.blocks();
        app.transport.fail_device();
        let again = |a: &App| a.state.jam.link.as_ref().is_some_and(|l| if Arc::ptr_eq(l, &link) { l.blocks() > b + 50 } else { l.blocks() > 20 });
        assert!(wait(&mut app, 10_000, &again), "the jam plays again after the device failed");
        eprintln!("made again: {}", !Arc::ptr_eq(app.state.jam.link.as_ref().unwrap(), &link));

        // Closed, it is no longer played.
        let link = app.state.jam.link.clone().unwrap();
        app.close_jam();
        assert!(link.closed() && app.state.jam.link.is_none());
        std::thread::sleep(Duration::from_millis(200));
        let b = link.blocks();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(link.blocks(), b, "a closed jam is no longer played");
    }

    /// The toolbar button, VIEW and Alt+J open it; every control has a tooltip; the home row plays the scale and Add to
    /// song puts what was recorded on the playlist, one channel a layer, in one undo step.
    #[test]
    fn opens_plays_and_adds_to_song() {
        let Ok(mut c) = Canvas::new(1920, 1080, 1.0) else { return };
        let mut app = App::new(None);
        app.state.project = test_project();
        app.paint(&mut c, None);
        let b = hit_rect(&app, &Action::ToggleWin(Win::Jam));
        assert_eq!(hint(&app, &Action::ToggleWin(Win::Jam)), "Show or hide Lemon Jam, the easy instrument player (Alt+J)");
        app.mouse_move(b.cx(), b.cy());
        app.mouse_down();
        app.mouse_up();
        assert!(app.state.shown(Win::Jam) && app.state.in_front(Win::Jam));
        let i = (0..).map_while(|i| crate::views::menus::item_at(crate::views::menus::VIEW, i)).position(|it| it.label == "Lemon Jam").expect("VIEW entry");
        assert!(crate::views::menus::works(crate::views::menus::VIEW, crate::views::menus::item_at(crate::views::menus::VIEW, i).unwrap()));
        app.paint(&mut c, None);

        // Every control of the window says what it does.
        let silent: Vec<String> = app.hits.iter().filter(|h| h.win == Some(Win::Jam) && h.hint.is_empty() && !matches!(h.action, Action::Swallow | Action::WinDrag(_))).map(|h| format!("{:?}", h.action)).collect();
        assert!(silent.is_empty(), "controls without a tooltip: {silent:?}");
        assert!(hint(&app, &Action::Jam(JamAct::Key(Row::Home, 0))).contains("press A"), "{}", hint(&app, &Action::Jam(JamAct::Key(Row::Home, 0))));
        assert!(hint(&app, &Action::Jam(JamAct::Play)).contains("Space"));
        assert!(hint(&app, &Action::Jam(JamAct::Record)).contains("Enter"));

        // The home row plays C major from C5 on the piano; D is the next key.
        assert!(app.jam_key(KeyCode::KeyS, true, false, false));
        assert_eq!(app.state.jam.session.held_keys().collect::<Vec<_>>(), vec![(Row::Home, 1)]);
        assert!(app.jam_key(KeyCode::KeyS, false, false, false));
        assert_eq!(app.state.jam.session.held_keys().count(), 0);
        // Ctrl and Alt combinations stay shortcuts.
        assert!(!app.jam_key(KeyCode::KeyS, true, true, false));

        // The key D and Dorian; a preset from the browser.
        click(&mut app, &Action::Jam(JamAct::Root(2)));
        assert_eq!(app.state.jam.session.root, 2);
        app.jam_command(JCmd::Scale(5));
        assert_eq!(app.state.jam.session.scale.id, "dorian");
        app.paint(&mut c, None);
        let guitar = catalog::find("electric-crunch").unwrap();
        click(&mut app, &Action::Jam(JamAct::Group(Group::ALL.iter().position(|&g| g == Group::Guitars).unwrap() as u8)));
        app.paint(&mut c, None);
        click(&mut app, &Action::Jam(JamAct::Instrument(presets_of("Electric guitar")[0] as u16)));
        app.paint(&mut c, None);
        click(&mut app, &Action::Jam(JamAct::Preset(guitar as u16)));
        assert_eq!(app.state.jam.session.layer().preset, guitar);
        app.paint(&mut c, None);
        assert!(hint(&app, &Action::Jam(JamAct::Menu(Menu::Tuning))).contains("Tuning"));

        // Notes as a take leaves them, then Add to song.
        let before = app.state.project.channels.len();
        let patterns = app.state.project.patterns.len();
        app.state.jam.session.layers[0].notes = vec![
            lemon_jam::jam::Note { start: 0, len: 48, key: 62, vel: 0.8 },
            lemon_jam::jam::Note { start: 96, len: 48, key: 65, vel: 0.8 },
        ];
        app.paint(&mut c, None);
        click(&mut app, &Action::Jam(JamAct::AddToSong));
        let p = &app.state.project;
        assert_eq!(p.channels.len(), before + 1, "a channel for the layer");
        let ch = p.channels.last().unwrap();
        assert_eq!(ch.plugin.as_deref(), Some(os_flp::wrapper::WRAPPER));
        let r = crate::project_plugins::wrapped_channel(ch).expect("wrapped");
        assert_eq!(r.name, crate::plugins::LEMON_JAM);
        assert!(ch.name.as_deref().unwrap_or("").starts_with("Electric guitar"));
        assert_eq!(p.patterns.len(), patterns + 1);
        let pat = p.patterns.last().unwrap();
        assert_eq!(pat.notes.len(), 2);
        assert!(pat.notes.iter().all(|n| n.channel == ch.index));
        assert_eq!(pat.notes[1].position, 96 * u32::from(p.ppq) / JAM_PPQ);
        assert!(p.arrangements.iter().any(|a| a.clips.iter().any(|c| c.source == os_model::ClipSource::Pattern(pat.number))));
        // One undo step takes it all back.
        app.undo_key(false);
        assert_eq!(app.state.project.channels.len(), before);
        assert_eq!(app.state.project.patterns.len(), patterns);

        // Alt+J closes it while it is in front; its sound goes with it.
        app.key(&winit::keyboard::Key::Character("j".into()), false, true);
        assert!(!app.state.shown(Win::Jam));
        assert!(app.state.jam.link.is_none());
    }

    /// A key of the computer keyboard pressed and let go while the window is in front.
    fn tap(app: &mut App, code: KeyCode) {
        assert!(app.jam_key(code, true, false, false), "{code:?} is taken");
        app.jam_key(code, false, false, false);
    }

    /// The chord keys (` and their button) put a chord of the key on every letter key, as the chord menus say; bagpipes
    /// drone from the first key, the drone follows the key and \ stops it; instruments that can't say why.
    #[test]
    fn chord_keys_and_the_drone() {
        let Ok(mut c) = Canvas::new(1920, 1080, 1.0) else { return };
        let mut app = App::new(None);
        app.state.project = test_project();
        app.toggle_jam();
        app.paint(&mut c, None);
        let tip = hint(&app, &Action::Jam(JamAct::ChordKeys));
        assert!(tip.contains("press `") && tip.contains("A, G, H, F"), "{tip}");
        assert!(hint(&app, &Action::Jam(JamAct::Drone)).contains("press \\"));
        assert!(hint(&app, &Action::Jam(JamAct::Menu(Menu::Chord))).starts_with("Chords: Triads"));
        assert!(hint(&app, &Action::Jam(JamAct::Menu(Menu::Play))).starts_with("How chords play: Together"));

        // ` and the home row plays C major's chords: A is C, G is G, H is A minor.
        tap(&mut app, KeyCode::Backquote);
        let ses = &app.state.jam.session;
        assert!(ses.layer().chord_keys);
        assert_eq!([ses.label(0, Row::Home, 0), ses.label(0, Row::Home, 4), ses.label(0, Row::Home, 5)], ["C", "G", "Am"]);
        app.paint(&mut c, None);
        let a = hint(&app, &Action::Jam(JamAct::Key(Row::Home, 0)));
        assert!(a.starts_with("C chord (") && a.contains("the key's own chord") && a.contains("press A"), "{a}");
        // Sevenths, as arpeggios: a key held plays its chord.
        app.jam_command(JCmd::Chord(1));
        app.jam_command(JCmd::Play(3));
        let ses = &app.state.jam.session;
        assert_eq!((ses.label(0, Row::Home, 0).as_str(), ses.layer().play), ("Cmaj7", ChordPlay::Arp16));
        assert!(app.jam_key(KeyCode::KeyS, true, false, false));
        assert_eq!(app.state.jam.session.held_keys().collect::<Vec<_>>(), vec![(Row::Home, 1)]);
        app.jam_key(KeyCode::KeyS, false, false, false);
        assert_eq!(app.state.jam.session.held_keys().count(), 0);
        // ` again: single notes.
        tap(&mut app, KeyCode::Backquote);
        assert_eq!(app.state.jam.session.keys_of(0, Row::Home, 0), vec![60]);

        // Bagpipes drone from the first key, low on the key's root, and go on after it.
        app.jam_act(JamAct::Preset(catalog::find("bagpipes-highland").unwrap() as u16));
        assert!(app.state.jam.session.layer().drone && !app.state.jam.session.droning(0));
        tap(&mut app, KeyCode::KeyA);
        assert!(app.state.jam.session.droning(0), "the drone goes on after the key");
        assert!(app.state.jam.session.drone_keys(0).iter().all(|k| k % 12 == 0));
        // It follows the key; \ stops it.
        click(&mut app, &Action::Jam(JamAct::Root(2)));
        app.paint(&mut c, None);
        assert!(hint(&app, &Action::Jam(JamAct::Drone)).starts_with("Drone on: a low D"), "{}", hint(&app, &Action::Jam(JamAct::Drone)));
        tap(&mut app, KeyCode::Backslash);
        assert!(!app.state.jam.session.droning(0) && !app.state.jam.session.layer().drone);
        // The chanter plays one note at a time: no chords, and the chord controls say why.
        app.paint(&mut c, None);
        assert!(app.hits.iter().any(|h| h.hint.starts_with("Bagpipes: one note at a time, so no chords")));
        tap(&mut app, KeyCode::Backquote);
        assert!(!app.state.jam.session.layer().chord_keys);
        // A flute can't drone either; drums neither play chords nor drone.
        app.jam_act(JamAct::Preset(catalog::find("flute").unwrap() as u16));
        app.paint(&mut c, None);
        assert!(app.hits.iter().any(|h| h.hint.starts_with("Flute: one note at a time, so no drone")));
        app.jam_act(JamAct::Preset(catalog::find("kit-rock").unwrap() as u16));
        app.paint(&mut c, None);
        assert!(app.hits.iter().any(|h| h.hint.starts_with("Drum kit: each key plays a sound of its own, so no chords")));
        tap(&mut app, KeyCode::Backslash);
        assert!(!app.state.jam.session.droning(0));
    }

    /// Every family's name fits its button.
    #[test]
    fn family_names_fit_their_buttons() {
        let Ok(mut c) = Canvas::new(64, 64, 1.0) else { return };
        for g in Group::ALL {
            let w = c.text_width(os_ui::Font::new(13), group_short(g));
            assert!(w <= 54.0, "{g:?}: {} is {w} wide", group_short(g));
        }
    }
}
