// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Every instrument Lemon Jam plays and its presets.
//!
//! A song keeps a preset by its place in `PRESETS`, so presets are only ever added at the end of the list (never
//! removed or moved); the instrument list a player sees is sorted by family whatever the order here.

use crate::dsp::analog::{Analog, Filter};
use crate::dsp::core::{Adsr, Wave};
use crate::dsp::fm::{Algo, Fm, Op};
use crate::dsp::formant::{self, Formant};
use crate::dsp::fx::{Drive, FX};
use crate::dsp::modal::{self, Modal};
use crate::dsp::organ::Organ;
use crate::dsp::piano::Piano;
use crate::dsp::pluck::{self, Excite, Pluck};
use crate::dsp::{Engine, Sound};

/// The families instruments are listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Drums,
    Keys,
    Guitars,
    Bass,
    Strings,
    Winds,
    Brass,
    Synths,
    Mallets,
    World,
    Voices,
    /// Film sounds: metal and chains, trailer hits and risers, struck and bowed metal, braams and tension.
    Cinematic,
}

impl Group {
    pub const ALL: [Group; 12] = [
        Group::Drums,
        Group::Keys,
        Group::Guitars,
        Group::Bass,
        Group::Strings,
        Group::Winds,
        Group::Brass,
        Group::Synths,
        Group::Mallets,
        Group::World,
        Group::Voices,
        Group::Cinematic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Group::Drums => "Drums",
            Group::Keys => "Keys",
            Group::Guitars => "Guitars",
            Group::Bass => "Bass",
            Group::Strings => "Strings",
            Group::Winds => "Winds",
            Group::Brass => "Brass",
            Group::Synths => "Synths",
            Group::Mallets => "Bells and mallets",
            Group::World => "World",
            Group::Voices => "Voices",
            Group::Cinematic => "Cinematic",
        }
    }
}

/// How the number keys' chords are played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chords {
    /// Every note at once, like a hand on a keyboard.
    Block,
    /// Strummed across the strings of the preset's tuning, low to high (high to low with Shift).
    Strum,
    /// Root, fifth and octave: what a driven guitar plays.
    Power,
    /// Only the chord's root: an instrument that plays one note at a time.
    Root,
}

/// An instrument's preset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    /// The instrument it belongs to (presets with the same instrument are listed together).
    pub instrument: &'static str,
    pub group: Group,
    pub sound: Sound,
    /// The octave the home row starts in (C5 is middle C).
    pub octave: i8,
    pub chords: Chords,
    /// A stringed instrument's tuning (`music::TUNINGS`), for its strummed chords.
    pub tuning: &'static str,
    /// What it sounds like, in a few words.
    pub hint: &'static str,
    /// It drones on the key's root under what it plays, from the first key (bagpipes).
    pub drone: bool,
}

impl Preset {
    /// It is a drum kit (whichever family it is listed under).
    pub fn is_drums(&self) -> bool {
        self.sound.is_drums()
    }

    const fn drone(self) -> Preset {
        Preset { drone: true, ..self }
    }

    /// Strums its chords in a tuning.
    const fn strum(self, tuning: &'static str) -> Preset {
        Preset { chords: Chords::Strum, tuning, ..self }
    }

    const fn power(self) -> Preset {
        Preset { chords: Chords::Power, ..self }
    }

    const fn root(self) -> Preset {
        Preset { chords: Chords::Root, ..self }
    }
}

const fn p(
    id: &'static str,
    name: &'static str,
    instrument: &'static str,
    group: Group,
    octave: i8,
    sound: Sound,
    hint: &'static str,
) -> Preset {
    Preset { id, name, instrument, group, sound, octave, chords: Chords::Block, tuning: "standard", hint, drone: false }
}

/// A drum kit (`dsp::drums::KITS`) as a sound.
const fn kit(i: u8) -> Sound {
    Sound::new(Engine::Drums(i)).poly(24).vel(0.9).spread(0.0)
}

const fn plucked(p: Pluck) -> Sound {
    Sound::new(Engine::Pluck(p)).poly(12)
}

const fn modal(table: [modal::Mode; modal::MODES]) -> Modal {
    Modal::new(table, modal::count(&table))
}

const fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr::new(a, d, s, r)
}

// The instruments' starting points.

const STEEL: Pluck = Pluck { bright: 0.65, decay: 4.0, damp: 0.35, pick: 0.15, body: pluck::GUITAR_BODY, body_mix: 0.55, ..Pluck::new() };
const FINGER: Pluck = Pluck { excite: Excite::Finger, bright: 0.45, decay: 4.5, damp: 0.45, pick: 0.2, body_mix: 0.6, ..STEEL };
const NYLON: Pluck = Pluck { body: pluck::NYLON_BODY, bright: 0.4, decay: 3.5, damp: 0.55, pick: 0.22, ..FINGER };
const ELECTRIC: Pluck = Pluck { bright: 0.55, decay: 5.0, damp: 0.4, pick: 0.2, pickup: 0.12, release: 0.2, ..Pluck::new() };
const BASS: Pluck = Pluck {
    excite: Excite::Finger,
    bright: 0.35,
    decay: 4.0,
    damp: 0.55,
    pick: 0.25,
    pickup: 0.15,
    release: 0.08,
    ..Pluck::new()
};

/// A tine electric piano: a slow carrier with a barking modulator, and a bell from the tine.
const TINE: Fm = Fm {
    ops: [
        Op::new(1.0, 1.0, env(0.002, 3.5, 0.0, 0.4), 0.3),
        Op::new(1.0, 0.16, env(0.001, 1.2, 0.12, 0.3), 0.8),
        Op::new(1.003, 0.45, env(0.001, 2.5, 0.0, 0.4), 0.3),
        Op::new(14.0, 0.05, env(0.001, 0.25, 0.0, 0.1), 0.9),
    ],
    algo: Algo::Pairs,
    feedback: 0.0,
    level: 0.9,
};

const FLUTE: Formant = Formant {
    src: Wave::Triangle,
    pure: 0.55,
    bright: 0.3,
    air: 0.18,
    air_q: 1.5,
    chiff: 0.35,
    ..Formant::new()
};

const REED: Formant = Formant { bright: 0.4, peaks: formant::REED, direct: 0.5, air: 0.05, chiff: 0.1, ..Formant::new() };

const BRASS: Formant = Formant {
    bright: 0.6,
    peaks: formant::BRASS,
    direct: 0.4,
    air: 0.04,
    chiff: 0.1,
    bloom: 0.6,
    bloom_time: 0.08,
    ..Formant::new()
};

const BOWED: Formant = Formant {
    bright: 0.55,
    peaks: formant::VIOLIN,
    direct: 0.3,
    air: 0.04,
    air_hz: 3000.0,
    air_q: 2.0,
    chiff: 0.05,
    bloom: 0.3,
    bloom_time: 0.15,
    ..Formant::new()
};

const CHOIR: Formant = Formant {
    bright: 0.4,
    peaks: formant::AH,
    direct: 0.15,
    air: 0.05,
    unison: 5,
    spread: 14.0,
    stereo: 0.8,
    ..Formant::new()
};

const SYNTH: Analog = Analog::new();

const POLY: Analog = Analog {
    mix2: 0.8,
    fine2: 6.0,
    cutoff: 1500.0,
    res: 0.2,
    env_amt: 2.0,
    fenv: env(0.005, 0.5, 0.3, 0.4),
    ..SYNTH
};

const PAD: Analog = Analog {
    mix2: 1.0,
    fine2: 7.0,
    unison: 5,
    spread: 15.0,
    stereo: 0.8,
    cutoff: 900.0,
    res: 0.15,
    env_amt: 1.0,
    fenv: env(1.2, 1.5, 0.6, 1.5),
    track: 0.4,
    vel_amt: 0.3,
    ..SYNTH
};

const PLUCK_SYNTH: Analog = Analog {
    w2: Wave::Square,
    mix2: 0.5,
    cutoff: 400.0,
    res: 0.3,
    env_amt: 4.0,
    fenv: env(0.001, 0.15, 0.0, 0.15),
    ..SYNTH
};

const BASS_SYNTH: Analog = Analog {
    w2: Wave::Square,
    mix2: 0.6,
    semi2: -12.0,
    sub: 0.3,
    cutoff: 300.0,
    res: 0.25,
    env_amt: 3.0,
    fenv: env(0.002, 0.25, 0.2, 0.15),
    track: 0.3,
    drive: 0.3,
    ..SYNTH
};

use Group::*;

