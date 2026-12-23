// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Lemon Jam: an easy instrument player. Eighty-one instruments with 199 presets (drums, keys, guitars, basses,
//! strings, winds, brass, synths, bells, instruments from around the world, voices and film sounds), played in key
//! from the computer keyboard in Lemon Studio's Jam window (single notes, or chords on every key, over a drone if
//! wanted), layered round a loop, and then put in the song, where each layer plays through this plugin.
//!
//! The plugin plays one preset with six controls: Tone, Space, Echo, Drive, Breath and Human.

#![allow(semicolon_in_expressions_from_non_local_macros)]

pub mod catalog;
pub mod dsp;
pub mod jam;
pub mod music;
pub mod session;
pub mod styles;

use std::num::NonZeroU32;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use lemon_small_fx::editor::FxEditor;
use lemon_small_fx::params::{self, leading_number, FxParams};
use lemon_small_fx::{Card, Control, Display, Mark, Setting, Shared, Spec, MAX};
use nih_plug::prelude::*;
use os_theme::design::lemon as brand;
use os_ui::kit::lemon::plug;
use os_ui::{Canvas, Font, Rect};

use crate::catalog::PRESETS;
use crate::dsp::{Macros, Synth};

/// The settings, in their saved order.
pub const SOUND: usize = 0;
pub const TONE: usize = 1;
pub const SPACE: usize = 2;
pub const ECHO: usize = 3;
pub const DRIVE: usize = 4;
pub const BREATH: usize = 5;
pub const HUMAN: usize = 6;

/// The preset a new instance plays (the concert grand).
const FIRST: i32 = 16;

const fn knob(id: &'static str, name: &'static str) -> Setting {
    Setting { id, name, range: (0, 100), start: 50, magnet: Some(50) }
}

pub const SETTINGS: [Setting; 7] = [
    Setting { id: "sound", name: "Sound", range: (0, PRESETS.len() as i32 - 1), start: FIRST, magnet: None },
    knob("tone", "Tone"),
    knob("space", "Space"),
    knob("echo", "Echo"),
    knob("drive", "Drive"),
    knob("breath", "Breath"),
    knob("human", "Human"),
];

const CARDS: [Card; 2] =
    [Card { x0: 8.0, x1: 512.0, y0: 28.0, y1: 132.0, heading: "SOUND" }, Card { x0: 8.0, x1: 512.0, y0: 150.0, y1: 242.0, heading: "CHARACTER" }];

const fn small(id: &'static str, i: usize, caption: &'static str) -> Control {
    Control::Knob { id, cx: 8.0 + 84.0 * (i as f32 + 0.5), cy: 194.0, r: 18.0, caption, bipolar: true }
}

const CONTROLS: [Control; 7] = [
    Control::Knob { id: "sound", cx: 452.0, cy: 84.0, r: 26.0, caption: "PRESET", bipolar: false },
    small("tone", 0, "TONE"),
    small("space", 1, "SPACE"),
    small("echo", 2, "ECHO"),
    small("drive", 3, "DRIVE"),
    small("breath", 4, "BREATH"),
    small("human", 5, "HUMAN"),
];

pub const SPEC: &Spec = &Spec {
    name: "Lemon Jam",
    word: "JAM",
    about: "Lemon Studio's easy instrument player",
    settings: &SETTINGS,
    version: Some(1),
    any_version: false,
    fields: &[],
    tail: &[],
    blank: None,
    locate: None,
    size: (520, 280),
    cards: &CARDS,
    controls: &CONTROLS,
    display: Some(Display { r: Rect::new(16.0, 36.0, 372.0, 88.0), draw: picture }),
    mark: Mark { x: 512.0, y: 261.0, anchor: 1.0, stacked: false },
    hint: Some(Rect::new(8.0, 250.0, 504.0, 22.0)),
    labels: &[],
    text,
    parse,
    sound: silent,
    rings: true,
};

/// A preset's name, or a control's amount around the preset's own ("+20%").
fn text(k: usize, v: i32) -> String {
    match k {
        SOUND => {
            let p = catalog::preset(v.max(0) as usize);
            format!("{} ({})", p.name, p.instrument)
        }
        _ if v == 50 => "As the preset".into(),
        _ => format!("{:+}%", (v - 50) * 2),
    }
}