/// Every preset, in the order songs know them by: only ever add to the end.
pub const PRESETS: &[Preset] = &[
    // Drums.
    p("kit-rock", "Rock", "Drum kit", Drums, 3, kit(0).fx(FX.verb(0.18, 0.35).eq(1.5, 0.0, 800.0, 1.0)), "A punchy rock kit in a live room"),
    p("kit-big-room", "Big room", "Drum kit", Drums, 3, kit(0).fx(FX.verb(0.35, 0.8).eq(2.0, 0.0, 800.0, 1.0)), "Slow, huge drums in a hall: stadium rock"),
    p("kit-pop", "Studio pop", "Drum kit", Drums, 3, kit(1).fx(FX.verb(0.12, 0.3)), "Tight, polished pop drums"),
    p("kit-jazz", "Jazz brushes", "Drum kit", Drums, 3, kit(2).fx(FX.verb(0.2, 0.4).eq(0.0, 0.0, 800.0, -1.0)), "Brushes on the snare, ride cymbal"),
    p("kit-metal", "Metal", "Drum kit", Drums, 3, kit(3).fx(FX.verb(0.1, 0.3).eq(2.0, -3.0, 600.0, 2.0)), "Clicky double-kick metal kit"),
    p("kit-lofi", "Lo-fi", "Drum kit", Drums, 3, kit(6).fx(FX.lofi(0.5).eq(1.0, 0.0, 800.0, -4.0).verb(0.1, 0.3)), "Dusty, sampled hip-hop drums"),
    p("machine-808", "808", "Drum machine", Drums, 3, kit(4).fx(FX.verb(0.08, 0.3)), "Booming kick, snappy clap: hip-hop and pop"),
    p("machine-909", "909", "Drum machine", Drums, 3, kit(5).fx(FX.verb(0.08, 0.3)), "The house and techno machine"),
    p("machine-trap", "Trap", "Drum machine", Drums, 3, kit(7), "Long 808 bass hits and fast hats"),
    p("machine-synthwave", "Synthwave", "Drum machine", Drums, 3, kit(8).fx(FX.verb(0.3, 0.6)), "Gated 80s drums"),
    p("machine-glitch", "Glitch", "Drum machine", Drums, 3, kit(5).fx(FX.lofi(0.7).echo(0.15, 0.25, 0.3).verb(0.1, 0.3)), "Broken, crunchy electronic beats"),
    p("perc-latin", "Latin", "Percussion", Drums, 3, kit(9).fx(FX.verb(0.15, 0.4)), "Congas, bongos, timbales, cowbell"),
    p("perc-cajon", "Cajon and shaker", "Percussion", Drums, 3, kit(13).fx(FX.verb(0.12, 0.3)), "Unplugged box drum, shaker, claps"),
    p("perc-cinematic", "Cinematic", "Percussion", Drums, 3, kit(12).fx(FX.verb(0.4, 0.9)), "Taiko, timpani and booms for trailers"),
    p("perc-tabla", "Tabla", "Indian drums", Drums, 3, kit(10).fx(FX.verb(0.15, 0.35)), "Dayan and bayan strokes: na, tin, ge, dha"),
    p("perc-dhol", "Dhol and dholak", "Indian drums", Drums, 3, kit(11).fx(FX.verb(0.15, 0.4)), "Bhangra dhol and folk dholak"),
    // Keys.
    p("piano-grand", "Concert grand", "Piano", Keys, 5, Sound::new(Engine::Piano(Piano::new())).spread(0.35).fx(FX.verb(0.22, 0.6)), "A full, rich grand piano"),
    p(
        "piano-pop",
        "Bright pop piano",
        "Piano",
        Keys,
        5,
        Sound::new(Engine::Piano(Piano { bright: 0.75, tack: 0.3, hammer: 0.4, decay: 7.0, ..Piano::new() }))
            .fx(FX.verb(0.15, 0.4).eq(0.0, 0.0, 800.0, 2.0)),
        "Crisp piano that cuts through a band",
    ),
    p(
        "piano-felt",
        "Soft felt piano",
        "Piano",
        Keys,
        5,
        Sound::new(Engine::Piano(Piano { felt: 0.8, bright: 0.3, hammer: 0.15, decay: 8.0, release: 0.4, ..Piano::new() }))
            .vel(0.6)
            .fx(FX.verb(0.3, 0.6)),
        "Muffled and intimate, for quiet film scores",
    ),
    p(
        "piano-upright",
        "Old upright",
        "Piano",
        Keys,
        5,
        Sound::new(Engine::Piano(Piano { detune: 4.0, tack: 0.4, bright: 0.6, decay: 6.0, stretch: 1.3, ..Piano::new() }))
            .fx(FX.verb(0.12, 0.3)),
        "A well-loved upright in a small room",
    ),
    p(
        "piano-honky",
        "Honky-tonk",
        "Piano",
        Keys,
        5,
        Sound::new(Engine::Piano(Piano { detune: 14.0, tack: 0.3, bright: 0.7, decay: 6.0, ..Piano::new() })),
        "Out of tune on purpose: saloon piano",
    ),
    p(
        "piano-lofi",
        "Lo-fi piano",
        "Piano",
        Keys,
        5,
        Sound::new(Engine::Piano(Piano { felt: 0.5, bright: 0.4, ..Piano::new() }))
            .fx(FX.lofi(0.45).verb(0.15, 0.4).eq(0.0, 0.0, 800.0, -3.0)),
        "Piano off a worn tape",
    ),
    p(
        "piano-ambient",
        "Ambient piano",
        "Piano",
        Keys,
        5,
        Sound::new(Engine::Piano(Piano { felt: 0.4, bright: 0.45, decay: 12.0, ..Piano::new() }))
            .fx(FX.verb(0.5, 0.9).echo(0.25, 0.75, 0.45).ping()),
        "Notes that float away in echoes",
    ),
    p("ep-tine", "Tine electric piano", "Electric piano", Keys, 5, Sound::new(Engine::Fm(TINE)).fx(FX.autopan(0.3, 4.0).verb(0.15, 0.4)), "Warm, bell-like 70s electric piano"),
    p(
        "ep-suitcase",
        "Suitcase tremolo",
        "Electric piano",
        Keys,
        5,
        Sound::new(Engine::Fm(TINE)).fx(FX.autopan(0.6, 5.0).amp(Drive::Warm, 0.2, false).verb(0.15, 0.4)),
        "Electric piano swirling left and right",
    ),
    p(
        "ep-fm",
        "80s FM piano",
        "Electric piano",
        Keys,
        5,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(0.001, 2.5, 0.0, 0.5), 0.3),
                Op::new(1.0, 0.25, env(0.001, 0.9, 0.1, 0.4), 0.7),
                Op::new(1.0, 0.5, env(0.001, 2.0, 0.0, 0.5), 0.3),
                Op::new(14.0, 0.08, env(0.001, 0.15, 0.0, 0.1), 1.0),
            ],
            ..TINE
        }))
        .fx(FX.chorus(0.35, 0.6).verb(0.2, 0.5)),
        "Glassy, chorused ballad keys",
    ),
    p(
        "ep-reed",
        "Reedy electric piano",
        "Electric piano",
        Keys,
        5,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(0.001, 2.0, 0.0, 0.3), 0.3),
                Op::new(1.0, 0.3, env(0.001, 0.8, 0.15, 0.3), 0.8),
                Op::new(2.0, 0.25, env(0.001, 1.0, 0.0, 0.3), 0.5),
                Op::OFF,
            ],
            algo: Algo::Pairs,
            feedback: 0.3,
            level: 0.9,
        }))
        .fx(FX.amp(Drive::Warm, 0.4, false).tremolo(0.3, 5.5).verb(0.12, 0.35)),
        "Barking, buzzy electric piano for soul and rock",
    ),
    p(
        "ep-dusty",
        "Dusty keys",
        "Electric piano",
        Keys,
        5,
        Sound::new(Engine::Fm(TINE)).fx(FX.lofi(0.5).eq(0.0, 0.0, 800.0, -4.0).verb(0.15, 0.4)),
        "Jazzy electric piano off an old record",
    ),
    p(
        "organ-rock",
        "Rock organ",
        "Organ",
        Keys,
        5,
        Sound::new(Engine::Organ(Organ { click: 0.4, drive: 0.4, ..Organ::new([1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]) }))
            .amp(0.003, 1.0, 1.0, 0.08)
            .fx(FX.rotary(0.8, false).verb(0.12, 0.35)),
        "Growling tonewheel organ through a spinning speaker",
    ),
    p(
        "organ-jazz",
        "Jazz organ",
        "Organ",
        Keys,
        5,
        Sound::new(Engine::Organ(Organ {
            click: 0.35,
            perc: 0.6,
            perc_third: true,
            perc_decay: 0.3,
            ..Organ::new([1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
        }))
        .amp(0.003, 1.0, 1.0, 0.06)
        .fx(FX.rotary(0.6, false).verb(0.1, 0.3)),
        "Percussive, popping jazz organ",
    ),
    p(
        "organ-gospel",
        "Gospel organ",
        "Organ",
        Keys,
        5,
        Sound::new(Engine::Organ(Organ { click: 0.4, drive: 0.25, ..Organ::new([1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.6]) }))
            .amp(0.003, 1.0, 1.0, 0.08)
            .fx(FX.rotary(0.8, true).verb(0.2, 0.5)),
        "Full organ with a fast-spinning speaker",
    ),
    p(
        "organ-church",
        "Church pipe organ",
        "Organ",
        Keys,
        4,
        Sound::new(Engine::Organ(Organ { click: 0.0, pipe: 1.0, ..Organ::new([0.8, 0.3, 1.0, 0.8, 0.5, 0.6, 0.3, 0.2, 0.4]) }))
            .amp(0.06, 1.0, 1.0, 0.5)
            .spread(0.2)
            .fx(FX.verb(0.5, 1.0)),
        "Huge pipes in a stone cathedral",
    ),
    p(
        "organ-combo",
        "60s combo organ",
        "Organ",
        Keys,
        5,
        Sound::new(Engine::Organ(Organ { click: 0.2, drive: 0.2, ..Organ::new([0.0, 0.0, 1.0, 1.0, 0.5, 1.0, 0.0, 0.6, 0.4]) }))
            .amp(0.002, 1.0, 1.0, 0.05)
            .vibrato(6.0, 15.0, 0.0)
            .fx(FX.verb(0.15, 0.35)),
        "Thin, reedy garage-band organ",
    ),
    p(
        "organ-soft",
        "Soft drawbar organ",
        "Organ",
        Keys,
        5,
        Sound::new(Engine::Organ(Organ { click: 0.1, ..Organ::new([0.0, 0.0, 1.0, 0.6, 0.0, 0.3, 0.0, 0.0, 0.0]) }))
            .amp(0.05, 1.0, 1.0, 0.3)
            .fx(FX.rotary(0.5, false).verb(0.3, 0.7)),
        "Mellow organ to hold chords under a band",
    ),
    p(
        "harpsichord",
        "Baroque harpsichord",
        "Harpsichord",
        Keys,
        5,
        plucked(Pluck {
            bright: 0.85,
            decay: 3.5,
            damp: 0.25,
            pick: 0.12,
            release: 0.15,
            course: 0.5,
            course_cents: 1200.0,
            body: pluck::HARPSICHORD_BODY,
            body_mix: 0.5,
            ..Pluck::new()
        })
        .vel(0.2)
        .fx(FX.verb(0.2, 0.5)),
        "Plucked keys of the 1700s",
    ),
    p(
        "clav",
        "Funky clav",
        "Clavinet",
        Keys,
        5,
        plucked(Pluck { bright: 0.8, decay: 1.2, damp: 0.5, pick: 0.1, pickup: 0.08, release: 0.05, ..Pluck::new() })
            .fx(FX.phaser(0.3, 0.6).eq(0.0, 3.0, 1500.0, 0.0)),
        "Snappy, percussive funk keys",
    ),
    // Guitars.
    p("acoustic-steel", "Steel-string", "Acoustic guitar", Guitars, 4, plucked(STEEL).fx(FX.verb(0.15, 0.4)), "Bright strummed acoustic").strum("standard"),
    p(
        "acoustic-finger",
        "Fingerpicked",
        "Acoustic guitar",
        Guitars,
        4,
        plucked(FINGER).vel(0.6).fx(FX.verb(0.2, 0.45)),
        "Warm, gentle fingerstyle",
    )
    .strum("standard"),
    p("acoustic-nylon", "Nylon classical", "Acoustic guitar", Guitars, 4, plucked(NYLON).fx(FX.verb(0.22, 0.5)), "Soft classical and bossa nova guitar")
        .strum("standard"),
    p(
        "acoustic-twelve",
        "Twelve-string",
        "Acoustic guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.7, course: 0.55, course_cents: 1200.0, body_mix: 0.5, ..STEEL }).fx(FX.chorus(0.15, 0.4).verb(0.15, 0.4)),
        "Shimmering doubled strings",
    )
    .strum("standard"),
    p(
        "acoustic-bedroom",
        "Soft bedroom acoustic",
        "Acoustic guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.35, decay: 3.5, damp: 0.5, ..FINGER }).vel(0.5).fx(FX.verb(0.28, 0.5).eq(1.0, 0.0, 800.0, -2.0)),
        "Quiet, close guitar for soft songs",
    )
    .strum("standard"),
    p(
        "acoustic-flamenco",
        "Flamenco",
        "Acoustic guitar",
        Guitars,
        4,
        plucked(Pluck { excite: Excite::Pick, bright: 0.75, decay: 2.5, pick: 0.12, damp: 0.4, ..NYLON }).fx(FX.verb(0.15, 0.35)),
        "Fiery, bright nylon strings",
    )
    .strum("standard"),
    p("electric-clean", "Clean", "Electric guitar", Guitars, 4, plucked(ELECTRIC).fx(FX.amp(Drive::Warm, 0.15, true).verb(0.18, 0.45)), "Clear electric guitar")
        .strum("standard"),
    p(
        "electric-chorus",
        "Chorus clean",
        "Electric guitar",
        Guitars,
        4,
        plucked(ELECTRIC).fx(FX.amp(Drive::Warm, 0.1, true).chorus(0.5, 0.8).echo(0.15, 0.75, 0.25).verb(0.25, 0.5)),
        "Shimmering 80s clean guitar",
    )
    .strum("standard"),
    p(
        "electric-crunch",
        "Crunch",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.6, pickup: 0.15, ..ELECTRIC }).fx(FX.amp(Drive::Crunch, 0.55, true).eq(1.0, 1.0, 800.0, 0.0).verb(0.15, 0.4)),
        "An amp just breaking up: classic rock",
    )
    .strum("standard")
    .power(),
    p(
        "electric-lead",
        "Singing lead",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { decay: 7.0, ..ELECTRIC })
            .poly(6)
            .vibrato(5.5, 12.0, 0.45)
            .fx(FX.amp(Drive::Lead, 0.7, true).echo(0.25, 0.75, 0.35).verb(0.25, 0.55)),
        "Long, crying solo tone with echo",
    )
    .strum("standard")
    .power(),
    p(
        "electric-metal",
        "Metal rhythm",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.7, decay: 3.0, pick: 0.1, pickup: 0.1, ..ELECTRIC })
            .fx(FX.amp(Drive::Metal, 0.8, true).eq(1.5, -3.0, 700.0, 1.0).verb(0.08, 0.3)),
        "Tight, heavy, scooped chugs",
    )
    .strum("standard")
    .power(),
    p(
        "electric-fuzz",
        "Fuzz",
        "Electric guitar",
        Guitars,
        4,
        plucked(ELECTRIC).fx(FX.amp(Drive::Fuzz, 0.7, true).verb(0.15, 0.4)),
        "Thick, woolly 60s and 70s fuzz",
    )
    .strum("standard")
    .power(),
    p(
        "electric-ambient",
        "Ambient swells",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { decay: 7.0, ..ELECTRIC }).fx(FX.amp(Drive::Warm, 0.1, true).chorus(0.2, 0.3).echo(0.4, 0.75, 0.55).ping().verb(0.55, 1.0)),
        "Guitar dissolving into echoes: post-rock",
    )
    .strum("standard"),
    p(
        "electric-surf",
        "Surf tremolo",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.7, pickup: 0.08, ..ELECTRIC }).fx(FX.amp(Drive::Warm, 0.2, true).tremolo(0.6, 6.0).verb(0.3, 0.5)),
        "Twangy, wobbling guitar: surf and westerns",
    )
    .strum("standard"),
    p(
        "electric-funk",
        "Funk rhythm",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.7, decay: 1.5, release: 0.06, pickup: 0.07, ..ELECTRIC })
            .fx(FX.amp(Drive::Warm, 0.15, true).phaser(0.25, 1.2).verb(0.1, 0.3)),
        "Short, bright, choppy chords",
    )
    .strum("standard"),
    p(
        "electric-jangle",
        "Jangle",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.7, course: 0.4, course_cents: 1200.0, ..ELECTRIC }).fx(FX.amp(Drive::Warm, 0.15, true).chorus(0.3, 0.6).verb(0.2, 0.45)),
        "Ringing, chiming indie guitar",
    )
    .strum("standard"),
    p(
        "electric-blues",
        "Blues",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.5, pickup: 0.2, ..ELECTRIC })
            .vibrato(5.0, 10.0, 0.5)
            .fx(FX.amp(Drive::Crunch, 0.4, true).echo(0.1, 0.5, 0.2).verb(0.2, 0.45)),
        "Warm, slightly dirty neck pickup",
    )
    .strum("standard"),
    p(
        "electric-dream",
        "Dreamy clean",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.4, decay: 6.0, ..ELECTRIC })
            .fx(FX.amp(Drive::Warm, 0.1, true).chorus(0.45, 0.5).echo(0.2, 1.0, 0.35).verb(0.55, 0.85).eq(0.0, 0.0, 800.0, -2.0)),
        "Slow, soft guitar drowned in reverb: dream pop",
    )
    .strum("standard"),
    p(
        "electric-skank",
        "Reggae skank",
        "Electric guitar",
        Guitars,
        4,
        plucked(Pluck { bright: 0.6, decay: 0.6, release: 0.03, pickup: 0.08, ..ELECTRIC }).fx(FX.echo(0.1, 0.5, 0.2).verb(0.15, 0.35)),
        "Short off-beat chops",
    )
    .strum("standard"),
    p(
        "ukulele",
        "Ukulele",
        "Ukulele",
        Guitars,
        5,
        plucked(Pluck { excite: Excite::Finger, bright: 0.5, decay: 2.2, damp: 0.5, pick: 0.2, body: pluck::SMALL_BODY, body_mix: 0.6, ..Pluck::new() })
            .fx(FX.verb(0.15, 0.35)),
        "Sunny four-string strums",
    )
    .strum("ukulele"),
    p(
        "mandolin",
        "Mandolin",
        "Mandolin",
        Guitars,
        5,
        plucked(Pluck { bright: 0.75, decay: 2.2, course: 0.8, course_cents: 4.0, body: pluck::SMALL_BODY, body_mix: 0.55, ..Pluck::new() })
            .fx(FX.verb(0.18, 0.4)),
        "Bright paired strings: folk and bluegrass",
    )
    .strum("mandolin"),
    p(
        "banjo",
        "Bluegrass banjo",
        "Banjo",
        Guitars,
        5,
        plucked(Pluck { bright: 0.85, decay: 1.6, damp: 0.35, pick: 0.1, body: pluck::BANJO_BODY, body_mix: 0.7, ..Pluck::new() })
            .fx(FX.verb(0.12, 0.3)),
        "Twangy, rolling five-string",
    )
    .strum("banjo"),
    // Bass.
    p("bass-finger", "Fingered", "Bass guitar", Bass, 3, plucked(BASS).mono(false, 0.0).fx(FX.amp(Drive::Warm, 0.2, false).eq(2.0, 0.0, 800.0, -2.0)), "Round, warm electric bass")
        .root(),
    p(
        "bass-pick",
        "Picked",
        "Bass guitar",
        Bass,
        3,
        plucked(Pluck { excite: Excite::Pick, bright: 0.6, decay: 3.0, damp: 0.45, pick: 0.12, pickup: 0.1, release: 0.06, ..BASS })
            .mono(false, 0.0)
            .fx(FX.amp(Drive::Warm, 0.3, false).eq(1.5, 1.0, 800.0, 0.0)),
        "Punchy rock bass played with a pick",
    )
    .root(),
    p(
        "bass-slap",
        "Slap",
        "Bass guitar",
        Bass,
        3,
        plucked(Pluck { excite: Excite::Slap, bright: 0.85, decay: 2.5, pick: 0.08, pickup: 0.08, release: 0.05, ..BASS })
            .mono(false, 0.0)
            .fx(FX.eq(2.0, -2.0, 500.0, 2.0)),
        "Thumb-slapped funk bass",
    )
    .root(),
    p(
        "bass-upright",
        "Upright",
        "Bass guitar",
        Bass,
        3,
        plucked(Pluck { bright: 0.3, decay: 1.8, damp: 0.6, pick: 0.3, pickup: 0.0, body: pluck::NYLON_BODY, body_mix: 0.4, ..BASS })
            .mono(false, 0.0)
            .fx(FX.verb(0.12, 0.35)),
        "Woody double bass, plucked: jazz",
    )
    .root(),
    p(
        "bass-fretless",
        "Fretless",
        "Bass guitar",
        Bass,
        3,
        plucked(Pluck { bright: 0.4, decay: 5.0, damp: 0.4, pickup: 0.18, ..BASS }).mono(true, 0.08).fx(FX.chorus(0.3, 0.4).verb(0.12, 0.35)),
        "Singing bass that slides between notes",
    )
    .root(),
    p(
        "synthbass-fat",
        "Fat analog",
        "Synth bass",
        Bass,
        3,
        Sound::new(Engine::Analog(BASS_SYNTH)).amp(0.003, 1.0, 1.0, 0.08).mono(false, 0.0),
        "Deep, round analog bass",
    )
    .root(),
    p(
        "synthbass-acid",
        "Acid",
        "Synth bass",
        Bass,
        3,
        Sound::new(Engine::Analog(Analog {
            cutoff: 220.0,
            res: 0.75,
            env_amt: 4.0,
            fenv: env(0.001, 0.18, 0.0, 0.1),
            drive: 0.4,
            track: 0.4,
            ..SYNTH
        }))
        .amp(0.002, 1.0, 1.0, 0.06)
        .mono(true, 0.06),
        "Squelchy, sliding acid line",
    )
    .root(),
    p(
        "synthbass-sub",
        "808 sub",
        "Synth bass",
        Bass,
        3,
        Sound::new(Engine::Analog(Analog { w1: Wave::Sine, filter: Filter::Lp12, cutoff: 2000.0, res: 0.0, env_amt: 0.0, track: 0.0, vel_amt: 0.0, ..SYNTH }))
            .amp(0.002, 1.2, 0.35, 0.3)
            .mono(false, 0.0)
            .fx(FX.amp(Drive::Warm, 0.4, false)),
        "Booming sub bass for trap and hip-hop",
    )
    .root(),
    p(
        "synthbass-reese",
        "Reese",
        "Synth bass",
        Bass,
        3,
        Sound::new(Engine::Analog(Analog { mix2: 1.0, fine2: 18.0, cutoff: 500.0, res: 0.2, env_amt: 1.0, ..SYNTH }))
            .amp(0.005, 1.0, 1.0, 0.1)
            .mono(true, 0.03)
            .fx(FX.chorus(0.2, 0.3)),
        "Dark, detuned, growling bass",
    )
    .root(),
    p(
        "synthbass-fm",
        "FM bass",
        "Synth bass",
        Bass,
        3,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(0.001, 0.8, 0.4, 0.1), 0.2),
                Op::new(1.0, 0.35, env(0.001, 0.3, 0.1, 0.1), 0.7),
                Op::new(0.5, 0.6, env(0.001, 1.0, 0.8, 0.1), 0.2),
                Op::OFF,
            ],
            algo: Algo::Pairs,
            feedback: 0.2,
            level: 0.9,
        }))
        .mono(false, 0.0),
        "Punchy, metallic 80s bass",
    )
    .root(),
    p(
        "synthbass-funk",
        "Funky synth bass",
        "Synth bass",
        Bass,
        3,
        Sound::new(Engine::Analog(Analog {
            w1: Wave::Square,
            width: 0.35,
            sub: 0.3,
            cutoff: 400.0,
            res: 0.45,
            env_amt: 3.5,
            fenv: env(0.001, 0.15, 0.1, 0.1),
            ..SYNTH
        }))
        .amp(0.002, 1.0, 1.0, 0.06)
        .mono(false, 0.0),
        "Bouncy, filtered disco bass",
    )
    .root(),
    // Strings.
    p(
        "violin",
        "Solo violin",
        "Violin",
        Strings,
        5,
        Sound::new(Engine::Formant(BOWED)).amp(0.08, 0.3, 0.9, 0.25).mono(true, 0.04).vibrato(5.5, 18.0, 0.25).drift(4.0).fx(FX.verb(0.25, 0.6)),
        "Expressive bowed violin",
    )
    .root(),
    p(
        "cello",
        "Solo cello",
        "Cello",
        Strings,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::CELLO, bright: 0.45, direct: 0.35, air: 0.03, air_hz: 2000.0, bloom: 0.25, ..BOWED }))
            .amp(0.1, 0.3, 0.9, 0.3)
            .mono(true, 0.05)
            .vibrato(5.0, 15.0, 0.3)
            .drift(4.0)
            .fx(FX.verb(0.25, 0.6)),
        "Deep, singing cello",
    )
    .root(),
    p(
        "contrabass",
        "Bowed double bass",
        "Double bass",
        Strings,
        3,
        Sound::new(Engine::Formant(Formant { peaks: formant::CELLO, bright: 0.35, direct: 0.4, air: 0.03, air_hz: 1500.0, ..BOWED }))
            .amp(0.12, 0.3, 0.9, 0.3)
            .mono(true, 0.05)
            .vibrato(4.5, 10.0, 0.4)
            .drift(3.0)
            .fx(FX.verb(0.25, 0.6)),
        "The orchestra's lowest strings",
    )
    .root(),
    p(
        "strings-ensemble",
        "Warm ensemble",
        "String section",
        Strings,
        4,
        Sound::new(Engine::Formant(Formant { direct: 0.5, bright: 0.45, unison: 5, spread: 12.0, stereo: 0.8, air: 0.02, ..BOWED }))
            .amp(0.25, 0.5, 0.9, 0.6)
            .vibrato(5.0, 8.0, 0.3)
            .fx(FX.verb(0.35, 0.8)),
        "A lush string orchestra",
    ),
    p(
        "strings-cinematic",
        "Cinematic strings",
        "String section",
        Strings,
        4,
        Sound::new(Engine::Formant(Formant { direct: 0.5, bright: 0.5, unison: 5, spread: 14.0, stereo: 0.9, air: 0.02, ..BOWED }))
            .amp(0.4, 0.5, 1.0, 1.2)
            .vibrato(5.0, 8.0, 0.4)
            .fx(FX.verb(0.5, 1.0).eq(2.0, 0.0, 800.0, -1.0)),
        "Slow, swelling strings for epic scores",
    ),
    p(
        "strings-staccato",
        "Staccato section",
        "String section",
        Strings,
        4,
        Sound::new(Engine::Formant(Formant { direct: 0.5, bright: 0.55, unison: 5, spread: 12.0, stereo: 0.8, chiff: 0.15, ..BOWED }))
            .amp(0.008, 0.18, 0.0, 0.12)
            .fx(FX.verb(0.3, 0.7)),
        "Short, driving strokes for ostinatos",
    ),
    p(
        "strings-pizzicato",
        "Pizzicato",
        "String section",
        Strings,
        4,
        plucked(Pluck { excite: Excite::Finger, bright: 0.4, decay: 0.6, damp: 0.6, pick: 0.3, body: pluck::GUITAR_BODY, body_mix: 0.4, release: 0.1, ..Pluck::new() })
            .fx(FX.verb(0.3, 0.6)),
        "Plucked orchestral strings",
    ),
    p(
        "harp",
        "Concert harp",
        "Harp",
        Strings,
        5,
        plucked(Pluck { excite: Excite::Finger, bright: 0.45, decay: 5.0, damp: 0.35, pick: 0.35, body: pluck::HARP_BODY, body_mix: 0.5, release: 1.5, ..Pluck::new() })
            .poly(16)
            .fx(FX.verb(0.3, 0.7)),
        "Glistening harp strings",
    ),
    // Winds.
    p(
        "flute",
        "Concert flute",
        "Flute",
        Winds,
        6,
        Sound::new(Engine::Formant(FLUTE)).amp(0.05, 0.2, 0.9, 0.12).mono(true, 0.03).vibrato(5.2, 14.0, 0.35).drift(5.0).breathy().fx(FX.verb(0.25, 0.6)),
        "Airy, singing flute",
    )
    .root(),
    p(
        "flute-alto",
        "Alto flute",
        "Flute",
        Winds,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.6, bright: 0.22, air: 0.25, chiff: 0.3, ..FLUTE }))
            .amp(0.06, 0.2, 0.9, 0.15)
            .mono(true, 0.03)
            .vibrato(4.8, 12.0, 0.4)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.3, 0.65)),
        "A darker, breathier flute",
    )
    .root(),
    p(
        "recorder",
        "Recorder",
        "Recorder",
        Winds,
        6,
        Sound::new(Engine::Formant(Formant { pure: 0.75, bright: 0.2, air: 0.1, chiff: 0.5, ..FLUTE }))
            .amp(0.02, 0.1, 0.95, 0.08)
            .mono(true, 0.02)
            .vibrato(5.0, 6.0, 0.6)
            .drift(3.0)
            .breathy()
            .fx(FX.verb(0.2, 0.45)),
        "Simple, pure wooden whistle",
    )
    .root(),
    p(
        "panflute",
        "Pan flute",
        "Pan flute",
        Winds,
        6,
        Sound::new(Engine::Formant(Formant { pure: 0.6, air: 0.35, air_q: 1.2, chiff: 0.7, ..FLUTE }))
            .amp(0.04, 0.3, 0.8, 0.15)
            .mono(true, 0.0)
            .vibrato(5.0, 10.0, 0.4)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.3, 0.7)),
        "Breathy pipes of the Andes",
    )
    .root(),
    p(
        "clarinet",
        "Clarinet",
        "Clarinet",
        Winds,
        5,
        Sound::new(Engine::Formant(Formant {
            src: Wave::Square,
            bright: 0.35,
            peaks: [(1200.0, 0.4, 3.0), (2500.0, 0.25, 4.0), (0.0, 0.0, 1.0), (0.0, 0.0, 1.0)],
            direct: 0.8,
            air: 0.06,
            chiff: 0.15,
            ..Formant::new()
        }))
        .amp(0.04, 0.2, 0.9, 0.12)
        .mono(true, 0.03)
        .vibrato(5.0, 4.0, 0.8)
        .drift(3.0)
        .breathy()
        .fx(FX.verb(0.2, 0.5)),
        "Hollow, woody clarinet",
    )
    .root(),
    p(
        "oboe",
        "Oboe",
        "Oboe",
        Winds,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.45, peaks: formant::NASAL, direct: 0.3, air: 0.04, chiff: 0.1, ..Formant::new() }))
            .amp(0.03, 0.2, 0.9, 0.1)
            .mono(true, 0.03)
            .vibrato(5.5, 12.0, 0.3)
            .drift(3.0)
            .breathy()
            .fx(FX.verb(0.22, 0.55)),
        "Plaintive double reed",
    )
    .root(),
    p(
        "sax-alto",
        "Alto sax",
        "Saxophone",
        Winds,
        5,
        Sound::new(Engine::Formant(Formant {
            bright: 0.55,
            peaks: formant::SAX,
            direct: 0.4,
            air: 0.08,
            chiff: 0.15,
            growl: 0.05,
            bloom: 0.2,
            bloom_time: 0.08,
            ..Formant::new()
        }))
        .amp(0.03, 0.2, 0.9, 0.12)
        .mono(true, 0.04)
        .vibrato(5.2, 16.0, 0.4)
        .drift(6.0)
        .breathy()
        .fx(FX.verb(0.2, 0.5)),
        "Bright, soulful sax",
    )
    .root(),
    p(
        "sax-tenor",
        "Smoky tenor sax",
        "Saxophone",
        Winds,
        4,
        Sound::new(Engine::Formant(Formant {
            bright: 0.45,
            peaks: formant::SAX,
            direct: 0.4,
            air: 0.12,
            chiff: 0.15,
            growl: 0.12,
            bloom: 0.2,
            bloom_time: 0.1,
            ..Formant::new()
        }))
        .amp(0.04, 0.2, 0.9, 0.15)
        .mono(true, 0.05)
        .vibrato(5.0, 16.0, 0.45)
        .drift(6.0)
        .breathy()
        .fx(FX.verb(0.25, 0.55)),
        "Husky late-night tenor",
    )
    .root(),
    p(
        "harmonica",
        "Blues harmonica",
        "Harmonica",
        Winds,
        5,
        Sound::new(Engine::Formant(Formant { src: Wave::Pulse, width: 0.25, bright: 0.6, direct: 0.4, air: 0.1, reed2: 8.0, growl: 0.04, ..REED }))
            .amp(0.03, 0.2, 0.85, 0.08)
            .poly(4)
            .vibrato(5.5, 10.0, 0.3)
            .breathy()
            .fx(FX.amp(Drive::Warm, 0.3, false).eq(0.0, 3.0, 1200.0, 0.0).verb(0.15, 0.4)),
        "Wailing mouth harp",
    ),
    p(
        "ocarina",
        "Ocarina",
        "Ocarina",
        Winds,
        6,
        Sound::new(Engine::Formant(Formant { src: Wave::Sine, pure: 0.9, bright: 0.1, air: 0.08, chiff: 0.25, ..FLUTE }))
            .amp(0.03, 0.2, 0.9, 0.1)
            .mono(true, 0.03)
            .vibrato(5.0, 8.0, 0.4)
            .breathy()
            .fx(FX.verb(0.3, 0.6)),
        "Round clay flute",
    )
    .root(),
    p(
        "whistle-tin",
        "Tin whistle",
        "Tin whistle",
        Winds,
        6,
        Sound::new(Engine::Formant(Formant { pure: 0.65, bright: 0.25, air: 0.12, chiff: 0.55, ..FLUTE }))
            .amp(0.015, 0.1, 0.9, 0.06)
            .mono(true, 0.015)
            .vibrato(5.5, 8.0, 0.5)
            .breathy()
            .fx(FX.verb(0.2, 0.5)),
        "Bright Celtic whistle",
    )
    .root(),
    // Brass.
    p(
        "trumpet",
        "Trumpet",
        "Trumpet",
        Brass,
        5,
        Sound::new(Engine::Formant(BRASS)).amp(0.03, 0.15, 0.85, 0.12).mono(true, 0.03).vibrato(5.5, 10.0, 0.4).drift(4.0).breathy().fx(FX.verb(0.2, 0.5)),
        "Bright, bold trumpet",
    )
    .root(),
    p(
        "trumpet-muted",
        "Muted trumpet",
        "Trumpet",
        Brass,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.4, peaks: formant::NASAL, direct: 0.2, bloom: 0.3, ..BRASS }))
            .amp(0.03, 0.15, 0.85, 0.12)
            .mono(true, 0.03)
            .vibrato(5.0, 6.0, 0.5)
            .drift(4.0)
            .breathy()
            .fx(FX.verb(0.2, 0.5)),
        "Hushed, buzzing jazz trumpet",
    )
    .root(),
    p(
        "trumpet-western",
        "Western trumpet",
        "Trumpet",
        Brass,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.7, ..BRASS }))
            .amp(0.03, 0.15, 0.85, 0.2)
            .mono(true, 0.03)
            .vibrato(6.0, 25.0, 0.15)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.4, 0.8)),
        "Wide vibrato across a desert canyon",
    )
    .root(),
    p(
        "trombone",
        "Trombone",
        "Trombone",
        Brass,
        4,
        Sound::new(Engine::Formant(Formant { bright: 0.5, bloom: 0.5, bloom_time: 0.12, ..BRASS }))
            .amp(0.04, 0.15, 0.85, 0.15)
            .mono(true, 0.08)
            .vibrato(5.0, 8.0, 0.5)
            .drift(4.0)
            .breathy()
            .fx(FX.verb(0.22, 0.55)),
        "Warm brass that slides",
    )
    .root(),
    p(
        "horn",
        "French horn",
        "French horn",
        Brass,
        4,
        Sound::new(Engine::Formant(Formant {
            bright: 0.3,
            peaks: [(400.0, 0.8, 3.0), (800.0, 0.5, 3.0), (1800.0, 0.15, 3.0), (0.0, 0.0, 1.0)],
            bloom: 0.4,
            bloom_time: 0.15,
            ..BRASS
        }))
        .amp(0.06, 0.2, 0.9, 0.25)
        .mono(true, 0.04)
        .vibrato(5.0, 6.0, 0.6)
        .drift(3.0)
        .breathy()
        .fx(FX.verb(0.35, 0.8)),
        "Round, heroic horn",
    )
    .root(),
    p(
        "tuba",
        "Tuba",
        "Tuba",
        Brass,
        3,
        Sound::new(Engine::Formant(Formant { bright: 0.3, peaks: formant::OH, bloom: 0.3, ..BRASS }))
            .amp(0.05, 0.2, 0.9, 0.15)
            .mono(true, 0.04)
            .breathy()
            .fx(FX.verb(0.2, 0.5)),
        "Big, low oom-pah",
    )
    .root(),
    p(
        "brass-section",
        "Brass section",
        "Brass section",
        Brass,
        4,
        Sound::new(Engine::Formant(Formant { unison: 4, spread: 10.0, stereo: 0.7, bloom: 0.5, ..BRASS }))
            .amp(0.04, 0.2, 0.85, 0.2)
            .poly(8)
            .breathy()
            .fx(FX.verb(0.25, 0.6)),
        "Punchy horns for funk and soul",
    ),
    p(
        "brass-epic",
        "Epic low brass",
        "Brass section",
        Brass,
        3,
        Sound::new(Engine::Formant(Formant { bright: 0.45, bloom: 0.8, bloom_time: 0.4, growl: 0.08, unison: 4, spread: 8.0, stereo: 0.6, ..BRASS }))
            .amp(0.08, 0.3, 0.9, 0.5)
            .poly(8)
            .breathy()
            .fx(FX.amp(Drive::Warm, 0.3, false).eq(3.0, 0.0, 800.0, -1.0).verb(0.5, 1.0)),
        "Huge, blaring film-trailer brass",
    ),
    // Synths.
    p(
        "lead-saw",
        "Saw lead",
        "Synth lead",
        Synths,
        5,
        Sound::new(Engine::Analog(Analog { mix2: 0.7, fine2: 8.0, cutoff: 2500.0, res: 0.25, env_amt: 1.5, fenv: env(0.002, 0.3, 0.5, 0.2), ..SYNTH }))
            .amp(0.003, 0.2, 0.9, 0.12)
            .mono(true, 0.05)
            .vibrato(5.5, 10.0, 0.4)
            .fx(FX.echo(0.15, 0.75, 0.3).verb(0.15, 0.4)),
        "Classic, cutting synth lead",
    )
    .root(),
    p(
        "lead-square",
        "Square lead",
        "Synth lead",
        Synths,
        5,
        Sound::new(Engine::Analog(Analog { w1: Wave::Square, filter: Filter::Lp12, cutoff: 3000.0, res: 0.1, env_amt: 0.5, ..SYNTH }))
            .amp(0.003, 0.2, 0.9, 0.1)
            .mono(true, 0.03)
            .vibrato(5.5, 8.0, 0.5)
            .fx(FX.echo(0.12, 0.75, 0.3).verb(0.15, 0.4)),
        "Hollow, woody synth lead",
    )
    .root(),
    p(
        "lead-chip",
        "Chiptune",
        "Synth lead",
        Synths,
        5,
        Sound::new(Engine::Analog(Analog { w1: Wave::Pulse, width: 0.25, filter: Filter::Lp12, cutoff: 12000.0, res: 0.0, env_amt: 0.0, track: 0.0, vel_amt: 0.0, ..SYNTH }))
            .amp(0.001, 0.1, 0.9, 0.05)
            .mono(false, 0.0)
            .vibrato(6.0, 15.0, 0.2),
        "8-bit video game beeps",
    )
    .root(),
    p(
        "lead-sine",
        "Singing sine",
        "Synth lead",
        Synths,
        5,
        Sound::new(Engine::Analog(Analog { w1: Wave::Sine, filter: Filter::Lp12, cutoff: 8000.0, res: 0.0, env_amt: 0.0, vel_amt: 0.0, ..SYNTH }))
            .amp(0.04, 0.2, 0.9, 0.3)
            .mono(true, 0.12)
            .vibrato(5.5, 25.0, 0.2)
            .fx(FX.verb(0.3, 0.6)),
        "Eerie, gliding theremin-like voice",
    )
    .root(),
    p(
        "lead-retro",
        "Retro lead",
        "Synth lead",
        Synths,
        5,
        Sound::new(Engine::Analog(Analog { mix2: 0.8, fine2: 10.0, unison: 3, spread: 12.0, stereo: 0.6, cutoff: 3000.0, res: 0.2, env_amt: 1.0, ..SYNTH }))
            .amp(0.005, 0.3, 0.85, 0.2)
            .mono(true, 0.04)
            .vibrato(5.5, 8.0, 0.4)
            .fx(FX.chorus(0.3, 0.5).echo(0.25, 0.75, 0.4).ping().verb(0.25, 0.6)),
        "Neon-lit 80s lead",
    )
    .root(),
    p(
        "pad-warm",
        "Warm pad",
        "Synth pad",
        Synths,
        4,
        Sound::new(Engine::Analog(PAD)).amp(0.8, 1.0, 0.9, 1.5).fx(FX.chorus(0.3, 0.3).verb(0.4, 0.85)),
        "Soft, slow, enveloping chords",
    ),
    p(
        "pad-glass",
        "Glass pad",
        "Synth pad",
        Synths,
        4,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(0.6, 1.0, 0.9, 1.5), 0.2),
                Op::new(3.5, 0.12, env(0.8, 2.0, 0.5, 1.5), 0.4),
                Op::new(2.0, 0.6, env(0.6, 1.0, 0.8, 1.5), 0.2),
                Op::new(7.0, 0.05, env(1.0, 2.0, 0.4, 1.5), 0.4),
            ],
            algo: Algo::Pairs,
            feedback: 0.0,
            level: 0.8,
        }))
        .fx(FX.chorus(0.3, 0.3).verb(0.5, 0.9)),
        "Shimmering, crystalline pad",
    ),
    p(
        "pad-dark",
        "Dark drone",
        "Synth pad",
        Synths,
        3,
        Sound::new(Engine::Analog(Analog {
            w2: Wave::Square,
            semi2: -12.0,
            cutoff: 300.0,
            res: 0.3,
            lfo_rate: 0.08,
            lfo_cut: 1.0,
            fenv: env(2.0, 2.0, 0.7, 3.0),
            ..PAD
        }))
        .amp(2.0, 1.0, 1.0, 3.0)
        .fx(FX.verb(0.55, 1.0)),
        "Low, menacing, slowly moving drone",
    ),
    p(
        "pad-vapor",
        "Vapor pad",
        "Synth pad",
        Synths,
        4,
        Sound::new(Engine::Analog(PAD)).amp(0.8, 1.0, 0.9, 1.5).fx(FX.lofi(0.5).chorus(0.5, 0.25).eq(0.0, 0.0, 800.0, -4.0).verb(0.35, 0.8)),
        "Hazy, warbling pad off old tape",
    ),
    p(
        "pad-strings",
        "String machine",
        "Synth pad",
        Synths,
        4,
        Sound::new(Engine::Analog(Analog { unison: 5, spread: 20.0, stereo: 0.9, filter: Filter::Lp12, cutoff: 3500.0, res: 0.0, env_amt: 0.0, ..SYNTH }))
            .amp(0.3, 1.0, 1.0, 0.8)
            .fx(FX.chorus(0.6, 0.4).phaser(0.2, 0.15).verb(0.3, 0.6)),
        "Lush 70s string synth",
    ),
    p(
        "keys-poly",
        "Polysynth chords",
        "Synth keys",
        Synths,
        4,
        Sound::new(Engine::Analog(POLY)).amp(0.005, 0.8, 0.7, 0.4).fx(FX.chorus(0.4, 0.5).verb(0.2, 0.5)),
        "Warm, chorused analog chords",
    ),
    p(
        "keys-house",
        "Filter house chords",
        "Synth keys",
        Synths,
        4,
        Sound::new(Engine::Analog(Analog { w2: Wave::Square, cutoff: 700.0, res: 0.35, env_amt: 2.5, fenv: env(0.002, 0.25, 0.2, 0.2), ..POLY }))
            .amp(0.002, 0.3, 0.6, 0.15)
            .fx(FX.phaser(0.4, 0.3).verb(0.15, 0.4)),
        "Punchy, swirling French house stabs",
    ),
    p(
        "keys-brass",
        "Synth brass",
        "Synth keys",
        Synths,
        4,
        Sound::new(Engine::Analog(Analog { fine2: 8.0, cutoff: 800.0, res: 0.15, env_amt: 2.5, fenv: env(0.08, 0.4, 0.4, 0.3), ..POLY }))
            .amp(0.03, 0.4, 0.8, 0.3)
            .fx(FX.chorus(0.2, 0.4).verb(0.2, 0.5)),
        "Bold 80s brass stabs",
    ),
    p(
        "keys-supersaw",
        "Supersaw",
        "Synth keys",
        Synths,
        4,
        Sound::new(Engine::Analog(Analog { unison: 7, spread: 25.0, stereo: 1.0, filter: Filter::Lp12, cutoff: 6000.0, res: 0.1, env_amt: 0.5, ..SYNTH }))
            .amp(0.005, 0.5, 0.9, 0.4)
            .fx(FX.echo(0.2, 0.75, 0.35).ping().verb(0.3, 0.7)),
        "Huge, wide trance chords",
    ),
    p(
        "keys-psych",
        "Phased psych keys",
        "Synth keys",
        Synths,
        4,
        Sound::new(Engine::Analog(POLY)).amp(0.01, 0.8, 0.7, 0.5).fx(FX.phaser(0.6, 0.25).chorus(0.3, 0.6).verb(0.25, 0.55)),
        "Swirling, psychedelic synth chords",
    ),
    p(
        "pluck-synth",
        "Bright pluck",
        "Synth pluck",
        Synths,
        5,
        Sound::new(Engine::Analog(PLUCK_SYNTH)).amp(0.001, 0.4, 0.0, 0.3).fx(FX.echo(0.25, 0.75, 0.4).ping().verb(0.25, 0.6)),
        "Short, sparkling synth notes",
    ),
    p(
        "pluck-arp",
        "Echo arp",
        "Synth pluck",
        Synths,
        5,
        Sound::new(Engine::Analog(Analog { res: 0.4, ..PLUCK_SYNTH })).amp(0.001, 0.3, 0.0, 0.2).fx(FX.echo(0.35, 0.5, 0.5).ping().verb(0.2, 0.5)),
        "Notes bouncing in time, left and right",
    ),
    p(
        "pluck-fm-bells",
        "FM bells",
        "Synth pluck",
        Synths,
        5,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(0.001, 3.0, 0.0, 1.5), 0.3),
                Op::new(3.5, 0.6, env(0.001, 1.5, 0.0, 1.0), 0.8),
                Op::new(1.0, 0.3, env(0.001, 2.0, 0.0, 1.0), 0.3),
                Op::new(7.1, 0.15, env(0.001, 0.5, 0.0, 0.5), 0.8),
            ],
            algo: Algo::Pairs,
            feedback: 0.0,
            level: 0.8,
        }))
        .fx(FX.verb(0.35, 0.7)),
        "Clear, digital bells",
    ),
    // Bells and mallets.
    p("marimba", "Marimba", "Marimba", Mallets, 5, Sound::new(Engine::Modal(Modal { hard: 0.4, ..modal(modal::MARIMBA) })).fx(FX.verb(0.15, 0.4)), "Warm wooden bars"),
    p(
        "xylophone",
        "Xylophone",
        "Xylophone",
        Mallets,
        6,
        Sound::new(Engine::Modal(Modal { hard: 0.8, ..modal(modal::XYLOPHONE) })).fx(FX.verb(0.15, 0.4)),
        "Bright, dry, playful bars",
    ),
    p(
        "vibraphone",
        "Vibraphone",
        "Vibraphone",
        Mallets,
        5,
        Sound::new(Engine::Modal(Modal { hard: 0.4, release: 0.25, ..modal(modal::VIBRAPHONE) })).fx(FX.tremolo(0.35, 5.0).verb(0.25, 0.55)),
        "Shimmering metal bars: jazz",
    ),
    p(
        "glockenspiel",
        "Glockenspiel",
        "Glockenspiel",
        Mallets,
        6,
        Sound::new(Engine::Modal(Modal { hard: 0.8, ..modal(modal::GLOCKENSPIEL) })).fx(FX.verb(0.3, 0.6)),
        "Tiny, sparkling bells",
    ),
    p("celesta", "Celesta", "Celesta", Mallets, 6, Sound::new(Engine::Modal(modal(modal::CELESTA))).fx(FX.verb(0.3, 0.6)), "Magical, fairy-tale bells"),
    p(
        "music-box",
        "Music box",
        "Music box",
        Mallets,
        6,
        Sound::new(Engine::Modal(Modal { hard: 0.9, ..modal(modal::MUSIC_BOX) })).fx(FX.verb(0.35, 0.7)),
        "A wind-up lullaby",
    ),
    p("kalimba", "Kalimba", "Kalimba", Mallets, 5, Sound::new(Engine::Modal(Modal { hard: 0.6, ..modal(modal::KALIMBA) })).fx(FX.verb(0.2, 0.45)), "Thumb piano: soft metal tines"),
    p("steel-pan", "Steel pan", "Steel pan", Mallets, 5, Sound::new(Engine::Modal(modal(modal::STEEL_PAN))).fx(FX.verb(0.2, 0.45)), "Sunny Caribbean steel drum"),
    p("handpan", "Handpan", "Handpan", Mallets, 4, Sound::new(Engine::Modal(Modal { hard: 0.3, ..modal(modal::HANDPAN) })).fx(FX.verb(0.35, 0.7)), "Meditative, singing steel"),
    p(
        "tubular-bells",
        "Tubular bells",
        "Tubular bells",
        Mallets,
        5,
        Sound::new(Engine::Modal(Modal { hard: 0.7, ..modal(modal::TUBULAR) })).fx(FX.verb(0.35, 0.8)),
        "Orchestral chimes",
    ),
    p(
        "church-bell",
        "Church bell",
        "Church bell",
        Mallets,
        4,
        Sound::new(Engine::Modal(Modal { hard: 0.8, shorten: 0.2, ..modal(modal::CHURCH_BELL) })).fx(FX.verb(0.45, 1.0)),
        "Big bronze bell tolling",
    ),
    p("gamelan", "Gamelan", "Gamelan", Mallets, 5, Sound::new(Engine::Modal(modal(modal::GAMELAN))).fx(FX.verb(0.25, 0.6)), "Shimmering Indonesian gongs and bars"),
    p("toy-piano", "Toy piano", "Toy piano", Mallets, 6, Sound::new(Engine::Modal(Modal { hard: 0.8, ..modal(modal::TOY_PIANO) })).fx(FX.verb(0.2, 0.4)), "Tinkly and a little out of tune"),
    p("crotales", "Crotales", "Crotales", Mallets, 6, Sound::new(Engine::Modal(Modal { hard: 0.7, ..modal(modal::CROTALES) })).fx(FX.verb(0.35, 0.8)), "Long-ringing bronze discs"),
    p(
        "singing-bowl",
        "Singing bowl",
        "Singing bowl",
        Mallets,
        4,
        Sound::new(Engine::Modal(Modal { hard: 0.2, click: 0.1, shorten: 0.1, ..modal(modal::BOWL) })).fx(FX.verb(0.4, 0.9)),
        "Long, humming meditation bowl",
    ),
    // World.
    p(
        "sitar",
        "Sitar",
        "Sitar",
        World,
        4,
        plucked(Pluck {
            bright: 0.75,
            decay: 5.0,
            damp: 0.25,
            pick: 0.1,
            buzz: 0.6,
            course: 0.25,
            course_cents: 1200.0,
            body: pluck::SITAR_BODY,
            body_mix: 0.5,
            ..Pluck::new()
        })
        .mono(true, 0.08)
        .fx(FX.verb(0.25, 0.55)),
        "Buzzing, singing strings that bend",
    )
    .root(),
    p(
        "santoor",
        "Santoor",
        "Santoor",
        World,
        5,
        plucked(Pluck {
            excite: Excite::Hammer,
            bright: 0.7,
            decay: 3.0,
            damp: 0.3,
            pick: 0.12,
            course: 0.7,
            course_cents: 5.0,
            body: pluck::SANTOOR_BODY,
            body_mix: 0.5,
            release: 2.0,
            ..Pluck::new()
        })
        .poly(16)
        .fx(FX.verb(0.25, 0.55)),
        "Hammered strings from Kashmir",
    ),
    p(
        "koto",
        "Koto",
        "Koto",
        World,
        5,
        plucked(Pluck { bright: 0.65, decay: 3.0, damp: 0.35, pick: 0.14, body: pluck::KOTO_BODY, body_mix: 0.55, ..Pluck::new() }).fx(FX.verb(0.25, 0.5)),
        "Graceful Japanese zither",
    ),
    p(
        "shamisen",
        "Shamisen",
        "Shamisen",
        World,
        4,
        plucked(Pluck { bright: 0.8, decay: 1.2, damp: 0.4, pick: 0.08, buzz: 0.35, body: pluck::BANJO_BODY, body_mix: 0.6, ..Pluck::new() }).fx(FX.verb(0.15, 0.35)),
        "Sharp, snapping Japanese lute",
    ),
    p(
        "oud",
        "Oud",
        "Oud",
        World,
        4,
        plucked(Pluck { bright: 0.5, decay: 1.8, damp: 0.5, pick: 0.15, course: 0.8, course_cents: 3.0, body: pluck::NYLON_BODY, body_mix: 0.6, ..Pluck::new() })
            .fx(FX.verb(0.2, 0.45)),
        "Deep, fretless Middle Eastern lute",
    ),
    p(
        "harmonium",
        "Harmonium",
        "Harmonium",
        World,
        4,
        Sound::new(Engine::Formant(Formant { bright: 0.5, direct: 0.5, reed2: 6.0, air: 0.04, chiff: 0.0, ..REED }))
            .amp(0.06, 0.2, 0.95, 0.15)
            .poly(10)
            .fx(FX.verb(0.2, 0.45)),
        "Pumped reeds: Indian devotional and folk",
    ),
    p(
        "accordion",
        "Accordion",
        "Accordion",
        World,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.55, reed2: 14.0, air: 0.03, chiff: 0.0, ..REED }))
            .amp(0.03, 0.2, 0.95, 0.1)
            .poly(10)
            .fx(FX.verb(0.15, 0.4)),
        "Wheezing, wobbling musette reeds",
    ),
    p(
        "bansuri",
        "Bansuri",
        "Bamboo flute",
        World,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.6, bright: 0.22, air: 0.3, air_q: 1.3, chiff: 0.3, ..FLUTE }))
            .amp(0.08, 0.3, 0.9, 0.2)
            .mono(true, 0.09)
            .vibrato(4.5, 16.0, 0.5)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.3, 0.65)),
        "Breathy Indian bamboo flute that glides",
    )
    .root(),
    p(
        "shakuhachi",
        "Shakuhachi",
        "Bamboo flute",
        World,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.45, bright: 0.25, air: 0.5, air_q: 1.1, chiff: 0.6, growl: 0.04, ..FLUTE }))
            .amp(0.1, 0.3, 0.85, 0.3)
            .mono(true, 0.06)
            .vibrato(4.0, 18.0, 0.6)
            .drift(8.0)
            .breathy()
            .fx(FX.verb(0.35, 0.75)),
        "Windy Japanese bamboo flute",
    )
    .root(),
    p(
        "duduk",
        "Duduk",
        "Duduk",
        World,
        4,
        Sound::new(Engine::Formant(Formant { bright: 0.3, direct: 0.4, air: 0.08, chiff: 0.05, ..REED }))
            .amp(0.12, 0.3, 0.9, 0.3)
            .mono(true, 0.08)
            .vibrato(5.0, 14.0, 0.4)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.35, 0.8)),
        "Mournful Armenian reed",
    )
    .root(),
    p(
        "shehnai",
        "Shehnai",
        "Shehnai",
        World,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.65, peaks: formant::NASAL, direct: 0.3, air: 0.06, chiff: 0.1, ..Formant::new() }))
            .amp(0.04, 0.2, 0.9, 0.15)
            .mono(true, 0.07)
            .vibrato(5.5, 20.0, 0.3)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.25, 0.6)),
        "Festive Indian double reed",
    )
    .root(),
    p(
        "erhu",
        "Erhu",
        "Erhu",
        World,
        5,
        Sound::new(Engine::Formant(Formant { peaks: formant::NASAL, bright: 0.5, direct: 0.3, air: 0.05, ..BOWED }))
            .amp(0.08, 0.3, 0.9, 0.2)
            .mono(true, 0.1)
            .vibrato(5.5, 30.0, 0.25)
            .drift(8.0)
            .fx(FX.verb(0.25, 0.6)),
        "Two-string Chinese fiddle that slides",
    )
    .root(),
    // Voices.
    p(
        "choir-aah",
        "Choir aah",
        "Choir",
        Voices,
        4,
        Sound::new(Engine::Formant(CHOIR)).amp(0.25, 0.4, 0.9, 0.6).poly(10).vibrato(5.0, 10.0, 0.3).drift(6.0).breathy().fx(FX.verb(0.45, 0.85)),
        "A big choir singing aah",
    ),
    p(
        "choir-ooh",
        "Choir ooh",
        "Choir",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::OO, bright: 0.3, ..CHOIR }))
            .amp(0.25, 0.4, 0.9, 0.6)
            .poly(10)
            .vibrato(5.0, 10.0, 0.3)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.45, 0.85)),
        "Soft, rounded ooh",
    ),
    p(
        "choir-angels",
        "Angel voices",
        "Choir",
        Voices,
        5,
        Sound::new(Engine::Formant(Formant { peaks: formant::AH_HIGH, bright: 0.45, unison: 4, ..CHOIR }))
            .amp(0.3, 0.4, 0.9, 0.8)
            .poly(10)
            .vibrato(5.2, 12.0, 0.3)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.5, 0.95)),
        "High, heavenly voices",
    ),
    p(
        "choir-hum",
        "Humming",
        "Choir",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::MM, bright: 0.25, direct: 0.2, unison: 3, ..CHOIR }))
            .amp(0.15, 0.3, 0.9, 0.4)
            .poly(10)
            .vibrato(5.0, 8.0, 0.4)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.35, 0.7)),
        "Voices humming with closed lips",
    ),
    p(
        "choir-monks",
        "Monk chant",
        "Choir",
        Voices,
        3,
        Sound::new(Engine::Formant(Formant { peaks: formant::OH, bright: 0.35, spread: 8.0, ..CHOIR }))
            .amp(0.3, 0.5, 0.9, 0.8)
            .poly(10)
            .drift(4.0)
            .breathy()
            .fx(FX.verb(0.55, 1.0)),
        "Deep chant in a stone hall",
    ),
    p(
        "voice-ooh",
        "Soft ooh",
        "Solo voice",
        Voices,
        5,
        Sound::new(Engine::Formant(Formant { peaks: formant::OO, bright: 0.35, direct: 0.15, air: 0.06, ..Formant::new() }))
            .amp(0.08, 0.3, 0.9, 0.3)
            .mono(true, 0.06)
            .vibrato(5.2, 16.0, 0.35)
            .drift(8.0)
            .breathy()
            .fx(FX.verb(0.35, 0.7)),
        "A gentle solo voice",
    )
    .root(),
    p(
        "voice-aah",
        "Soaring aah",
        "Solo voice",
        Voices,
        5,
        Sound::new(Engine::Formant(Formant { peaks: formant::AH_HIGH, bright: 0.5, direct: 0.15, air: 0.05, ..Formant::new() }))
            .amp(0.1, 0.3, 0.9, 0.4)
            .mono(true, 0.05)
            .vibrato(5.5, 22.0, 0.3)
            .drift(8.0)
            .breathy()
            .fx(FX.verb(0.45, 0.9)),
        "A wordless voice soaring over a score",
    )
    .root(),
    p(
        "voice-whistle",
        "Whistling",
        "Solo voice",
        Voices,
        6,
        Sound::new(Engine::Formant(Formant { src: Wave::Sine, pure: 1.0, bright: 0.05, air: 0.06, air_hz: 2500.0, chiff: 0.08, ..Formant::new() }))
            .amp(0.03, 0.2, 0.9, 0.12)
            .mono(true, 0.07)
            .vibrato(5.5, 18.0, 0.25)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.3, 0.7)),
        "A lonely whistled tune",
    )
    .root(),
    p(
        "voice-robot",
        "Robot voice",
        "Solo voice",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::EE, bright: 0.8, direct: 0.05, unison: 3, spread: 4.0, stereo: 0.5, ..Formant::new() }))
            .amp(0.01, 0.2, 0.9, 0.1)
            .poly(8)
            .fx(FX.chorus(0.4, 0.4).verb(0.15, 0.4)),
        "Talk-box and vocoder flavoured voice",
    ),
    // Added later (a song keeps a preset by its place, so new ones go at the end whatever their family).
    // Cinematic.
    p(
        "fx-metal",
        "Metal and chains",
        "Metal and chains",
        Cinematic,
        3,
        kit(14).fx(FX.verb(0.35, 0.8)),
        "Chains, scrapes, anvils, pipes and clanks for tense film scores",
    ),
    p(
        "fx-metal-hall",
        "Factory hall",
        "Metal and chains",
        Cinematic,
        3,
        kit(14).fx(FX.echo(0.12, 0.75, 0.35).verb(0.6, 1.0)),
        "The same metal in a huge, empty factory",
    ),
    p(
        "fx-trailer",
        "Trailer hits",
        "Trailer FX",
        Cinematic,
        3,
        kit(15).fx(FX.verb(0.4, 0.95)),
        "Impacts, braams, risers, whooshes, sub drops and a heartbeat",
    ),
    p(
        "fx-trailer-tight",
        "Tight and punchy",
        "Trailer FX",
        Cinematic,
        3,
        kit(15).fx(FX.amp(Drive::Tape, 0.3, false).verb(0.15, 0.45)),
        "Trailer sounds, drier and harder",
    ),
    p(
        "metal-plate",
        "Metal plate",
        "Struck metal",
        Cinematic,
        4,
        Sound::new(Engine::Modal(Modal { hard: 0.7, click: 0.4, shorten: 0.3, release: 2.5, ..modal(modal::PLATE) })).poly(12).fx(FX.verb(0.4, 0.9)),
        "A struck steel plate: clanging, in key",
    ),
    p(
        "metal-pipe",
        "Steel pipe",
        "Struck metal",
        Cinematic,
        4,
        Sound::new(Engine::Modal(Modal { hard: 0.6, click: 0.3, shorten: 0.3, release: 2.0, ..modal(modal::PIPE) })).poly(12).fx(FX.verb(0.35, 0.85)),
        "Hollow steel pipes ringing",
    ),
    p(
        "metal-anvil",
        "Hammered steel",
        "Struck metal",
        Cinematic,
        5,
        Sound::new(Engine::Modal(Modal { hard: 0.9, click: 0.6, shorten: 0.4, release: 1.5, ..modal(modal::ANVIL) })).poly(12).fx(FX.verb(0.3, 0.8)),
        "Hammer blows on an anvil",
    ),
    p(
        "metal-bowed",
        "Bowed cymbal",
        "Bowed metal",
        Cinematic,
        5,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(1.2, 2.0, 0.85, 3.0), 0.2),
                Op::new(3.17, 0.35, env(1.5, 3.0, 0.6, 3.0), 0.3),
                Op::new(2.41, 0.5, env(2.0, 2.0, 0.8, 3.0), 0.2),
                Op::new(5.83, 0.25, env(2.0, 3.0, 0.5, 3.0), 0.3),
            ],
            algo: Algo::Pairs,
            feedback: 0.1,
            level: 0.8,
        }))
        .poly(10)
        .drift(4.0)
        .fx(FX.chorus(0.2, 0.15).verb(0.55, 1.0)),
        "An eerie, singing shimmer of bowed metal",
    ),
    p(
        "metal-saw",
        "Musical saw",
        "Bowed metal",
        Cinematic,
        5,
        Sound::new(Engine::Analog(Analog { w1: Wave::Sine, w2: Wave::Triangle, mix2: 0.15, filter: Filter::Lp12, cutoff: 6000.0, res: 0.0, env_amt: 0.0, vel_amt: 0.0, ..SYNTH }))
            .amp(0.25, 0.3, 0.9, 0.5)
            .mono(true, 0.15)
            .vibrato(6.0, 35.0, 0.3)
            .fx(FX.verb(0.4, 0.8)),
        "A bowed saw's wavering, ghostly song",
    )
    .root(),
    p(
        "metal-bowed-vibes",
        "Bowed vibraphone",
        "Bowed metal",
        Cinematic,
        5,
        Sound::new(Engine::Fm(Fm {
            ops: [
                Op::new(1.0, 1.0, env(0.6, 2.0, 0.9, 2.5), 0.2),
                Op::new(4.0, 0.15, env(0.8, 2.0, 0.5, 2.5), 0.3),
                Op::new(2.0, 0.3, env(0.7, 2.0, 0.8, 2.5), 0.2),
                Op::new(10.0, 0.05, env(1.0, 2.0, 0.3, 2.0), 0.3),
            ],
            algo: Algo::Pairs,
            feedback: 0.0,
            level: 0.8,
        }))
        .poly(10)
        .fx(FX.verb(0.5, 0.95)),
        "Pure, glowing tones of a bowed vibraphone bar",
    ),
    p(
        "braam",
        "Braam",
        "Braam",
        Cinematic,
        3,
        Sound::new(Engine::Analog(Analog {
            mix2: 0.6,
            semi2: 12.0,
            fine2: 6.0,
            sub: 0.5,
            unison: 5,
            spread: 10.0,
            stereo: 0.7,
            cutoff: 250.0,
            res: 0.25,
            env_amt: 3.0,
            fenv: env(0.15, 1.2, 0.35, 1.0),
            track: 0.3,
            vel_amt: 0.6,
            drive: 0.6,
            ..SYNTH
        }))
        .amp(0.02, 1.5, 0.8, 1.2)
        .fx(FX.amp(Drive::Warm, 0.4, false).eq(4.0, 0.0, 800.0, -2.0).verb(0.5, 1.0)),
        "The huge brassy blast of film trailers; try Power chords",
    ),
    p(
        "braam-distorted",
        "Distorted braam",
        "Braam",
        Cinematic,
        3,
        Sound::new(Engine::Analog(Analog {
            w2: Wave::Square,
            mix2: 0.7,
            semi2: 12.0,
            fine2: 9.0,
            sub: 0.6,
            unison: 5,
            spread: 14.0,
            stereo: 0.8,
            cutoff: 300.0,
            res: 0.35,
            env_amt: 3.5,
            fenv: env(0.1, 1.5, 0.4, 1.2),
            track: 0.3,
            vel_amt: 0.6,
            drive: 1.0,
            ..SYNTH
        }))
        .amp(0.02, 1.5, 0.85, 1.2)
        .fx(FX.amp(Drive::Fuzz, 0.5, false).eq(3.0, 0.0, 800.0, -3.0).verb(0.5, 1.0)),
        "A braam torn apart by distortion",
    ),
    p(
        "tension-drone",
        "Tension drone",
        "Tension",
        Cinematic,
        3,
        Sound::new(Engine::Analog(Analog { fine2: 18.0, cutoff: 400.0, res: 0.35, lfo_rate: 0.12, lfo_cut: 0.8, fenv: env(2.0, 2.0, 0.7, 3.0), ..PAD }))
            .amp(2.5, 1.0, 1.0, 3.0)
            .fx(FX.eq(2.0, 0.0, 800.0, -2.0).verb(0.6, 1.0)),
        "A slow, beating, uneasy drone",
    ),
    p(
        "tension-pulse",
        "Ticking pulse",
        "Tension",
        Cinematic,
        4,
        Sound::new(Engine::Analog(Analog { w1: Wave::Square, cutoff: 1800.0, env_amt: 2.0, fenv: env(0.001, 0.06, 0.0, 0.05), ..PLUCK_SYNTH }))
            .amp(0.001, 0.08, 0.0, 0.05)
            .fx(FX.echo(0.2, 0.25, 0.3).verb(0.2, 0.5)),
        "A short, ticking synth note; with Repeat on, a clock-like pulse",
    ),
    // Voices.
    p(
        "choir-epic",
        "Epic choir",
        "Choir",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { bright: 0.55, bloom: 0.4, bloom_time: 0.3, spread: 16.0, stereo: 0.9, ..CHOIR }))
            .amp(0.2, 0.4, 0.95, 0.8)
            .poly(12)
            .vibrato(5.0, 12.0, 0.3)
            .drift(6.0)
            .breathy()
            .fx(FX.eq(2.0, 1.5, 1200.0, 0.0).verb(0.55, 1.0)),
        "A massive choir for film battles and finales",
    ),
    p(
        "choir-boys",
        "Boys choir",
        "Choir",
        Voices,
        5,
        Sound::new(Engine::Formant(Formant { peaks: formant::OO, bright: 0.35, pure: 0.25, direct: 0.2, unison: 4, spread: 8.0, ..CHOIR }))
            .amp(0.2, 0.4, 0.9, 0.7)
            .poly(10)
            .vibrato(5.0, 5.0, 0.5)
            .drift(4.0)
            .breathy()
            .fx(FX.verb(0.5, 0.95)),
        "Pure, innocent cathedral voices",
    ),
    p(
        "choir-dark",
        "Dark choir",
        "Choir",
        Voices,
        3,
        Sound::new(Engine::Formant(Formant { peaks: formant::OH, bright: 0.3, growl: 0.05, spread: 10.0, ..CHOIR }))
            .amp(0.35, 0.5, 0.9, 0.9)
            .poly(10)
            .vibrato(4.5, 8.0, 0.5)
            .drift(5.0)
            .breathy()
            .fx(FX.eq(3.0, 0.0, 800.0, -3.0).verb(0.55, 1.0)),
        "Low, ominous voices",
    ),
    p(
        "choir-whisper",
        "Whispering choir",
        "Choir",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { bright: 0.2, direct: 0.05, air: 0.6, air_hz: 3500.0, air_q: 0.8, unison: 4, spread: 20.0, ..CHOIR }))
            .amp(0.15, 0.4, 0.9, 0.6)
            .poly(10)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.5, 0.95)),
        "Breathy, ghostly whispers",
    ),
    p(
        "choir-gospel",
        "Gospel choir",
        "Choir",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { bright: 0.5, spread: 12.0, ..CHOIR }))
            .amp(0.08, 0.3, 0.9, 0.4)
            .poly(12)
            .vibrato(5.5, 18.0, 0.3)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.35, 0.7)),
        "Warm, soulful voices",
    ),
    p(
        "voice-soprano",
        "Soprano",
        "Solo voice",
        Voices,
        5,
        Sound::new(Engine::Formant(Formant { peaks: formant::AH_HIGH, bright: 0.55, direct: 0.15, air: 0.04, ..Formant::new() }))
            .amp(0.06, 0.3, 0.9, 0.35)
            .mono(true, 0.05)
            .vibrato(5.8, 30.0, 0.25)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.4, 0.85)),
        "A clear, operatic soprano",
    )
    .root(),
    p(
        "voice-tenor",
        "Tenor",
        "Solo voice",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::AH, bright: 0.5, direct: 0.2, air: 0.04, ..Formant::new() }))
            .amp(0.06, 0.3, 0.9, 0.3)
            .mono(true, 0.05)
            .vibrato(5.5, 24.0, 0.3)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.35, 0.75)),
        "A ringing male voice",
    )
    .root(),
    p(
        "voice-bass",
        "Deep bass voice",
        "Solo voice",
        Voices,
        3,
        Sound::new(Engine::Formant(Formant { peaks: formant::OH, bright: 0.35, direct: 0.25, growl: 0.03, air: 0.03, ..Formant::new() }))
            .amp(0.08, 0.3, 0.9, 0.35)
            .mono(true, 0.06)
            .vibrato(5.0, 14.0, 0.35)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.35, 0.8)),
        "A low, resonant male voice",
    )
    .root(),
    p(
        "voice-breathy",
        "Breathy singer",
        "Solo voice",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::OO, bright: 0.3, direct: 0.2, air: 0.25, air_hz: 3000.0, ..Formant::new() }))
            .amp(0.06, 0.3, 0.85, 0.35)
            .mono(true, 0.08)
            .vibrato(5.0, 10.0, 0.5)
            .drift(8.0)
            .breathy()
            .fx(FX.chorus(0.15, 0.3).verb(0.4, 0.8)),
        "A soft, close, intimate voice",
    )
    .root(),
    p(
        "voice-throat",
        "Throat singing",
        "Solo voice",
        Voices,
        3,
        Sound::new(Engine::Formant(Formant {
            peaks: [(250.0, 1.0, 6.0), (1800.0, 1.0, 30.0), (2600.0, 0.3, 10.0), (0.0, 0.0, 1.0)],
            bright: 0.7,
            direct: 0.1,
            growl: 0.15,
            air: 0.02,
            ..Formant::new()
        }))
        .amp(0.15, 0.3, 0.95, 0.4)
        .mono(true, 0.1)
        .drift(3.0)
        .breathy()
        .fx(FX.verb(0.35, 0.8)),
        "A deep drone with a whistling overtone above it",
    )
    .root(),
    p(
        "voice-digital-choir",
        "Digital choir",
        "Synth voices",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { src: Wave::Square, peaks: formant::AH, bright: 0.6, direct: 0.1, unison: 4, spread: 10.0, stereo: 0.8, ..Formant::new() }))
            .amp(0.1, 0.4, 0.9, 0.6)
            .poly(10)
            .fx(FX.chorus(0.4, 0.3).verb(0.4, 0.85)),
        "Glassy, sampled 80s choir",
    ),
    p(
        "voice-vocoder",
        "Vocoder",
        "Synth voices",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::EE, bright: 0.85, direct: 0.05, unison: 2, spread: 6.0, stereo: 0.5, ..Formant::new() }))
            .amp(0.01, 0.2, 0.9, 0.15)
            .poly(8)
            .fx(FX.chorus(0.3, 0.6).phaser(0.2, 0.2).verb(0.2, 0.5)),
        "Robotic, talking synth chords",
    ),
    p(
        "voice-choir-pad",
        "Choir pad",
        "Synth voices",
        Voices,
        4,
        Sound::new(Engine::Formant(Formant { peaks: formant::OO, bright: 0.35, spread: 18.0, stereo: 1.0, air: 0.08, ..CHOIR }))
            .amp(1.0, 1.0, 1.0, 2.0)
            .poly(12)
            .fx(FX.chorus(0.3, 0.2).verb(0.6, 1.0)),
        "Slow, endless voices for ambient beds",
    ),
    // World.
    p(
        "flute-dizi",
        "Dizi",
        "Bamboo flute",
        World,
        6,
        Sound::new(Engine::Formant(Formant {
            pure: 0.45,
            bright: 0.45,
            peaks: [(2600.0, 0.4, 6.0), (0.0, 0.0, 1.0), (0.0, 0.0, 1.0), (0.0, 0.0, 1.0)],
            direct: 0.8,
            air: 0.22,
            chiff: 0.45,
            growl: 0.06,
            ..FLUTE
        }))
        .amp(0.03, 0.2, 0.9, 0.12)
        .mono(true, 0.06)
        .vibrato(5.5, 20.0, 0.3)
        .drift(6.0)
        .breathy()
        .fx(FX.verb(0.3, 0.6)),
        "Bright Chinese flute with a buzzing membrane",
    )
    .root(),
    p(
        "flute-xiao",
        "Xiao",
        "Bamboo flute",
        World,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.7, bright: 0.15, air: 0.35, air_q: 1.2, chiff: 0.35, ..FLUTE }))
            .amp(0.1, 0.3, 0.85, 0.3)
            .mono(true, 0.08)
            .vibrato(4.5, 12.0, 0.5)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.4, 0.8)),
        "Soft, dark Chinese end-blown flute",
    )
    .root(),
    p(
        "flute-quena",
        "Quena",
        "Bamboo flute",
        World,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.5, bright: 0.35, air: 0.3, air_q: 1.3, chiff: 0.6, ..FLUTE }))
            .amp(0.03, 0.2, 0.9, 0.15)
            .mono(true, 0.05)
            .vibrato(5.5, 18.0, 0.35)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.3, 0.7)),
        "Breathy notched flute of the Andes",
    )
    .root(),
    p(
        "flute-ney",
        "Ney",
        "Bamboo flute",
        World,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.4, bright: 0.2, air: 0.6, air_q: 0.9, chiff: 0.5, growl: 0.03, ..FLUTE }))
            .amp(0.12, 0.3, 0.85, 0.3)
            .mono(true, 0.1)
            .vibrato(4.8, 16.0, 0.6)
            .drift(8.0)
            .breathy()
            .fx(FX.verb(0.4, 0.85)),
        "Very breathy reed flute of Persia and Turkey",
    )
    .root(),
    p(
        "flute-bansuri-bass",
        "Bass bansuri",
        "Bamboo flute",
        World,
        4,
        Sound::new(Engine::Formant(Formant { pure: 0.65, bright: 0.18, air: 0.35, air_q: 1.2, chiff: 0.3, ..FLUTE }))
            .amp(0.1, 0.3, 0.9, 0.3)
            .mono(true, 0.1)
            .vibrato(4.3, 14.0, 0.6)
            .drift(6.0)
            .breathy()
            .fx(FX.verb(0.35, 0.75)),
        "Deep, meditative bamboo flute",
    )
    .root(),
    p(
        "flute-native",
        "Native flute",
        "Bamboo flute",
        World,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.55, bright: 0.25, air: 0.25, chiff: 0.4, growl: 0.02, ..FLUTE }))
            .amp(0.08, 0.3, 0.85, 0.25)
            .mono(true, 0.08)
            .vibrato(5.0, 14.0, 0.45)
            .drift(7.0)
            .breathy()
            .fx(FX.echo(0.12, 0.75, 0.3).verb(0.4, 0.85)),
        "Warm, haunting flute in the Native American style",
    )
    .root(),
    p(
        "bagpipes-highland",
        "Highland pipes",
        "Bagpipes",
        World,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.8, peaks: formant::NASAL, direct: 0.35, air: 0.02, reed2: 4.0, ..Formant::new() }))
            .amp(0.02, 0.1, 1.0, 0.08)
            .poly(6)
            .drift(2.0)
            .fx(FX.eq(0.0, 3.0, 1500.0, 2.0).verb(0.35, 0.8)),
        "Loud Scottish bagpipes over their drones",
    )
    .root()
    .drone(),
    p(
        "bagpipes-uilleann",
        "Uilleann pipes",
        "Bagpipes",
        World,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.55, peaks: formant::REED, direct: 0.45, air: 0.05, reed2: 3.0, ..Formant::new() }))
            .amp(0.02, 0.15, 0.95, 0.1)
            .poly(6)
            .vibrato(5.0, 6.0, 0.6)
            .drift(3.0)
            .fx(FX.verb(0.3, 0.7)),
        "Sweet, soft Irish pipes over their drones",
    )
    .root()
    .drone(),
    p(
        "bagpipes-gaita",
        "Gaita",
        "Bagpipes",
        World,
        5,
        Sound::new(Engine::Formant(Formant { bright: 0.7, peaks: formant::NASAL, direct: 0.5, air: 0.03, reed2: 6.0, ..Formant::new() }))
            .amp(0.02, 0.1, 1.0, 0.08)
            .poly(6)
            .drift(3.0)
            .fx(FX.verb(0.3, 0.7)),
        "The Galician bagpipe of northern Spain",
    )
    .root()
    .drone(),
    p(
        "tanpura",
        "Tanpura",
        "Tanpura",
        World,
        3,
        plucked(Pluck { bright: 0.6, decay: 9.0, damp: 0.2, pick: 0.2, buzz: 0.8, body: pluck::SITAR_BODY, body_mix: 0.5, release: 6.0, ..Pluck::new() })
            .poly(12)
            .fx(FX.verb(0.35, 0.8)),
        "Buzzing Indian drone lute; its strings ring on",
    ),
    p(
        "didgeridoo",
        "Didgeridoo",
        "Didgeridoo",
        World,
        3,
        Sound::new(Engine::Formant(Formant {
            peaks: [(200.0, 1.0, 4.0), (1100.0, 0.6, 6.0), (2200.0, 0.3, 6.0), (0.0, 0.0, 1.0)],
            bright: 0.4,
            direct: 0.2,
            growl: 0.12,
            air: 0.05,
            air_hz: 800.0,
            ..Formant::new()
        }))
        .amp(0.05, 0.2, 1.0, 0.2)
        .mono(true, 0.05)
        .drift(2.0)
        .fx(FX.verb(0.25, 0.6)),
        "The droning, growling wooden horn of Australia",
    )
    .root(),
    p(
        "guzheng",
        "Guzheng",
        "Guzheng",
        World,
        5,
        plucked(Pluck { bright: 0.7, decay: 4.5, damp: 0.3, pick: 0.1, body: pluck::KOTO_BODY, body_mix: 0.5, release: 1.5, ..Pluck::new() })
            .poly(16)
            .vibrato(5.5, 12.0, 0.4)
            .fx(FX.verb(0.35, 0.75)),
        "Shimmering Chinese zither",
    ),
    p(
        "kora",
        "Kora",
        "Kora",
        World,
        5,
        plucked(Pluck { excite: Excite::Finger, bright: 0.6, decay: 3.5, damp: 0.35, pick: 0.25, body: pluck::BANJO_BODY, body_mix: 0.45, release: 1.2, ..Pluck::new() })
            .poly(16)
            .fx(FX.verb(0.25, 0.6)),
        "Rippling West African harp-lute",
    ),
    // Winds.
    p(
        "bassoon",
        "Bassoon",
        "Bassoon",
        Winds,
        3,
        Sound::new(Engine::Formant(Formant {
            bright: 0.35,
            peaks: [(440.0, 1.0, 5.0), (1150.0, 0.5, 5.0), (2500.0, 0.2, 5.0), (0.0, 0.0, 1.0)],
            direct: 0.35,
            air: 0.04,
            chiff: 0.1,
            ..Formant::new()
        }))
        .amp(0.04, 0.2, 0.9, 0.12)
        .mono(true, 0.04)
        .vibrato(5.0, 10.0, 0.4)
        .drift(3.0)
        .breathy()
        .fx(FX.verb(0.25, 0.6)),
        "Woody, low double reed",
    )
    .root(),
    p(
        "piccolo",
        "Piccolo",
        "Flute",
        Winds,
        7,
        Sound::new(Engine::Formant(Formant { pure: 0.6, bright: 0.3, air: 0.1, chiff: 0.4, ..FLUTE }))
            .amp(0.03, 0.15, 0.9, 0.1)
            .mono(true, 0.02)
            .vibrato(5.5, 12.0, 0.3)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.25, 0.6)),
        "The flute's tiny, piercing sister",
    )
    .root(),
    p(
        "whistle-low",
        "Low whistle",
        "Tin whistle",
        Winds,
        5,
        Sound::new(Engine::Formant(Formant { pure: 0.7, bright: 0.18, air: 0.2, chiff: 0.45, ..FLUTE }))
            .amp(0.03, 0.15, 0.9, 0.12)
            .mono(true, 0.03)
            .vibrato(5.0, 10.0, 0.5)
            .drift(5.0)
            .breathy()
            .fx(FX.verb(0.35, 0.75)),
        "Mellow, haunting Irish low whistle",
    )
    .root(),
    p(
        "clarinet-bass",
        "Bass clarinet",
        "Clarinet",
        Winds,
        3,
        Sound::new(Engine::Formant(Formant {
            src: Wave::Square,
            bright: 0.3,
            peaks: [(900.0, 0.4, 3.0), (2000.0, 0.2, 4.0), (0.0, 0.0, 1.0), (0.0, 0.0, 1.0)],
            direct: 0.8,
            air: 0.07,
            chiff: 0.12,
            ..Formant::new()
        }))
        .amp(0.05, 0.2, 0.9, 0.15)
        .mono(true, 0.04)
        .vibrato(5.0, 4.0, 0.8)
        .drift(3.0)
        .breathy()
        .fx(FX.verb(0.25, 0.55)),
        "Dark, velvety low clarinet",
    )
    .root(),
    p(
        "sax-baritone",
        "Baritone sax",
        "Saxophone",
        Winds,
        3,
        Sound::new(Engine::Formant(Formant {
            bright: 0.4,
            peaks: formant::SAX,
            direct: 0.45,
            air: 0.1,
            chiff: 0.15,
            growl: 0.12,
            bloom: 0.2,
            bloom_time: 0.1,
            ..Formant::new()
        }))
        .amp(0.04, 0.2, 0.9, 0.15)
        .mono(true, 0.05)
        .vibrato(5.0, 12.0, 0.45)
        .drift(6.0)
        .breathy()
        .fx(FX.verb(0.25, 0.55)),
        "Big, honking low sax",
    )
    .root(),
    // Strings.
    p(
        "strings-tremolo",
        "Tremolo strings",
        "String section",
        Strings,
        4,
        Sound::new(Engine::Formant(Formant { direct: 0.5, bright: 0.55, unison: 5, spread: 12.0, stereo: 0.8, air: 0.03, ..BOWED }))
            .amp(0.05, 0.3, 0.9, 0.4)
            .vibrato(5.0, 6.0, 0.3)
            .fx(FX.tremolo(0.7, 12.0).verb(0.4, 0.85)),
        "Trembling, tense strings for suspense",
    ),
    p(
        "strings-low",
        "Dark low strings",
        "String section",
        Strings,
        3,
        Sound::new(Engine::Formant(Formant {
            peaks: formant::CELLO,
            direct: 0.45,
            bright: 0.4,
            unison: 5,
            spread: 10.0,
            stereo: 0.8,
            air: 0.02,
            bloom: 0.3,
            bloom_time: 0.2,
            ..BOWED
        }))
        .amp(0.3, 0.5, 1.0, 1.0)
        .vibrato(4.5, 6.0, 0.5)
        .fx(FX.eq(3.0, 0.0, 800.0, -2.0).verb(0.5, 1.0)),
        "Cellos and basses, low and brooding",
    ),
    p(
        "viola",
        "Solo viola",
        "Viola",
        Strings,
        4,
        Sound::new(Engine::Formant(Formant { peaks: [(220.0, 0.9, 5.0), (380.0, 0.8, 5.0), (900.0, 0.5, 4.0), (2400.0, 0.3, 4.0)], bright: 0.5, ..BOWED }))
            .amp(0.09, 0.3, 0.9, 0.25)
            .mono(true, 0.045)
            .vibrato(5.3, 16.0, 0.28)
            .drift(4.0)
            .fx(FX.verb(0.25, 0.6)),
        "Warm, husky middle strings",
    )
    .root(),
    // Brass.
    p(
        "horn-section",
        "Horn section",
        "French horn",
        Brass,
        4,
        Sound::new(Engine::Formant(Formant {
            bright: 0.35,
            peaks: [(400.0, 1.0, 4.0), (1000.0, 0.5, 4.0), (2500.0, 0.2, 4.0), (0.0, 0.0, 1.0)],
            bloom: 0.5,
            bloom_time: 0.25,
            unison: 4,
            spread: 8.0,
            stereo: 0.7,
            ..BRASS
        }))
        .amp(0.1, 0.3, 0.9, 0.5)
        .poly(8)
        .breathy()
        .fx(FX.verb(0.5, 0.95)),
        "Noble horns for heroic film themes",
    ),
];