fn parse(k: usize, s: &str) -> Option<i32> {
    let low = s.trim().to_ascii_lowercase();
    if k == SOUND {
        let found = PRESETS.iter().position(|p| p.id == low || p.name.to_ascii_lowercase() == low).or_else(|| {
            PRESETS.iter().position(|p| !low.is_empty() && (p.name.to_ascii_lowercase().contains(&low) || p.instrument.to_ascii_lowercase().contains(&low)))
        });
        return found.map(|i| i as i32).or_else(|| leading_number(&low).map(|x| (x.round() as i32).clamp(0, PRESETS.len() as i32 - 1)));
    }
    if low.starts_with("as") {
        return Some(50);
    }
    leading_number(&low).map(|x| (50.0 + x / 2.0).round().clamp(0.0, 100.0) as i32)
}

/// The well: the preset's family, its name, its instrument and what it sounds like.
fn picture(c: &mut Canvas, r: Rect, v: &[i32]) {
    let label = Font::new(10).bold();
    let big = Font::condensed(26, 0).bold();
    let small = Font::new(11);
    let p = catalog::preset(v[SOUND].max(0) as usize);
    let (x, w) = (r.x + 12.0, r.w - 24.0);
    let lh = c.line_height(label);
    c.text(label, x, r.y + 8.0, plug::DIM, &p.group.name().to_uppercase());
    c.text_clip(big, x, r.y + 10.0 + lh, w, brand::MAIN, p.name);
    let bh = c.line_height(big);
    c.text_clip(small, x, r.y + 12.0 + lh + bh, w, plug::DIM, &format!("{}: {}", p.instrument, p.hint));
}

/// The plugin makes its own sound; the editor never asks for an effect's.
fn silent(_rate: u32, _v: &[i32]) -> Box<dyn lemon_small_fx::Sound> {
    struct Silent;
    impl lemon_small_fx::Sound for Silent {
        fn set(&mut self, _v: &[i32]) {}
        fn set_sample_rate(&mut self, _rate: u32) {}
        fn reset(&mut self) {}
        fn process(&mut self, _l: &mut [f32], _r: &mut [f32]) {}
    }
    Box::new(Silent)
}

/// The macros of a plugin's settings.
pub fn macros_of(v: &[i32]) -> Macros {
    let m = |k: usize| v.get(k).map_or(0.5, |x| *x as f32 / 100.0);
    Macros { tone: m(TONE), space: m(SPACE), echo: m(ECHO), drive: m(DRIVE), breath: m(BREATH), human: m(HUMAN) }
}

/// The plugin's saved state for a preset played with `macros` (how a jam's layer goes into the song).
pub fn state_for(preset: usize, macros: &Macros) -> Vec<u8> {
    let mut raw = params::default_state(SPEC);
    let pct = |x: f32| (x.clamp(0.0, 1.0) * 100.0).round() as i32;
    let vals = [preset as i32, pct(macros.tone), pct(macros.space), pct(macros.echo), pct(macros.drive), pct(macros.breath), pct(macros.human)];
    for (k, v) in vals.into_iter().enumerate() {
        params::set_setting(SPEC, &mut raw, k, v);
    }
    params::plugin_state_from_fl(SPEC, &raw)
}

pub struct LemonJam {
    params: Arc<FxParams>,
    shared: Arc<Shared>,
    synth: Option<Box<Synth>>,
    /// The preset the synth plays.
    playing: usize,
    raw: Vec<u8>,
    raw_seen: u64,
    rate: f32,
    tempo: f32,
}

impl Default for LemonJam {
    fn default() -> Self {
        LemonJam {
            params: Arc::new(FxParams::new(SPEC)),
            shared: Arc::new(Shared::default()),
            synth: None,
            playing: usize::MAX,
            raw: params::default_state(SPEC),
            raw_seen: u64::MAX,
            rate: 48_000.0,
            tempo: 120.0,
        }
    }
}

impl LemonJam {
    /// The settings (never blocks: keeps the last saved state while the editor writes one).
    fn settings(&mut self) -> [i32; MAX] {
        let v = self.params.raw_version.load(Ordering::Acquire);
        if v != self.raw_seen
            && let Ok(b) = self.params.raw.try_read()
        {
            self.raw.clone_from(&b);
            self.raw_seen = v;
        }
        self.params.settings(&self.raw)
    }

    /// The synth for preset `i` (made anew when the preset changes).
    fn ensure(&mut self, i: usize) {
        let i = i.min(PRESETS.len() - 1);
        if self.playing != i || self.synth.is_none() {
            let mut s = Box::new(Synth::new(&catalog::preset(i).tuned(), self.rate, self.tempo));
            s.seed(0x7A11 ^ i as u32);
            self.synth = Some(s);
            self.playing = i;
        }
    }
}

impl Plugin for LemonJam {
    const NAME: &'static str = "Lemon Jam";
    const VENDOR: &'static str = "Lemon Studio";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] =
        &[AudioIOLayout { main_input_channels: None, main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(FxEditor::new(SPEC, self.params.clone(), self.shared.clone())))
    }