/// How much louder or quieter each preset is played so that all of them sit at about the same loudness (dB, measured
/// by `tests::loudness`).
static TRIM: &[(&str, f32)] = &[
    ("kit-rock", -7.7),
    ("kit-big-room", -7.5),
    ("kit-pop", -5.6),
    ("kit-jazz", -3.1),
    ("kit-metal", -7.8),
    ("kit-lofi", -2.4),
    ("machine-808", -7.5),
    ("machine-909", -6.6),
    ("machine-trap", -6.0),
    ("machine-synthwave", -7.2),
    ("machine-glitch", -1.9),
    ("perc-latin", -5.0),
    ("perc-cajon", -3.5),
    ("perc-cinematic", -10.6),
    ("perc-tabla", -14.0),
    ("perc-dhol", -8.1),
    ("piano-grand", -0.9),
    ("piano-pop", 2.3),
    ("piano-felt", -5.0),
    ("piano-upright", 2.4),
    ("piano-honky", 2.0),
    ("piano-lofi", -4.0),
    ("piano-ambient", -4.5),
    ("ep-tine", -10.3),
    ("ep-suitcase", -8.8),
    ("ep-fm", -10.5),
    ("ep-reed", -8.5),
    ("ep-dusty", -10.3),
    ("organ-rock", -13.8),
    ("organ-jazz", -11.9),
    ("organ-gospel", -11.8),
    ("organ-church", -6.9),
    ("organ-combo", -11.8),
    ("organ-soft", -10.9),
    ("harpsichord", -3.7),
    ("clav", -0.8),
    ("acoustic-steel", -0.5),
    ("acoustic-finger", -14.9),
    ("acoustic-nylon", -15.4),
    ("acoustic-twelve", -0.8),
    ("acoustic-bedroom", -15.4),
    ("acoustic-flamenco", 2.5),
    ("electric-clean", -5.2),
    ("electric-chorus", -3.7),
    ("electric-crunch", -11.2),
    ("electric-lead", -8.1),
    ("electric-metal", -3.7),
    ("electric-fuzz", -4.6),
    ("electric-ambient", -4.0),
    ("electric-surf", -0.0),
    ("electric-funk", -1.0),
    ("electric-jangle", -3.8),
    ("electric-blues", -11.7),
    ("electric-dream", -6.3),
    ("electric-skank", -0.4),
    ("ukulele", -11.8),
    ("mandolin", -1.4),
    ("banjo", -3.0),
    ("bass-finger", -11.2),
    ("bass-pick", -5.5),
    ("bass-slap", -1.0),
    ("bass-upright", -13.4),
    ("bass-fretless", -10.5),
    ("synthbass-fat", -9.9),
    ("synthbass-acid", -15.4),
    ("synthbass-sub", -9.0),
    ("synthbass-reese", -11.3),
    ("synthbass-fm", -4.9),
    ("synthbass-funk", -12.6),
    ("violin", -10.0),
    ("cello", -5.4),
    ("contrabass", -5.3),
    ("strings-ensemble", -4.6),
    ("strings-cinematic", -3.8),
    ("strings-staccato", 4.3),
    ("strings-pizzicato", -9.6),
    ("harp", -13.7),
    ("flute", -7.4),
    ("flute-alto", -7.5),
    ("recorder", -8.1),
    ("panflute", -6.8),
    ("clarinet", -9.4),
    ("oboe", -3.3),
    ("sax-alto", -6.0),
    ("sax-tenor", -3.2),
    ("harmonica", -11.5),
    ("ocarina", -7.9),
    ("whistle-tin", -7.4),
    ("trumpet", -5.4),
    ("trumpet-muted", -1.6),
    ("trumpet-western", -5.4),
    ("trombone", -2.2),
    ("horn", -3.1),
    ("tuba", 2.7),
    ("brass-section", -3.9),
    ("brass-epic", -0.1),
    ("lead-saw", -11.8),
    ("lead-square", -13.1),
    ("lead-chip", -12.3),
    ("lead-sine", -10.4),
    ("lead-retro", -8.3),
    ("pad-warm", 0.8),
    ("pad-glass", -2.5),
    ("pad-dark", 6.0),
    ("pad-vapor", 1.8),
    ("pad-strings", -4.1),
    ("keys-poly", -9.5),
    ("keys-house", -10.1),
    ("keys-brass", -10.4),
    ("keys-supersaw", -9.3),
    ("keys-psych", -9.0),
    ("pluck-synth", -3.8),
    ("pluck-arp", -2.1),
    ("pluck-fm-bells", -10.9),
    ("marimba", -7.6),
    ("xylophone", -3.2),
    ("vibraphone", -8.6),
    ("glockenspiel", -7.8),
    ("celesta", -7.2),
    ("music-box", -7.5),
    ("kalimba", -7.9),
    ("steel-pan", -5.0),
    ("handpan", -7.2),
    ("tubular-bells", -8.3),
    ("church-bell", -5.5),
    ("gamelan", -7.2),
    ("toy-piano", -3.7),
    ("crotales", -9.2),
    ("singing-bowl", -11.1),
    ("sitar", 2.2),
    ("santoor", -10.5),
    ("koto", -0.9),
    ("shamisen", 1.3),
    ("oud", -0.4),
    ("harmonium", -4.4),
    ("accordion", -7.6),
    ("bansuri", -7.6),
    ("shakuhachi", -6.7),
    ("duduk", 0.2),
    ("shehnai", -4.2),
    ("erhu", -3.8),
    ("choir-aah", 3.2),
    ("choir-ooh", 1.6),
    ("choir-angels", 0.1),
    ("choir-hum", -4.4),
    ("choir-monks", 6.0),
    ("voice-ooh", -8.3),
    ("voice-aah", -3.4),
    ("voice-whistle", -8.2),
    ("voice-robot", -2.5),
    ("fx-metal", -11.3),
    ("fx-metal-hall", -11.1),
    ("fx-trailer", -12.9),
    ("fx-trailer-tight", -13.5),
    ("metal-plate", -4.8),
    ("metal-pipe", -8.1),
    ("metal-anvil", -4.9),
    ("metal-bowed", 1.5),
    ("metal-saw", -10.1),
    ("metal-bowed-vibes", -3.8),
    ("braam", -13.5),
    ("braam-distorted", -5.8),
    ("tension-drone", 6.9),
    ("tension-pulse", -1.4),
    ("choir-epic", 0.7),
    ("choir-boys", -3.9),
    ("choir-dark", 9.0),
    ("choir-whisper", -0.7),
    ("choir-gospel", 0.7),
    ("voice-soprano", -3.2),
    ("voice-tenor", 1.2),
    ("voice-bass", 5.3),
    ("voice-breathy", -2.3),
    ("voice-throat", -1.6),
    ("voice-digital-choir", -0.8),
    ("voice-vocoder", -3.1),
    ("voice-choir-pad", 10.1),
    ("flute-dizi", -5.5),
    ("flute-xiao", -8.1),
    ("flute-quena", -6.9),
    ("flute-ney", -7.1),
    ("flute-bansuri-bass", -7.0),
    ("flute-native", -7.4),
    ("bagpipes-highland", -6.4),
    ("bagpipes-uilleann", -5.3),
    ("bagpipes-gaita", -5.5),
    ("tanpura", -1.1),
    ("didgeridoo", -3.8),
    ("guzheng", -2.2),
    ("kora", -13.3),
    ("bassoon", 1.7),
    ("piccolo", -8.2),
    ("whistle-low", -7.3),
    ("clarinet-bass", -6.6),
    ("sax-baritone", 0.2),
    ("strings-tremolo", -4.6),
    ("strings-low", -7.8),
    ("viola", -6.4),
    ("horn-section", -3.3),
];