    fn initialize(&mut self, _layout: &AudioIOLayout, config: &BufferConfig, _ctx: &mut impl InitContext<Self>) -> bool {
        // The recordings decoded on a thread of their own from now, so that a sound chosen while playing (on the audio
        // thread) finds its recordings ready rather than decoding them there.
        crate::dsp::sampler::load_all_soon();
        self.rate = config.sample_rate.max(8000.0);
        self.shared.rate.store(self.rate.round() as u32, Ordering::Relaxed);
        self.raw_seen = u64::MAX;
        let v = self.settings();
        self.synth = None;
        self.ensure(v[SOUND].max(0) as usize);
        true
    }

    fn reset(&mut self) {
        if let Some(s) = self.synth.as_deref_mut() {
            s.kill();
        }
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, ctx: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let v = self.settings();
        if let Some(t) = ctx.transport().tempo {
            self.tempo = t as f32;
        }
        self.ensure(v[SOUND].max(0) as usize);
        let tempo = self.tempo;
        let len = buffer.samples();
        let out = buffer.as_slice();
        for ch in out.iter_mut() {
            ch.fill(0.0);
        }
        let Some(synth) = self.synth.as_deref_mut() else { return ProcessStatus::Normal };
        synth.set_tempo(tempo);
        synth.set_macros(&macros_of(&v));
        if out.len() < 2 {
            return ProcessStatus::Normal;
        }
        let (left, right) = out.split_at_mut(1);
        let (l, r) = (&mut left[0], &mut right[0]);
        let mut at = 0;
        while let Some(ev) = ctx.next_event() {
            let t = (ev.timing() as usize).min(len);
            if t > at {
                synth.render(&mut l[at..t], &mut r[at..t]);
                at = t;
            }
            match ev {
                NoteEvent::NoteOn { note, velocity, .. } => synth.note_on(note, velocity),
                NoteEvent::NoteOff { note, .. } | NoteEvent::Choke { note, .. } => synth.note_off(note),
                // ±2 semitones.
                NoteEvent::MidiPitchBend { value, .. } => synth.set_bend((value * 2.0 - 1.0) * 2.0),
                NoteEvent::MidiCC { cc: 64, value, .. } => synth.sustain(value >= 0.5),
                NoteEvent::MidiCC { cc: 120, .. } => synth.kill(),
                NoteEvent::MidiCC { cc: 123, .. } => synth.all_off(),
                _ => {}
            }
        }
        if at < len {
            synth.render(&mut l[at..len], &mut r[at..len]);
        }
        if synth.active() { ProcessStatus::KeepAlive } else { ProcessStatus::Normal }
    }
}

impl ClapPlugin for LemonJam {
    const CLAP_ID: &'static str = "org.openstudio.lemon-jam";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Lemon Studio's easy instrument player");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}

impl Vst3Plugin for LemonJam {
    const VST3_CLASS_ID: [u8; 16] = *b"LemonStudioJam!!";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

// Built as a plugin module: the C entry points hosts look for. Linked into Lemon Studio (`linked` feature): only the
// symbol-free table, so several Lemon plugins fit in one program.
#[cfg(not(feature = "linked"))]
nih_export_clap!(LemonJam);
#[cfg(not(feature = "linked"))]
nih_export_vst3!(LemonJam);
os_plugkit::linked_clap_entry!(LemonJam);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_instance_plays_the_grand_piano() {
        assert_eq!(catalog::find("piano-grand"), Some(FIRST as usize));
    }

    #[test]
    fn a_layers_state_reads_back() {
        let m = Macros { tone: 0.3, space: 0.8, ..Macros::NEUTRAL };
        let blob = state_for(42, &m);
        let raw = params::fl_from_plugin_state(SPEC, &blob).expect("a state");
        let v = params::values_of(SPEC, &raw);
        assert_eq!(v[SOUND], 42);
        assert_eq!(v[TONE], 30);
        assert_eq!(v[SPACE], 80);
        assert_eq!(v[HUMAN], 50);
        let back = macros_of(&v);
        assert!((back.space - 0.8).abs() < 1e-6);
    }

    #[test]
    fn values_read_and_type_in() {
        assert_eq!(text(TONE, 50), "As the preset");
        assert_eq!(text(TONE, 60), "+20%");
        assert_eq!(parse(TONE, "+20%"), Some(60));
        assert_eq!(parse(SOUND, "flute"), catalog::find("flute").map(|i| i as i32));
        assert!(text(SOUND, FIRST).starts_with("Concert grand"));
    }
}