impl Preset {
    /// The sound as it is played: the preset's, evened out in loudness with the others.
    pub fn tuned(&self) -> Sound {
        let mut s = self.sound;
        if let Some((_, t)) = TRIM.iter().find(|(id, _)| *id == self.id) {
            s.gain += t;
        }
        s
    }
}

/// The preset at `i` (the first one when there is none).
pub fn preset(i: usize) -> &'static Preset {
    PRESETS.get(i).unwrap_or(&PRESETS[0])
}

/// A preset's place by its id.
pub fn find(id: &str) -> Option<usize> {
    PRESETS.iter().position(|p| p.id == id)
}

/// An instrument as a player sees it: its name, family and presets.
#[derive(Clone, Debug, PartialEq)]
pub struct Instrument {
    pub name: &'static str,
    pub group: Group,
    pub presets: Vec<usize>,
}

/// Every instrument, family by family, each with its presets in order.
pub fn instruments() -> Vec<Instrument> {
    let mut out: Vec<Instrument> = Vec::new();
    for g in Group::ALL {
        for (i, p) in PRESETS.iter().enumerate().filter(|(_, p)| p.group == g) {
            match out.iter_mut().find(|x| x.name == p.instrument) {
                Some(x) => x.presets.push(i),
                None => out.push(Instrument { name: p.instrument, group: g, presets: vec![i] }),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::Synth;

    #[test]
    fn ids_are_unique_and_tunings_exist() {
        for (i, a) in PRESETS.iter().enumerate() {
            assert!(PRESETS[i + 1..].iter().all(|b| b.id != a.id), "{} twice", a.id);
            assert_eq!(crate::music::tuning(a.tuning).id, a.tuning, "{}", a.id);
            assert!((1..=8).contains(&a.octave), "{}", a.id);
        }
        assert!(PRESETS.len() >= 190);
        let names: Vec<_> = instruments().iter().map(|i| i.name).collect();
        assert!(names.len() >= 75, "{}", names.len());
    }

    #[test]
    fn every_family_fits_its_list() {
        // The window lists 17 instruments of a family, and 17 presets of an instrument.
        for g in Group::ALL {
            let n = instruments().iter().filter(|i| i.group == g).count();
            assert!((1..=17).contains(&n), "{}: {n}", g.name());
        }
        assert!(instruments().iter().all(|i| i.presets.len() <= 17));
    }

    #[test]
    fn only_bagpipes_drone_and_they_can() {
        for p in PRESETS.iter().filter(|p| p.drone) {
            assert_eq!(p.instrument, "Bagpipes", "{}", p.id);
            assert!(p.sound.poly > 2, "{}: room for the drones and the tune", p.id);
        }
        assert!(PRESETS.iter().any(|p| p.drone));
    }

    #[test]
    fn every_preset_plays() {
        let sr = 48_000.0;
        for p in PRESETS {
            let mut s = Synth::new(&p.tuned(), sr, 120.0);
            let base = 12 * p.octave as u8;
            let keys = if p.is_drums() { vec![36, 38, 42] } else { vec![base, base + 4, base + 7] };
            for &k in &keys {
                s.note_on(k, 0.8);
            }
            let (mut l, mut r) = (vec![0.0; 24_000], vec![0.0; 24_000]);
            s.render(&mut l, &mut r);
            let peak = l.iter().chain(r.iter()).fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()), "{}", p.id);
            assert!(peak > 0.01 && peak < 4.0, "{}: {peak}", p.id);
        }
    }

    /// Prints how far each preset is from the common loudness, as lines for `TRIM`. Loudness is measured roughly as
    /// ears hear it: weighted like LUFS (less of the deep bass, more of the presence range), over 100 ms windows, the
    /// loudest third of them (a plucked note is as loud as its attack, not its tail).
    #[test]
    #[ignore]
    fn loudness() {
        use crate::dsp::core::Biquad;
        let sr = 48_000.0;
        let target = -20.0;
        for p in PRESETS {
            let mut s = Synth::new(&p.sound, sr, 100.0);
            let base = 12 * p.octave as u8;
            // A short phrase: a few notes one after another, then three together.
            let phrase: Vec<Vec<u8>> = if p.is_drums() {
                vec![vec![36], vec![42], vec![38, 42], vec![42], vec![36], vec![42], vec![38, 42], vec![42]]
            } else if p.chords == Chords::Root || p.sound.poly == 1 {
                vec![vec![base], vec![base + 2], vec![base + 4], vec![base + 7], vec![base + 4], vec![base + 2], vec![base], vec![base]]
            } else {
                vec![vec![base], vec![base + 4], vec![base + 7], vec![base + 12], vec![base, base + 4, base + 7], vec![], vec![], vec![]]
            };
            let step = (sr * 0.3) as usize;
            let (mut l, mut r) = (vec![0.0; step], vec![0.0; step]);
            let mut out = Vec::new();
            for keys in &phrase {
                for &k in keys {
                    s.note_on(k, 0.8);
                }
                l.fill(0.0);
                r.fill(0.0);
                s.render(&mut l, &mut r);
                for &k in keys {
                    s.note_off(k);
                }
                out.extend(l.iter().zip(r.iter()).map(|(a, b)| (*a, *b)));
            }
            let mut hp = [Biquad::highpass(60.0, 0.7, sr), Biquad::highpass(60.0, 0.7, sr)];
            let mut shelf = [Biquad::high_shelf(1500.0, 4.0, sr), Biquad::high_shelf(1500.0, 4.0, sr)];
            let win = (sr * 0.1) as usize;
            let mut windows: Vec<f64> = out
                .chunks(win)
                .map(|c| {
                    c.iter()
                        .map(|&(a, b)| {
                            let a = shelf[0].run(hp[0].run(a));
                            let b = shelf[1].run(hp[1].run(b));
                            f64::from(a * a + b * b) * 0.5
                        })
                        .sum::<f64>()
                        / c.len() as f64
                })
                .collect();
            windows.sort_by(|a, b| b.partial_cmp(a).unwrap());
            let top = &windows[..(windows.len() / 3).max(1)];
            let ms = top.iter().sum::<f64>() / top.len() as f64;
            let level = 10.0 * ms.max(1e-12).log10() as f32;
            let peak = out.iter().fold(0.0f32, |m, (a, b)| m.max(a.abs()).max(b.abs()));
            let trim = (target - level).clamp(-18.0, 18.0);
            let peak_after = 20.0 * peak.max(1e-9).log10() + trim;
            println!("    (\"{}\", {:.1}), // peak {:.1} dB", p.id, trim, peak_after);
        }
    }
}
