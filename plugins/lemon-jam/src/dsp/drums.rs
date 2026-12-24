// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Drum kits. A piece can play recordings of a real drum (`Piece::hits`); the others are made rather than recorded:
//! every such piece is a small recipe of sines, noise and filters.
//!
//! A kick is a sine that starts high and drops fast, with a click on top; a snare is two short tones and a burst of
//! filtered noise (the wires); a hi-hat is six square waves at clashing pitches through a high band-pass, the way the
//! classic drum machines made theirs; toms, congas and tablas are a drum head's few modes, bent down in pitch as the head
//! relaxes. A kit is a list of pieces, each on the key General MIDI gives it (36 kick, 38 snare, 42 closed hat...), so
//! the notes mean the same in any kit and in other programs. Pieces in the same choke group cut each other off, as a
//! closed hi-hat stops an open one.
//!
//! The film kits add struck and dragged metal (a chain's links are grains of noise striking a few metal modes; a scrape
//! is a tool catching and slipping on them) and a trailer's sounds: risers, falling subs, whooshes, cymbals played
//! backwards, a heartbeat, layered hits and braams.

use super::core::{key_hz, sin_turns, soft, t60, Biquad, Partial, Rng, Svf};
use super::recs;
use super::sampler::Hits;
use super::NoteInfo;

/// What a piece is made like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Kick,
    Snare,
    Clap,
    HatClosed,
    HatOpen,
    HatPedal,
    Crash,
    Ride,
    RideBell,
    China,
    Tom,
    Rim,
    CrossStick,
    Cowbell,
    Clave,
    Woodblock,
    Shaker,
    Tambourine,
    Conga,
    Bongo,
    Timbale,
    Triangle,
    Snap,
    Brush,
    /// The tabla's right drum: a bright rim stroke (Na), a ringing one (Tin), the open tone (Tun) and a damped slap (Te).
    TablaNa,
    TablaTin,
    TablaTun,
    TablaTe,
    /// The tabla's left drum: the bass that bends up (Ge) and its flat slap (Ke).
    Bayan,
    BayanKe,
    /// Both drums at once: Na with Ge, Tin with Ge.
    TablaDha,
    TablaDhin,
    Taiko,
    Timpani,
    /// A film trailer's low hit.
    Boom,
    Cajon,
    CajonSlap,
    Dhol,
    DholStick,
    Agogo,
    /// A chain's links rattling: thick at first, thinning as it settles (`snap`: how thick).
    Chain,
    /// Metal scraped: a tool catching and slipping, ringing the metal each time.
    Scrape,
    /// Struck steel: an anvil, a steel pipe, a sheet of metal that wobbles, a heavy industrial clank.
    Anvil,
    Pipe,
    Sheet,
    Clank,
    /// A clock's dry tick.
    Tick,
    /// Noise and tone rising for `decay` seconds, then stopping.
    Riser,
    /// A sub-bass that falls.
    SubDrop,
    /// Air rushing past over `decay` seconds.
    Whoosh,
    /// A cymbal played backwards: it swells for `decay` seconds and stops.
    Reverse,
    /// Lub, dub.
    Heartbeat,
    /// A trailer's layered hit: a falling sub, a crack, metal and a rumble at once.
    Impact,
    /// A huge brassy blast: detuned saws through a filter that opens wide and slowly closes.
    Braam,
}

/// A piece of a kit, on its key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub key: u8,
    pub name: &'static str,
    pub kind: Kind,
    /// The main pitch in Hz (what it means depends on the kind).
    pub pitch: f32,
    /// Seconds to -60 dB.
    pub decay: f32,
    /// Darker (0) to brighter or grittier (1).
    pub tone: f32,
    /// The attack's click or the noise's share, 0..1.
    pub snap: f32,
    pub level: f32,
    pub pan: f32,
    /// Pieces of the same group (not 0) cut each other off.
    pub choke: u8,
    /// Recordings of the piece: it plays them instead of being made (none: it is made from its recipe).
    pub hits: Hits,
}

const fn pc(key: u8, name: &'static str, kind: Kind, pitch: f32, decay: f32, tone: f32, snap: f32, level: f32) -> Piece {
    Piece { key, name, kind, pitch, decay, tone, snap, level, pan: 0.0, choke: 0, hits: Hits::NONE }
}

/// Plays a piece from recordings. Their `gain` makes them about as loud as the piece made from its recipe was (as
/// `dsp::tests::recorded_pieces_balance` measures), and at most 10 dB quieter than the piece's level would have them.
const fn rec(p: Piece, hits: Hits) -> Piece {
    Piece { hits, ..p }
}

/// Places a piece in the stereo field.
const fn at(p: Piece, pan: f32) -> Piece {
    Piece { pan, ..p }
}

/// Puts a piece in choke group `g`.
const fn choke(p: Piece, g: u8) -> Piece {
    Piece { choke: g, ..p }
}

/// A drum kit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kit {
    pub id: &'static str,
    pub name: &'static str,
    pub pieces: &'static [Piece],
}

impl Kit {
    pub fn piece(&self, key: u8) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.key == key)
    }
}

use Kind::*;

/// The General MIDI percussion every acoustic kit shares, from the toms down (bongos, congas, timbales, bells...).
macro_rules! percussion {
    () => {
        [
            at(pc(54, "Tambourine", Tambourine, 7000.0, 0.25, 0.6, 0.6, 0.5), 0.3),
            at(pc(56, "Cowbell", Cowbell, 560.0, 0.3, 0.5, 0.5, 0.45), 0.2),
            at(pc(60, "High bongo", Bongo, 420.0, 0.18, 0.5, 0.4, 0.6), 0.25),
            at(pc(61, "Low bongo", Bongo, 300.0, 0.22, 0.5, 0.4, 0.6), 0.15),
            at(pc(62, "Muted conga", Conga, 280.0, 0.08, 0.6, 0.7, 0.6), -0.2),
            at(pc(63, "Open conga", Conga, 260.0, 0.35, 0.5, 0.4, 0.65), -0.2),
            at(pc(64, "Low conga", Conga, 190.0, 0.45, 0.45, 0.4, 0.65), -0.3),
            at(pc(65, "High timbale", Timbale, 520.0, 0.4, 0.6, 0.5, 0.5), 0.3),
            at(pc(66, "Low timbale", Timbale, 380.0, 0.45, 0.6, 0.5, 0.5), 0.35),
            at(pc(67, "High agogo", Agogo, 900.0, 0.35, 0.5, 0.3, 0.4), -0.3),
            at(pc(68, "Low agogo", Agogo, 650.0, 0.4, 0.5, 0.3, 0.4), -0.3),
            at(pc(69, "Cabasa", Shaker, 6500.0, 0.09, 0.7, 0.6, 0.35), 0.4),
            at(pc(70, "Maracas", Shaker, 8000.0, 0.06, 0.6, 0.5, 0.35), -0.4),
            at(pc(75, "Claves", Clave, 2500.0, 0.07, 0.5, 0.3, 0.45), 0.2),
            at(pc(76, "High wood block", Woodblock, 1100.0, 0.08, 0.5, 0.3, 0.5), 0.3),
            at(pc(77, "Low wood block", Woodblock, 800.0, 0.09, 0.5, 0.3, 0.5), 0.3),
            choke(at(pc(80, "Muted triangle", Triangle, 3200.0, 0.12, 0.6, 0.3, 0.3), 0.4), 2),
            choke(at(pc(81, "Open triangle", Triangle, 3200.0, 2.2, 0.6, 0.3, 0.3), 0.4), 2),
            at(pc(82, "Shaker", Shaker, 7000.0, 0.1, 0.6, 0.5, 0.4), -0.3),
        ]
    };
}

const fn join<const A: usize, const B: usize, const N: usize>(a: [Piece; A], b: [Piece; B]) -> [Piece; N] {
    let mut out = [pc(0, "", Kick, 0.0, 0.0, 0.0, 0.0, 0.0); N];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    let mut j = 0;
    while j < B {
        out[A + j] = b[j];
        j += 1;
    }
    out
}

const PERC: [Piece; 19] = percussion!();

/// The same percussion recorded, for the acoustic kits (the timbales are still made).
const LIVE: [Piece; 19] = [
    rec(PERC[0], recs::PC_TAMB.gain(-4.0)),
    rec(PERC[1], recs::PC_COWBELL.gain(8.0)),
    rec(PERC[2], recs::PC_BONGO_HI.gain(6.5)),
    rec(PERC[3], recs::PC_BONGO_LO.gain(9.0)),
    rec(PERC[4], recs::PC_CONGA_MUTE.gain(3.0)),
    rec(PERC[5], recs::PC_CONGA.gain(8.0)),
    rec(PERC[6], recs::PC_CONGA.tune(-4.0).gain(8.0)),
    PERC[7],
    PERC[8],
    rec(PERC[9], recs::PC_AGOGO_HI.gain(8.5)),
    rec(PERC[10], recs::PC_AGOGO_LO.gain(5.5)),
    rec(PERC[11], recs::PC_CABASA.gain(-4.5)),
    rec(PERC[12], recs::PC_SHAKER.tune(3.0).gain(-8.5)),
    rec(PERC[13], recs::PC_CLAVES.gain(5.5)),
    rec(PERC[14], recs::PC_WOOD.gain(2.0)),
    rec(PERC[15], recs::PC_WOOD.tune(-4.0).gain(1.5)),
    rec(PERC[16], recs::PC_TRIANGLE_MUTE.gain(8.5)),
    rec(PERC[17], recs::PC_TRIANGLE.gain(10.0)),
    rec(PERC[18], recs::PC_SHAKER.gain(-4.5)),
];

/// A rock kit in a live room.
const ROCK: [Piece; 37] = join(
    [
        rec(pc(35, "Kick 2", Kick, 55.0, 0.45, 0.4, 0.5, 1.0), recs::VD_KICK.tune(-1.5).gain(8.0)),
        rec(pc(36, "Kick", Kick, 58.0, 0.38, 0.45, 0.65, 1.0), recs::VD_KICK.gain(7.5)),
        rec(pc(37, "Side stick", CrossStick, 900.0, 0.06, 0.5, 0.5, 0.6), recs::VD_STICK.gain(-0.5)),
        rec(pc(38, "Snare", Snare, 190.0, 0.32, 0.55, 0.65, 0.9), recs::VD_SNARE.gain(9.5)),
        rec(pc(39, "Clap", Clap, 1200.0, 0.22, 0.5, 0.5, 0.7), recs::PC_CLAP.gain(-3.5)),
        rec(pc(40, "Snare rim shot", Snare, 230.0, 0.3, 0.75, 0.75, 0.95), recs::VD_RIM.gain(10.0)),
        at(rec(pc(41, "Floor tom", Tom, 82.0, 0.7, 0.45, 0.4, 0.85), recs::VD_TOM_LO.tune(-5.5).gain(9.0)), -0.35),
        choke(at(rec(pc(42, "Closed hi-hat", HatClosed, 400.0, 0.06, 0.6, 0.5, 0.55), recs::VD_HAT.gain(-10.0)), 0.35), 1),
        at(rec(pc(43, "Floor tom high", Tom, 98.0, 0.6, 0.45, 0.4, 0.85), recs::VD_TOM_LO.tune(-2.5).gain(9.0)), -0.3),
        choke(at(rec(pc(44, "Pedal hi-hat", HatPedal, 400.0, 0.05, 0.5, 0.4, 0.45), recs::VD_HAT_PEDAL.gain(-10.0)), 0.35), 1),
        at(rec(pc(45, "Low tom", Tom, 115.0, 0.55, 0.45, 0.4, 0.8), recs::VD_TOM_LO.gain(9.0)), -0.15),
        choke(at(rec(pc(46, "Open hi-hat", HatOpen, 400.0, 0.6, 0.6, 0.5, 0.5), recs::VD_HAT_OPEN.gain(-6.5)), 0.35), 1),
        at(rec(pc(47, "Mid tom", Tom, 140.0, 0.5, 0.5, 0.4, 0.8), recs::VD_TOM_LO.tune(3.5).gain(9.5)), 0.05),
        at(rec(pc(48, "High mid tom", Tom, 165.0, 0.45, 0.5, 0.4, 0.8), recs::VD_TOM_HI.tune(-1.5).gain(8.5)), 0.15),
        at(rec(pc(49, "Crash", Crash, 420.0, 2.2, 0.6, 0.5, 0.55), recs::VD_CRASH.gain(-0.5)), -0.4),
        at(rec(pc(50, "High tom", Tom, 190.0, 0.42, 0.5, 0.4, 0.8), recs::VD_TOM_HI.tune(1.0).gain(8.5)), 0.25),
        at(rec(pc(51, "Ride", Ride, 380.0, 2.8, 0.45, 0.4, 0.45), recs::VD_RIDE.gain(-4.5)), 0.45),
        at(pc(52, "China", China, 360.0, 1.6, 0.8, 0.6, 0.5), -0.45),
        at(rec(pc(53, "Ride bell", RideBell, 640.0, 2.0, 0.6, 0.4, 0.45), recs::VD_BELL.gain(4.0)), 0.45),
        at(rec(pc(55, "Splash", Crash, 600.0, 0.9, 0.7, 0.5, 0.45), recs::VD_CRASH.tune(5.0).gain(-2.0)), -0.3),
        at(rec(pc(57, "Crash 2", Crash, 380.0, 2.6, 0.55, 0.5, 0.55), recs::VD_CRASH.tune(-1.5)), 0.4),
        at(rec(pc(59, "Ride 2", Ride, 340.0, 3.0, 0.4, 0.4, 0.45), recs::VD_RIDE.tune(-1.5).gain(-4.5)), 0.4),
    ],
    [LIVE[0], LIVE[1], LIVE[2], LIVE[3], LIVE[4], LIVE[5], LIVE[6], LIVE[7], LIVE[8], LIVE[9], LIVE[10], LIVE[11], LIVE[12], LIVE[13], LIVE[14]],
);

/// A tight, dry studio kit for pop.
const POP: [Piece; 30] = join(
    [
        rec(pc(35, "Kick 2", Kick, 60.0, 0.3, 0.5, 0.6, 1.0), recs::VD_KICK.tune(-1.0).gain(7.0)),
        rec(pc(36, "Kick", Kick, 62.0, 0.28, 0.55, 0.75, 1.0), recs::VD_KICK.tune(0.5).gain(6.5)),
        rec(pc(37, "Side stick", CrossStick, 950.0, 0.05, 0.55, 0.5, 0.6), recs::VD_STICK.tune(0.5).gain(-1.0)),
        rec(pc(38, "Snare", Snare, 210.0, 0.22, 0.65, 0.6, 0.9), recs::VD_SNARE.tune(1.0).gain(8.0)),
        rec(pc(39, "Clap", Clap, 1300.0, 0.18, 0.55, 0.5, 0.75), recs::PC_CLAP.gain(-3.5)),
        rec(pc(40, "Snare 2", Snare, 240.0, 0.2, 0.75, 0.7, 0.9), recs::VD_RIM.tune(1.0).gain(8.0)),
        at(rec(pc(41, "Floor tom", Tom, 90.0, 0.45, 0.5, 0.4, 0.8), recs::VD_TOM_LO.tune(-4.0).gain(8.0)), -0.35),
        choke(at(rec(pc(42, "Closed hi-hat", HatClosed, 420.0, 0.05, 0.65, 0.5, 0.5), recs::VD_HAT.gain(-10.0)), 0.3), 1),
        at(rec(pc(43, "Floor tom high", Tom, 105.0, 0.42, 0.5, 0.4, 0.8), recs::VD_TOM_LO.tune(-1.5).gain(8.0)), -0.3),
        choke(at(rec(pc(44, "Pedal hi-hat", HatPedal, 420.0, 0.04, 0.5, 0.4, 0.4), recs::VD_HAT_PEDAL.gain(-10.0)), 0.3), 1),
        at(rec(pc(45, "Low tom", Tom, 120.0, 0.4, 0.5, 0.4, 0.8), recs::VD_TOM_LO.tune(1.0).gain(8.0)), -0.15),
        choke(at(rec(pc(46, "Open hi-hat", HatOpen, 420.0, 0.45, 0.65, 0.5, 0.45), recs::VD_HAT_OPEN.gain(-7.5)), 0.3), 1),
        at(rec(pc(47, "Mid tom", Tom, 145.0, 0.38, 0.5, 0.4, 0.8), recs::VD_TOM_HI.tune(-4.0).gain(7.0)), 0.05),
        at(rec(pc(48, "High mid tom", Tom, 170.0, 0.35, 0.5, 0.4, 0.8), recs::VD_TOM_HI.tune(-1.0).gain(7.5)), 0.15),
        at(rec(pc(49, "Crash", Crash, 440.0, 1.8, 0.65, 0.5, 0.5), recs::VD_CRASH.tune(0.5).gain(-0.5)), -0.4),
        at(rec(pc(50, "High tom", Tom, 195.0, 0.33, 0.5, 0.4, 0.8), recs::VD_TOM_HI.tune(1.5).gain(7.5)), 0.25),
        at(rec(pc(51, "Ride", Ride, 400.0, 2.4, 0.5, 0.4, 0.4), recs::VD_RIDE.gain(-4.5)), 0.45),
        at(pc(52, "China", China, 380.0, 1.3, 0.8, 0.6, 0.45), -0.45),
        at(rec(pc(53, "Ride bell", RideBell, 660.0, 1.8, 0.6, 0.4, 0.4), recs::VD_BELL.gain(4.0)), 0.45),
        at(rec(pc(55, "Splash", Crash, 620.0, 0.8, 0.7, 0.5, 0.4), recs::VD_CRASH.tune(5.0).gain(-2.5)), -0.3),
        at(rec(pc(57, "Crash 2", Crash, 400.0, 2.0, 0.6, 0.5, 0.5), recs::VD_CRASH.tune(-1.0).gain(-0.5)), 0.4),
    ],
    [LIVE[0], LIVE[1], LIVE[12], LIVE[13], LIVE[14], LIVE[16], LIVE[17], LIVE[18], at(pc(58, "Finger snap", Snap, 2400.0, 0.05, 0.6, 0.5, 0.6), 0.2)],
);

/// A jazz kit played with brushes.
const JAZZ: [Piece; 24] = join(
    [
        rec(pc(35, "Kick 2", Kick, 52.0, 0.5, 0.3, 0.25, 0.8), recs::SW_KICK.tune(-1.0).gain(10.5)),
        rec(pc(36, "Kick", Kick, 55.0, 0.45, 0.3, 0.3, 0.85), recs::SW_KICK.gain(10.5)),
        rec(pc(37, "Side stick", CrossStick, 850.0, 0.06, 0.45, 0.5, 0.55), recs::VD_STICK.gain(-0.5)),
        rec(pc(38, "Brush snare", Brush, 200.0, 0.35, 0.4, 0.6, 0.7), recs::SW_SNARE.gain(-6.0)),
        rec(pc(39, "Brush swish", Brush, 180.0, 0.6, 0.3, 0.3, 0.55), recs::SW_SWISH.gain(-7.5)),
        rec(pc(40, "Snare", Snare, 220.0, 0.28, 0.45, 0.5, 0.75), recs::VD_SNARE.tune(1.0).gain(8.5)),
        at(rec(pc(41, "Floor tom", Tom, 88.0, 0.6, 0.35, 0.25, 0.7), recs::SW_TOM_LO.tune(-1.5).gain(6.5)), -0.35),
        choke(at(rec(pc(42, "Closed hi-hat", HatClosed, 360.0, 0.07, 0.45, 0.4, 0.45), recs::SW_HAT.gain(-10.0)), 0.35), 1),
        at(rec(pc(43, "Floor tom high", Tom, 100.0, 0.55, 0.35, 0.25, 0.7), recs::SW_TOM_LO.tune(1.0).gain(7.0)), -0.3),
        choke(at(rec(pc(44, "Pedal hi-hat", HatPedal, 360.0, 0.06, 0.4, 0.3, 0.45), recs::SW_HAT_PEDAL.gain(-10.0)), 0.35), 1),
        at(rec(pc(45, "Low tom", Tom, 125.0, 0.5, 0.35, 0.25, 0.7), recs::SW_TOM_HI.tune(-3.5).gain(6.5)), -0.15),
        choke(at(rec(pc(46, "Open hi-hat", HatOpen, 360.0, 0.7, 0.45, 0.4, 0.4), recs::SW_HAT_OPEN.gain(-4.0)), 0.35), 1),
        at(rec(pc(47, "Mid tom", Tom, 150.0, 0.45, 0.4, 0.25, 0.7), recs::SW_TOM_HI.gain(7.0)), 0.05),
        at(rec(pc(48, "High mid tom", Tom, 175.0, 0.42, 0.4, 0.25, 0.7), recs::SW_TOM_HI.tune(2.5).gain(7.0)), 0.15),
        at(rec(pc(49, "Crash", Crash, 360.0, 2.6, 0.45, 0.4, 0.45), recs::SW_CRASH.gain(1.5)), -0.4),
        at(rec(pc(50, "High tom", Tom, 200.0, 0.4, 0.4, 0.25, 0.7), recs::SW_TOM_HI.tune(4.5).gain(7.5)), 0.25),
        at(rec(pc(51, "Ride", Ride, 330.0, 3.5, 0.4, 0.35, 0.5), recs::SW_RIDE.gain(-3.0)), 0.45),
        at(rec(pc(53, "Ride bell", RideBell, 600.0, 2.4, 0.5, 0.35, 0.45), recs::VD_BELL.tune(-1.0).gain(4.0)), 0.45),
        at(rec(pc(59, "Ride 2", Ride, 300.0, 4.0, 0.35, 0.35, 0.45), recs::SW_RIDE.tune(-1.5).gain(-3.5)), 0.4),
    ],
    [LIVE[0], LIVE[13], LIVE[14], LIVE[17], LIVE[18]],
);

/// A metal kit: a clicky kick, a cracking snare.
const METAL: [Piece; 24] = join(
    [
        pc(35, "Kick 2", Kick, 62.0, 0.25, 0.6, 0.95, 1.0),
        pc(36, "Kick", Kick, 64.0, 0.22, 0.65, 1.0, 1.0),
        rec(pc(37, "Side stick", CrossStick, 1000.0, 0.05, 0.6, 0.6, 0.6), recs::VD_STICK.tune(1.0).gain(-1.0)),
        rec(pc(38, "Snare", Snare, 230.0, 0.28, 0.85, 0.75, 1.0), recs::VD_SNARE.tune(1.0).gain(10.0)),
        rec(pc(39, "Clap", Clap, 1300.0, 0.2, 0.6, 0.5, 0.7), recs::PC_CLAP.gain(-3.0)),
        rec(pc(40, "Snare rim shot", Snare, 260.0, 0.3, 0.95, 0.8, 1.0), recs::VD_RIM.tune(0.5).gain(10.0)),
        at(rec(pc(41, "Floor tom", Tom, 78.0, 0.55, 0.6, 0.55, 0.9), recs::VD_TOM_LO.tune(-6.5).gain(8.0)), -0.35),
        choke(at(rec(pc(42, "Closed hi-hat", HatClosed, 440.0, 0.05, 0.75, 0.5, 0.5), recs::VD_HAT.gain(-10.0)), 0.35), 1),
        at(rec(pc(43, "Floor tom high", Tom, 94.0, 0.5, 0.6, 0.55, 0.9), recs::VD_TOM_LO.tune(-3.5).gain(8.5)), -0.3),
        choke(at(rec(pc(44, "Pedal hi-hat", HatPedal, 440.0, 0.04, 0.6, 0.4, 0.45), recs::VD_HAT_PEDAL.gain(-10.0)), 0.35), 1),
        at(rec(pc(45, "Low tom", Tom, 112.0, 0.45, 0.6, 0.55, 0.9), recs::VD_TOM_LO.gain(8.5)), -0.15),
        choke(at(rec(pc(46, "Open hi-hat", HatOpen, 440.0, 0.5, 0.75, 0.5, 0.45), recs::VD_HAT_OPEN.gain(-7.0)), 0.35), 1),
        at(rec(pc(47, "Mid tom", Tom, 136.0, 0.42, 0.6, 0.55, 0.9), recs::VD_TOM_LO.tune(3.0).gain(8.5)), 0.05),
        at(rec(pc(48, "High mid tom", Tom, 160.0, 0.4, 0.6, 0.55, 0.9), recs::VD_TOM_HI.tune(-2.0).gain(8.0)), 0.15),
        at(rec(pc(49, "Crash", Crash, 460.0, 2.0, 0.75, 0.6, 0.55), recs::VD_CRASH.tune(1.0).gain(-0.5)), -0.4),
        at(rec(pc(50, "High tom", Tom, 185.0, 0.38, 0.6, 0.55, 0.9), recs::VD_TOM_HI.tune(0.5).gain(8.0)), 0.25),
        at(rec(pc(51, "Ride", Ride, 420.0, 2.2, 0.6, 0.5, 0.45), recs::VD_RIDE.tune(0.5).gain(-4.5)), 0.45),
        at(pc(52, "China", China, 380.0, 1.6, 0.95, 0.7, 0.55), -0.45),
        at(rec(pc(53, "Ride bell", RideBell, 700.0, 2.0, 0.7, 0.5, 0.5), recs::VD_BELL.gain(4.0)), 0.45),
        at(rec(pc(55, "Splash", Crash, 650.0, 0.8, 0.8, 0.6, 0.45), recs::VD_CRASH.tune(5.5).gain(-2.5)), -0.3),
        at(rec(pc(57, "Crash 2", Crash, 420.0, 2.2, 0.7, 0.6, 0.55), recs::VD_CRASH.tune(-0.5).gain(-0.5)), 0.4),
    ],
    [LIVE[0], LIVE[1], LIVE[18]],
);

/// The classic analog drum machine of hip hop and trap: the long boom of its kick.
const EIGHT_O_EIGHT: [Piece; 27] = join(
    [
        pc(35, "Long kick", Kick, 48.0, 1.6, 0.25, 0.1, 1.0),
        pc(36, "Kick", Kick, 52.0, 0.9, 0.3, 0.15, 1.0),
        pc(37, "Rim shot", Rim, 1650.0, 0.03, 0.5, 0.4, 0.6),
        pc(38, "Snare", Snare, 240.0, 0.2, 0.6, 0.55, 0.85),
        pc(39, "Hand clap", Clap, 1100.0, 0.25, 0.5, 0.5, 0.8),
        pc(40, "Snare 2", Snare, 280.0, 0.15, 0.75, 0.65, 0.85),
        at(pc(41, "Low tom", Tom, 85.0, 0.5, 0.2, 0.05, 0.8), -0.35),
        choke(at(pc(42, "Closed hi-hat", HatClosed, 400.0, 0.045, 0.5, 0.3, 0.5), 0.3), 1),
        at(pc(43, "Low tom 2", Tom, 100.0, 0.45, 0.2, 0.05, 0.8), -0.3),
        choke(at(pc(44, "Pedal hi-hat", HatPedal, 400.0, 0.06, 0.5, 0.3, 0.45), 0.3), 1),
        at(pc(45, "Mid tom", Tom, 130.0, 0.4, 0.2, 0.05, 0.8), -0.1),
        choke(at(pc(46, "Open hi-hat", HatOpen, 400.0, 0.4, 0.5, 0.3, 0.45), 0.3), 1),
        at(pc(47, "Mid tom 2", Tom, 150.0, 0.38, 0.2, 0.05, 0.8), 0.05),
        at(pc(48, "High tom", Tom, 180.0, 0.35, 0.2, 0.05, 0.8), 0.15),
        at(pc(49, "Cymbal", Crash, 380.0, 1.8, 0.5, 0.4, 0.45), -0.4),
        at(pc(50, "High tom 2", Tom, 210.0, 0.33, 0.2, 0.05, 0.8), 0.25),
        at(pc(51, "Ride", Ride, 380.0, 1.6, 0.45, 0.3, 0.4), 0.45),
        at(pc(56, "Cowbell", Cowbell, 560.0, 0.25, 0.5, 0.3, 0.5), 0.2),
        at(pc(57, "Cymbal 2", Crash, 360.0, 2.2, 0.5, 0.4, 0.45), 0.4),
        at(pc(75, "Claves", Clave, 2500.0, 0.05, 0.5, 0.3, 0.5), 0.2),
        at(pc(62, "High conga", Conga, 320.0, 0.2, 0.3, 0.1, 0.6), -0.2),
        at(pc(63, "Mid conga", Conga, 240.0, 0.25, 0.3, 0.1, 0.6), -0.2),
        at(pc(64, "Low conga", Conga, 170.0, 0.3, 0.3, 0.1, 0.6), -0.3),
        at(pc(70, "Maracas", Shaker, 8000.0, 0.04, 0.6, 0.5, 0.4), -0.4),
    ],
    [at(pc(58, "Finger snap", Snap, 2400.0, 0.05, 0.6, 0.5, 0.6), 0.2), PERC[18], PERC[0]],
);

/// The other classic machine, of house and techno: a punchy kick, a bright snare.
const NINE_O_NINE: [Piece; 24] = join(
    [
        pc(35, "Kick 2", Kick, 52.0, 0.55, 0.55, 0.6, 1.0),
        pc(36, "Kick", Kick, 54.0, 0.45, 0.6, 0.7, 1.0),
        pc(37, "Rim shot", Rim, 1700.0, 0.035, 0.6, 0.5, 0.6),
        pc(38, "Snare", Snare, 200.0, 0.25, 0.7, 0.7, 0.9),
        pc(39, "Hand clap", Clap, 1200.0, 0.3, 0.55, 0.5, 0.8),
        pc(40, "Snare 2", Snare, 230.0, 0.2, 0.8, 0.75, 0.9),
        at(pc(41, "Low tom", Tom, 90.0, 0.45, 0.4, 0.3, 0.8), -0.35),
        choke(at(pc(42, "Closed hi-hat", HatClosed, 450.0, 0.05, 0.65, 0.5, 0.55), 0.3), 1),
        at(pc(43, "Low tom 2", Tom, 105.0, 0.42, 0.4, 0.3, 0.8), -0.3),
        choke(at(pc(44, "Pedal hi-hat", HatPedal, 450.0, 0.05, 0.6, 0.4, 0.45), 0.3), 1),
        at(pc(45, "Mid tom", Tom, 135.0, 0.4, 0.4, 0.3, 0.8), -0.1),
        choke(at(pc(46, "Open hi-hat", HatOpen, 450.0, 0.35, 0.65, 0.5, 0.5), 0.3), 1),
        at(pc(47, "Mid tom 2", Tom, 155.0, 0.38, 0.4, 0.3, 0.8), 0.05),
        at(pc(48, "High tom", Tom, 180.0, 0.35, 0.4, 0.3, 0.8), 0.15),
        at(pc(49, "Crash", Crash, 450.0, 1.6, 0.7, 0.5, 0.5), -0.4),
        at(pc(50, "High tom 2", Tom, 205.0, 0.33, 0.4, 0.3, 0.8), 0.25),
        at(pc(51, "Ride", Ride, 420.0, 1.8, 0.6, 0.4, 0.45), 0.45),
        at(pc(53, "Ride bell", RideBell, 680.0, 1.4, 0.6, 0.4, 0.4), 0.45),
        at(pc(56, "Cowbell", Cowbell, 590.0, 0.22, 0.5, 0.3, 0.45), 0.2),
        at(pc(57, "Crash 2", Crash, 420.0, 1.8, 0.7, 0.5, 0.5), 0.4),
    ],
    [PERC[13], PERC[18], at(pc(58, "Finger snap", Snap, 2400.0, 0.05, 0.6, 0.5, 0.6), 0.2), PERC[0]],
);

/// A dusty, soft kit for lo-fi beats.
const LOFI: [Piece; 20] = join(
    [
        rec(pc(35, "Kick 2", Kick, 54.0, 0.35, 0.25, 0.3, 0.9), recs::VD_KICK.tune(-2.5).gain(7.0)),
        rec(pc(36, "Kick", Kick, 56.0, 0.32, 0.3, 0.35, 0.95), recs::VD_KICK.tune(-1.0).gain(7.0)),
        rec(pc(37, "Side stick", CrossStick, 820.0, 0.07, 0.35, 0.5, 0.6), recs::VD_STICK.tune(-1.0)),
        rec(pc(38, "Snare", Snare, 185.0, 0.26, 0.35, 0.55, 0.8), recs::VD_SNARE.tune(-1.0).gain(8.0)),
        rec(pc(39, "Clap", Clap, 1000.0, 0.22, 0.35, 0.5, 0.7), recs::PC_CLAP.gain(-4.5)),
        rec(pc(40, "Snare 2", Snare, 210.0, 0.22, 0.4, 0.6, 0.8), recs::VD_RIM.tune(-1.0).gain(8.0)),
        at(rec(pc(41, "Low tom", Tom, 95.0, 0.45, 0.25, 0.3, 0.7), recs::VD_TOM_LO.tune(-3.0).gain(8.0)), -0.3),
        choke(at(rec(pc(42, "Closed hi-hat", HatClosed, 380.0, 0.05, 0.35, 0.4, 0.4), recs::VD_HAT.tune(-1.0).gain(-10.0)), 0.3), 1),
        choke(at(rec(pc(44, "Pedal hi-hat", HatPedal, 380.0, 0.05, 0.3, 0.3, 0.35), recs::VD_HAT_PEDAL.tune(-1.0).gain(-10.0)), 0.3), 1),
        at(rec(pc(45, "Mid tom", Tom, 125.0, 0.4, 0.25, 0.3, 0.7), recs::VD_TOM_LO.tune(1.5).gain(8.0)), 0.0),
        choke(at(rec(pc(46, "Open hi-hat", HatOpen, 380.0, 0.35, 0.35, 0.4, 0.35), recs::VD_HAT_OPEN.tune(-1.0).gain(-8.0)), 0.3), 1),
        at(rec(pc(47, "High tom", Tom, 160.0, 0.35, 0.25, 0.3, 0.7), recs::VD_TOM_HI.tune(-2.0).gain(7.0)), 0.2),
        at(rec(pc(49, "Crash", Crash, 360.0, 1.4, 0.35, 0.4, 0.35), recs::VD_CRASH.tune(-1.0).gain(-1.0)), -0.4),
        at(rec(pc(50, "High tom 2", Tom, 190.0, 0.33, 0.25, 0.3, 0.7), recs::VD_TOM_HI.tune(1.0).gain(7.5)), 0.3),
        at(rec(pc(51, "Ride", Ride, 340.0, 1.8, 0.3, 0.3, 0.35), recs::VD_RIDE.tune(-1.0).gain(-5.0)), 0.45),
        at(rec(pc(53, "Ride bell", RideBell, 600.0, 1.4, 0.35, 0.3, 0.35), recs::VD_BELL.tune(-1.0).gain(3.5)), 0.45),
    ],
    [at(pc(58, "Finger snap", Snap, 2200.0, 0.05, 0.4, 0.5, 0.6), 0.2), LIVE[18], LIVE[0], LIVE[13]],
);

/// Trap: the 808's long, distorted kick under crisp hats.
const TRAP: [Piece; 18] = join(
    [
        pc(35, "808 boom", Kick, 44.0, 2.2, 0.6, 0.2, 1.0),
        pc(36, "Kick", Kick, 55.0, 0.35, 0.6, 0.8, 1.0),
        pc(37, "Rim", Rim, 1750.0, 0.03, 0.6, 0.5, 0.6),
        pc(38, "Snare", Snare, 250.0, 0.2, 0.75, 0.7, 0.9),
        pc(39, "Clap", Clap, 1300.0, 0.28, 0.6, 0.6, 0.85),
        pc(40, "Snare 2", Snare, 290.0, 0.16, 0.85, 0.8, 0.9),
        choke(at(pc(42, "Closed hi-hat", HatClosed, 480.0, 0.035, 0.75, 0.5, 0.5), 0.25), 1),
        choke(at(pc(44, "Pedal hi-hat", HatPedal, 480.0, 0.03, 0.7, 0.4, 0.45), 0.25), 1),
        at(pc(45, "Low tom", Tom, 90.0, 0.5, 0.3, 0.1, 0.8), -0.3),
        choke(at(pc(46, "Open hi-hat", HatOpen, 480.0, 0.3, 0.75, 0.5, 0.45), 0.25), 1),
        at(pc(47, "Mid tom", Tom, 130.0, 0.45, 0.3, 0.1, 0.8), 0.0),
        at(pc(49, "Crash", Crash, 450.0, 1.6, 0.7, 0.5, 0.45), -0.4),
        at(pc(50, "High tom", Tom, 175.0, 0.4, 0.3, 0.1, 0.8), 0.3),
        at(pc(51, "Ride", Ride, 420.0, 1.8, 0.6, 0.4, 0.4), 0.45),
        at(pc(56, "Cowbell", Cowbell, 560.0, 0.25, 0.6, 0.3, 0.45), 0.2),
    ],
    [at(pc(58, "Finger snap", Snap, 2500.0, 0.05, 0.7, 0.5, 0.65), 0.2), PERC[18], PERC[0]],
);

/// 80s synth drums: big electronic toms and a snare made for a gated room.
const SYNTHWAVE: [Piece; 18] = join(
    [
        pc(35, "Kick 2", Kick, 52.0, 0.5, 0.45, 0.5, 1.0),
        pc(36, "Kick", Kick, 55.0, 0.4, 0.5, 0.6, 1.0),
        pc(37, "Rim", Rim, 1600.0, 0.04, 0.5, 0.4, 0.6),
        pc(38, "Snare", Snare, 180.0, 0.4, 0.6, 0.7, 0.95),
        pc(39, "Clap", Clap, 1150.0, 0.35, 0.5, 0.5, 0.85),
        pc(40, "Snare 2", Snare, 210.0, 0.35, 0.7, 0.75, 0.95),
        at(pc(41, "Synth tom low", Tom, 80.0, 0.6, 0.3, 0.2, 0.85), -0.4),
        choke(at(pc(42, "Closed hi-hat", HatClosed, 420.0, 0.05, 0.55, 0.4, 0.5), 0.3), 1),
        at(pc(43, "Synth tom low 2", Tom, 96.0, 0.55, 0.3, 0.2, 0.85), -0.3),
        choke(at(pc(44, "Pedal hi-hat", HatPedal, 420.0, 0.05, 0.5, 0.3, 0.45), 0.3), 1),
        at(pc(45, "Synth tom", Tom, 115.0, 0.5, 0.3, 0.2, 0.85), -0.15),
        choke(at(pc(46, "Open hi-hat", HatOpen, 420.0, 0.4, 0.55, 0.4, 0.45), 0.3), 1),
        at(pc(47, "Synth tom mid", Tom, 140.0, 0.45, 0.3, 0.2, 0.85), 0.05),
        at(pc(48, "Synth tom high", Tom, 170.0, 0.42, 0.3, 0.2, 0.85), 0.2),
        at(pc(49, "Crash", Crash, 420.0, 2.0, 0.55, 0.5, 0.5), -0.4),
        at(pc(50, "Synth tom top", Tom, 200.0, 0.4, 0.3, 0.2, 0.85), 0.35),
        at(pc(51, "Ride", Ride, 400.0, 2.0, 0.5, 0.4, 0.4), 0.45),
    ],
    [PERC[0]],
);

/// Latin and Afro-Cuban hand percussion.
const LATIN: [Piece; 22] = join(
    [
        rec(pc(36, "Low surdo", Tom, 62.0, 0.8, 0.3, 0.3, 0.9), recs::PC_BASS_DRUM.gain(9.0)),
        pc(38, "Timbale rim", Timbale, 600.0, 0.3, 0.7, 0.7, 0.6),
        rec(pc(42, "Shaker", Shaker, 7000.0, 0.08, 0.6, 0.5, 0.5), recs::PC_SHAKER.gain(-6.5)),
        rec(pc(46, "Shaker long", Shaker, 6500.0, 0.2, 0.6, 0.5, 0.45), recs::PC_SHAKER.tune(-3.0).gain(0.5)),
        rec(pc(39, "Hand clap", Clap, 1200.0, 0.2, 0.5, 0.5, 0.7), recs::PC_CLAP.gain(-3.5)),
        rec(pc(45, "Conga slap", Conga, 300.0, 0.12, 0.8, 0.9, 0.7), recs::PC_CONGA_MUTE.tune(2.0).gain(5.0)),
        rec(pc(47, "Conga open", Conga, 260.0, 0.35, 0.5, 0.4, 0.7), recs::PC_CONGA.gain(8.0)),
        rec(pc(50, "Bongo high", Bongo, 430.0, 0.18, 0.55, 0.4, 0.65), recs::PC_BONGO_HI.gain(6.5)),
        rec(pc(49, "Agogo high", Agogo, 900.0, 0.35, 0.5, 0.3, 0.5), recs::PC_AGOGO_HI.gain(8.5)),
        rec(pc(51, "Agogo low", Agogo, 650.0, 0.4, 0.5, 0.3, 0.5), recs::PC_AGOGO_LO.gain(6.0)),
        rec(pc(37, "Claves", Clave, 2500.0, 0.07, 0.5, 0.3, 0.55), recs::PC_CLAVES.gain(5.5)),
    ],
    [LIVE[0], LIVE[1], LIVE[3], LIVE[4], LIVE[6], LIVE[7], LIVE[8], LIVE[11], LIVE[12], LIVE[15], LIVE[17]],
);

/// The tabla: the right drum's ringing strokes, the left drum's bending bass, and the two at once (recorded strokes; the
/// high and deep ones the same recordings tuned up or down), and the manjira's small cymbals.
const TABLA: [Piece; 20] = [
    rec(pc(36, "Ge (bass)", Bayan, 92.0, 0.9, 0.5, 0.3, 1.0), recs::TB_GE.gain(10.4)),
    rec(pc(38, "Na", TablaNa, 300.0, 0.7, 0.7, 0.5, 0.85), recs::TB_NA.gain(11.1)),
    rec(pc(42, "Tin", TablaTin, 300.0, 1.0, 0.5, 0.3, 0.8), recs::TB_TIN.gain(10.3)),
    rec(pc(46, "Tun", TablaTun, 300.0, 1.3, 0.45, 0.25, 0.85), recs::TB_TUN.gain(10.4)),
    rec(pc(39, "Dha", TablaDha, 300.0, 0.9, 0.65, 0.45, 0.9), recs::TB_DHA.gain(12.7)),
    rec(pc(45, "Dhin", TablaDhin, 300.0, 1.1, 0.5, 0.35, 0.9), recs::TB_DHIN.gain(12.2)),
    rec(pc(47, "Te", TablaTe, 300.0, 0.08, 0.6, 0.6, 0.75), recs::TB_TE.gain(2.8)),
    rec(pc(50, "Ke", BayanKe, 110.0, 0.06, 0.5, 0.6, 0.8), recs::TB_KE.gain(-2.5)),
    rec(pc(49, "Tit", TablaTe, 340.0, 0.06, 0.7, 0.7, 0.7), recs::TB_TIT.gain(1.8)),
    rec(pc(51, "Ghe (bent)", Bayan, 80.0, 1.2, 0.4, 0.2, 1.0), recs::TB_GE_BENT.gain(10.3)),
    rec(pc(37, "Ta", TablaNa, 300.0, 0.5, 0.8, 0.6, 0.8), recs::TB_TA.gain(11.3)),
    rec(pc(35, "Ge (deep)", Bayan, 72.0, 1.0, 0.4, 0.3, 1.0), recs::TB_GE_LONG.tune(-4.0).gain(11.6)),
    rec(pc(40, "Na (high)", TablaNa, 340.0, 0.6, 0.75, 0.5, 0.8), recs::TB_NA.tune(2.0).gain(10.9)),
    rec(pc(44, "Tin (soft)", TablaTin, 300.0, 0.9, 0.4, 0.2, 0.6), recs::TB_TIN.gain(10.1)),
    rec(pc(53, "Tun (high)", TablaTun, 340.0, 1.2, 0.45, 0.25, 0.8), recs::TB_TUN.tune(2.0).gain(10.4)),
    rec(pc(55, "Dha (high)", TablaDha, 340.0, 0.9, 0.65, 0.45, 0.9), recs::TB_DHA.tune(2.0).gain(13.0)),
    rec(pc(52, "Dhin (deep)", TablaDhin, 270.0, 1.1, 0.5, 0.35, 0.9), recs::TB_DHIN.tune(-2.0).gain(12.0)),
    rec(pc(57, "Ke (soft)", BayanKe, 100.0, 0.05, 0.4, 0.4, 0.6), recs::TB_KE.gain(-3.4)),
    pc(54, "Manjira", Triangle, 4200.0, 1.2, 0.7, 0.3, 0.35),
    pc(56, "Manjira closed", Triangle, 4200.0, 0.1, 0.7, 0.3, 0.35),
];

/// The dholak and the bhangra dhol: folk drums of North India.
const DHOL: [Piece; 18] = [
    pc(36, "Dhol bass", Dhol, 68.0, 0.6, 0.5, 0.5, 1.0),
    pc(38, "Dhol stick", DholStick, 420.0, 0.15, 0.7, 0.7, 0.85),
    pc(42, "Dholak tin", TablaTin, 360.0, 0.4, 0.6, 0.4, 0.7),
    pc(46, "Dholak open", TablaTun, 330.0, 0.6, 0.5, 0.3, 0.75),
    rec(pc(39, "Clap", Clap, 1200.0, 0.22, 0.5, 0.5, 0.75), recs::PC_CLAP.gain(-3.5)),
    pc(45, "Dholak bass", Bayan, 100.0, 0.5, 0.5, 0.4, 0.95),
    pc(47, "Dholak slap", BayanKe, 140.0, 0.06, 0.6, 0.7, 0.8),
    pc(50, "Dhol rim", DholStick, 520.0, 0.08, 0.8, 0.8, 0.75),
    pc(49, "Chimta", Tambourine, 6500.0, 0.3, 0.7, 0.6, 0.5),
    pc(51, "Manjira", Triangle, 4200.0, 1.2, 0.7, 0.3, 0.35),
    pc(37, "Wood tap", Woodblock, 1000.0, 0.07, 0.5, 0.3, 0.5),
    pc(35, "Dhol bass deep", Dhol, 58.0, 0.7, 0.45, 0.5, 1.0),
    pc(40, "Dhol double", DholStick, 380.0, 0.2, 0.75, 0.75, 0.85),
    pc(44, "Dholak ghost", TablaTe, 330.0, 0.05, 0.5, 0.5, 0.5),
    rec(pc(54, "Tambourine", Tambourine, 7000.0, 0.25, 0.6, 0.6, 0.5), recs::PC_TAMB.gain(-4.0)),
    pc(56, "Ghungroo", Shaker, 7500.0, 0.25, 0.7, 0.6, 0.4),
    rec(pc(70, "Shaker", Shaker, 8000.0, 0.07, 0.6, 0.5, 0.35), recs::PC_SHAKER.gain(-8.0)),
    pc(82, "Kartal", Clave, 2200.0, 0.05, 0.6, 0.5, 0.45),
];

/// Film percussion: taiko, timpani, low hits and big toms.
const CINEMATIC: [Piece; 20] = [
    pc(36, "Taiko", Taiko, 62.0, 1.6, 0.5, 0.6, 1.0),
    pc(38, "Taiko rim", DholStick, 380.0, 0.2, 0.6, 0.6, 0.8),
    pc(42, "Small taiko", Taiko, 110.0, 0.9, 0.5, 0.6, 0.85),
    rec(pc(46, "Low hit", Boom, 50.0, 2.5, 0.5, 0.6, 1.0), recs::PC_BASS_DRUM.tune(-2.0).gain(13.5)),
    pc(39, "Big clap", Clap, 900.0, 0.5, 0.4, 0.5, 0.8),
    rec(pc(45, "Timpani low", Timpani, 98.0, 2.5, 0.5, 0.3, 0.9), recs::PC_TIMPANI.gain(13.5)),
    rec(pc(47, "Timpani", Timpani, 131.0, 2.4, 0.5, 0.3, 0.9), recs::PC_TIMPANI.tune(3.0).gain(13.5)),
    rec(pc(50, "Timpani high", Timpani, 147.0, 2.2, 0.5, 0.3, 0.9), recs::PC_TIMPANI.tune(5.0).gain(13.5)),
    rec(pc(49, "Crash", Crash, 380.0, 3.2, 0.5, 0.5, 0.55), recs::VD_CRASH.tune(-2.0)),
    rec(pc(51, "Suspended cymbal", Ride, 340.0, 4.0, 0.4, 0.3, 0.45), recs::SW_CRASH.tune(-2.0).gain(-4.0)),
    pc(37, "Wood hit", Woodblock, 700.0, 0.12, 0.5, 0.4, 0.6),
    pc(35, "Giant taiko", Taiko, 48.0, 2.2, 0.45, 0.6, 1.0),
    rec(pc(40, "Snare roll hit", Snare, 200.0, 0.6, 0.5, 0.7, 0.85), recs::VD_SNARE.tune(-2.0).gain(12.0)),
    rec(pc(41, "Low tom", Tom, 70.0, 1.0, 0.4, 0.4, 0.9), recs::SW_TOM_FLOOR.tune(1.0).gain(7.5)),
    rec(pc(43, "Tom", Tom, 90.0, 0.9, 0.4, 0.4, 0.9), recs::SW_TOM_LO.tune(-1.0).gain(8.0)),
    rec(pc(44, "Anvil", Agogo, 1400.0, 0.6, 0.8, 0.6, 0.5), recs::PC_ANVIL.gain(8.0)),
    rec(pc(48, "High tom", Tom, 120.0, 0.8, 0.4, 0.4, 0.9), recs::VD_TOM_LO.tune(1.0).gain(10.5)),
    rec(pc(52, "Gong", China, 180.0, 4.5, 0.5, 0.4, 0.6), recs::PC_GONG.gain(7.0)),
    pc(53, "Bell hit", RideBell, 520.0, 3.0, 0.6, 0.4, 0.5),
    pc(55, "Boom deep", Boom, 38.0, 3.0, 0.4, 0.5, 1.0),
];

/// Unplugged: a cajon, shakers, a tambourine and claps.
const CAJON: [Piece; 19] = join(
    [
        rec(pc(36, "Cajon bass", Cajon, 85.0, 0.25, 0.5, 0.5, 1.0), recs::PC_CAJON_B.gain(7.0)),
        rec(pc(38, "Cajon slap", CajonSlap, 380.0, 0.18, 0.6, 0.7, 0.9), recs::PC_CAJON_A.gain(5.5)),
        rec(pc(42, "Shaker", Shaker, 7000.0, 0.08, 0.6, 0.5, 0.5), recs::PC_SHAKER.gain(-6.5)),
        rec(pc(46, "Tambourine", Tambourine, 7000.0, 0.3, 0.6, 0.6, 0.55), recs::PC_TAMB.gain(-3.5)),
        rec(pc(39, "Hand clap", Clap, 1200.0, 0.2, 0.5, 0.5, 0.75), recs::PC_CLAP.gain(-3.5)),
        rec(pc(45, "Cajon low tap", Cajon, 110.0, 0.15, 0.5, 0.4, 0.8), recs::PC_CAJON_B.tune(2.0).gain(5.5)),
        rec(pc(47, "Cajon ghost", CajonSlap, 400.0, 0.08, 0.5, 0.5, 0.55), recs::PC_CAJON_A.tune(1.0).gain(2.5)),
        rec(pc(50, "Cajon edge", CajonSlap, 460.0, 0.12, 0.75, 0.8, 0.8), recs::PC_CAJON_A.tune(3.0).gain(4.5)),
        pc(49, "Finger snap", Snap, 2400.0, 0.05, 0.6, 0.5, 0.65),
        rec(pc(51, "Cabasa", Shaker, 6500.0, 0.1, 0.7, 0.6, 0.45), recs::PC_CABASA.gain(-3.5)),
        pc(37, "Knock", Woodblock, 600.0, 0.08, 0.4, 0.4, 0.6),
    ],
    [LIVE[1], LIVE[2], LIVE[3], LIVE[5], LIVE[13], LIVE[14], LIVE[17], LIVE[18]],
);

/// Film metal: chains, scrapes, anvils, pipes, sheets of metal, heavy clanks and a clock.
const METALWORKS: [Piece; 32] = [
    pc(36, "Low clank", Clank, 70.0, 1.4, 0.5, 0.5, 1.0),
    pc(38, "Metal hit", Anvil, 620.0, 0.9, 0.6, 0.6, 0.85),
    pc(42, "Chain rattle", Chain, 1700.0, 0.35, 0.6, 0.6, 0.75),
    pc(46, "Chain drop", Chain, 1300.0, 1.4, 0.6, 1.0, 0.8),
    rec(pc(39, "Anvil", Anvil, 1150.0, 1.6, 0.7, 0.8, 0.8), recs::PC_ANVIL.gain(9.5)),
    at(pc(45, "Low pipe", Pipe, 180.0, 2.5, 0.5, 0.4, 0.8), -0.3),
    pc(47, "Pipe", Pipe, 262.0, 2.2, 0.5, 0.4, 0.8),
    at(pc(50, "High pipe", Pipe, 370.0, 2.0, 0.5, 0.4, 0.8), 0.3),
    pc(49, "Metal sheet", Sheet, 85.0, 3.0, 0.5, 0.5, 0.9),
    at(pc(51, "Scrape", Scrape, 640.0, 1.6, 0.5, 0.5, 0.75), 0.25),
    at(pc(53, "Tick", Tick, 3000.0, 0.03, 0.6, 0.6, 0.6), 0.2),
    pc(35, "Deep clank", Clank, 46.0, 2.0, 0.45, 0.5, 1.0),
    pc(37, "Rivet", Tick, 1900.0, 0.04, 0.5, 0.7, 0.6),
    pc(40, "Hammer on steel", Anvil, 1600.0, 1.2, 0.8, 1.0, 0.8),
    at(pc(44, "Chain drag", Chain, 1100.0, 2.4, 0.5, 0.25, 0.75), -0.25),
    at(pc(54, "Chain shake", Chain, 2100.0, 0.7, 0.7, 0.8, 0.7), 0.25),
    pc(41, "Girder", Clank, 98.0, 1.6, 0.6, 0.6, 0.9),
    pc(43, "Metal bin", Clank, 150.0, 0.8, 0.7, 0.8, 0.85),
    pc(48, "Brake drum", Anvil, 760.0, 0.7, 0.6, 0.5, 0.75),
    rec(pc(57, "Tam-tam", China, 120.0, 6.0, 0.4, 0.4, 0.6), recs::PC_GONG.tune(-3.0).gain(7.5)),
    rec(pc(52, "Gong", China, 180.0, 4.5, 0.5, 0.4, 0.6), recs::PC_GONG.gain(7.0)),
    at(pc(55, "Long scrape", Scrape, 420.0, 3.2, 0.4, 0.4, 0.75), -0.25),
    pc(56, "Thunder sheet", Sheet, 60.0, 4.5, 0.4, 0.7, 0.9),
    pc(64, "Clock tock", Tick, 1500.0, 0.05, 0.4, 0.5, 0.6),
    at(pc(63, "Small chain", Chain, 2600.0, 0.25, 0.7, 0.5, 0.65), 0.3),
    pc(62, "Metal tap", Tick, 4200.0, 0.025, 0.7, 0.6, 0.55),
    pc(60, "Bell plate", Anvil, 430.0, 2.4, 0.5, 0.4, 0.75),
    at(pc(61, "Wire", Scrape, 1500.0, 0.6, 0.7, 0.6, 0.6), 0.35),
    at(pc(82, "Metal shaker", Shaker, 9000.0, 0.12, 0.7, 0.6, 0.4), -0.3),
    pc(75, "Wrench", Anvil, 2200.0, 0.4, 0.7, 0.7, 0.6),
    pc(76, "Spring", Sheet, 220.0, 1.2, 0.6, 0.4, 0.7),
    at(rec(pc(81, "Triangle", Triangle, 3200.0, 2.0, 0.6, 0.3, 0.35), recs::PC_TRIANGLE.gain(10.0)), 0.4),
];

/// A film trailer's sounds: hits, booms, braams, risers, whooshes, reversed cymbals, falling subs and a heartbeat.
const TRAILER: [Piece; 26] = [
    pc(36, "Impact", Impact, 45.0, 3.5, 0.5, 0.5, 1.0),
    pc(38, "Hit", Impact, 72.0, 2.2, 0.7, 0.7, 0.9),
    pc(42, "Tick", Tick, 2800.0, 0.03, 0.6, 0.6, 0.6),
    pc(46, "Whoosh", Whoosh, 1000.0, 0.9, 0.5, 0.5, 0.8),
    pc(39, "Braam", Braam, 55.0, 3.0, 0.5, 0.5, 0.9),
    pc(45, "Sub drop", SubDrop, 38.0, 3.0, 0.5, 0.5, 1.0),
    pc(47, "Boom", Boom, 50.0, 3.0, 0.5, 0.6, 1.0),
    pc(50, "Metal impact", Impact, 60.0, 3.0, 1.0, 0.8, 0.9),
    pc(49, "Riser", Riser, 110.0, 4.0, 0.5, 0.5, 0.7),
    pc(51, "Reverse cymbal", Reverse, 400.0, 2.0, 0.5, 0.5, 0.65),
    pc(53, "Heartbeat", Heartbeat, 48.0, 0.8, 0.5, 0.5, 1.0),
    pc(35, "Deep impact", Impact, 34.0, 5.0, 0.4, 0.4, 1.0),
    pc(37, "Clock", Tick, 2000.0, 0.04, 0.5, 0.5, 0.6),
    pc(40, "High braam", Braam, 82.0, 2.5, 0.6, 0.5, 0.85),
    at(pc(44, "Fast whoosh", Whoosh, 1400.0, 0.4, 0.7, 0.5, 0.8), 0.3),
    pc(54, "Short riser", Riser, 130.0, 2.0, 0.6, 0.5, 0.7),
    pc(41, "Taiko", Taiko, 62.0, 1.6, 0.5, 0.6, 1.0),
    rec(pc(43, "Giant drum", Taiko, 45.0, 2.4, 0.45, 0.6, 1.0), recs::PC_BASS_DRUM.tune(-3.0).gain(9.0)),
    rec(pc(48, "Snare hit", Snare, 200.0, 0.7, 0.6, 0.7, 0.85), recs::VD_SNARE.tune(-2.0).gain(12.5)),
    pc(57, "Long riser", Riser, 90.0, 8.0, 0.4, 0.5, 0.7),
    pc(52, "Reverse hit", Reverse, 300.0, 1.0, 0.6, 0.5, 0.7),
    pc(55, "Sub boom", SubDrop, 30.0, 5.0, 0.4, 0.5, 1.0),
    at(pc(56, "Slow whoosh", Whoosh, 800.0, 2.0, 0.4, 0.5, 0.8), -0.3),
    pc(64, "Low braam", Braam, 41.0, 3.5, 0.45, 0.5, 0.9),
    rec(pc(63, "Metal hit", Anvil, 700.0, 1.4, 0.7, 0.7, 0.8), recs::PC_ANVIL.tune(-2.0).gain(8.5)),
    rec(pc(62, "Gong", China, 150.0, 5.0, 0.45, 0.4, 0.6), recs::PC_GONG.tune(-1.0).gain(7.0)),
];

/// Every kit.
pub const KITS: [Kit; 16] = [
    Kit { id: "rock", name: "Rock kit", pieces: &ROCK },
    Kit { id: "pop", name: "Studio pop kit", pieces: &POP },
    Kit { id: "jazz", name: "Jazz brushes", pieces: &JAZZ },
    Kit { id: "metal", name: "Metal kit", pieces: &METAL },
    Kit { id: "808", name: "808 machine", pieces: &EIGHT_O_EIGHT },
    Kit { id: "909", name: "909 machine", pieces: &NINE_O_NINE },
    Kit { id: "lofi", name: "Lo-fi kit", pieces: &LOFI },
    Kit { id: "trap", name: "Trap kit", pieces: &TRAP },
    Kit { id: "synthwave", name: "Synthwave kit", pieces: &SYNTHWAVE },
    Kit { id: "latin", name: "Latin percussion", pieces: &LATIN },
    Kit { id: "tabla", name: "Tabla", pieces: &TABLA },
    Kit { id: "dhol", name: "Dhol and dholak", pieces: &DHOL },
    Kit { id: "cinematic", name: "Cinematic percussion", pieces: &CINEMATIC },
    Kit { id: "cajon", name: "Cajon and hand percussion", pieces: &CAJON },
    Kit { id: "metalworks", name: "Metal and chains", pieces: &METALWORKS },
    Kit { id: "trailer", name: "Trailer hits and risers", pieces: &TRAILER },
];

/// A kit by its index in `KITS` (the first if out of range).
pub fn kit(i: usize) -> &'static Kit {
    KITS.get(i).unwrap_or(&KITS[0])
}

/// The six clashing square waves of a cymbal or hi-hat (the classic machines' ratios, for a `pitch` of 400 Hz).
const METAL_HZ: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];

/// A sounding piece.
#[derive(Clone, Copy, Debug)]
pub struct DrumVoice {
    piece: Piece,
    sr: f32,
    t: u32,
    rng: Rng,
    phase: [f32; 6],
    modes: [Partial; 6],
    /// Each mode's frequency before the head's bend, and its ring time.
    mode_hz: [f32; 6],
    mode_dec: [f32; 6],
    nmodes: usize,
    f1: Svf,
    f2: Svf,
    b1: Biquad,
    /// A slow wobble's phase (a sheet of metal flexing, a scraping hand).
    wob: f32,
    /// Envelopes: the tone, the noise, the click, and the pitch's bend.
    env_tone: f32,
    env_noise: f32,
    env_click: f32,
    bend: f32,
    fall_tone: f32,
    fall_noise: f32,
    fall_click: f32,
    fall_bend: f32,
    /// A second, bending part (the tabla's left drum under a Dha), its phase and level.
    bass_phase: f32,
    bass_env: f32,
    bass_fall: f32,
    quiet: u32,
}

impl Default for DrumVoice {
    fn default() -> Self {
        DrumVoice {
            piece: pc(0, "", Kick, 0.0, 0.0, 0.0, 0.0, 0.0),
            sr: 48_000.0,
            t: 0,
            rng: Rng::default(),
            phase: [0.0; 6],
            modes: [Partial::default(); 6],
            mode_hz: [0.0; 6],
            mode_dec: [0.0; 6],
            nmodes: 0,
            f1: Svf::default(),
            f2: Svf::default(),
            b1: Biquad::default(),
            wob: 0.0,
            env_tone: 0.0,
            env_noise: 0.0,
            env_click: 0.0,
            bend: 0.0,
            fall_tone: 0.0,
            fall_noise: 0.0,
            fall_click: 0.0,
            fall_bend: 0.0,
            bass_phase: 0.0,
            bass_env: 0.0,
            bass_fall: 0.0,
            quiet: 0,
        }
    }
}

impl DrumVoice {
    pub fn piece(&self) -> &Piece {
        &self.piece
    }

    pub fn start(&mut self, piece: &Piece, note: &NoteInfo, sr: f32) {
        *self = DrumVoice { piece: *piece, sr, rng: Rng::new(note.seed), ..DrumVoice::default() };
        let p = piece;
        // Velocity and the Tone knob brighten the hit.
        let tone = (p.tone + 0.25 * note.tone + 0.2 * (note.vel - 0.7)).clamp(0.0, 1.0);
        // A note tuned away from its key (a human touch, a bend) tunes the piece by as much.
        let pitch = p.pitch * (note.hz / key_hz(f32::from(note.key))).clamp(0.5, 2.0);
        self.piece.tone = tone;
        self.piece.pitch = pitch;
        let d = p.decay.max(0.01);
        self.env_tone = 1.0;
        self.env_noise = 1.0;
        self.env_click = 1.0;
        self.bend = 1.0;
        self.fall_tone = t60(d, sr);
        self.fall_noise = t60(d, sr);
        self.fall_click = t60(0.006, sr);
        self.fall_bend = t60(0.12, sr);
        let modes = |v: &mut DrumVoice, table: &[(f32, f32, f32)]| {
            v.nmodes = 0;
            for &(ratio, amp, dec) in table {
                let f = pitch * ratio;
                if f < sr * 0.45 && v.nmodes < 6 {
                    let i = v.nmodes;
                    v.modes[i] = Partial::new(f, amp, 0.0, d * dec, sr);
                    v.mode_hz[i] = f;
                    v.mode_dec[i] = d * dec;
                    v.nmodes += 1;
                }
            }
        };
        match p.kind {
            Kick => {
                self.fall_bend = t60(0.04 + 0.06 * (1.0 - p.snap), sr);
                self.f1.set(3000.0 + 6000.0 * tone, 0.1, sr);
            }
            Snare | Brush => {
                modes(self, &[(1.0, 1.0, 0.35), (1.48, 0.6, 0.25), (2.2, 0.25, 0.15)]);
                self.fall_tone = t60(d * 0.5, sr);
                self.f1.set(1200.0 + 2000.0 * tone, 0.2, sr);
                self.f2.set(5000.0 + 3000.0 * tone, 0.3, sr);
                if p.kind == Brush {
                    self.env_noise = 0.0;
                }
            }
            Clap => {
                self.f1.set(pitch, 0.5, sr);
                self.fall_noise = t60(0.012, sr);
            }
            HatClosed | HatOpen | HatPedal | Crash | Ride | China | Tambourine => {
                let (hp, bp) = match p.kind {
                    Crash | China => (3500.0, 7000.0),
                    Ride => (4500.0, 8000.0),
                    Tambourine => (6000.0, 9000.0),
                    _ => (7000.0, 10_000.0),
                };
                self.f1.set(hp * (0.8 + 0.4 * tone), 0.1, sr);
                self.f2.set(bp, 0.2, sr);
                for (i, ph) in self.phase.iter_mut().enumerate() {
                    *ph = (i as f32 * 0.37).fract();
                }
                if p.kind == HatPedal {
                    self.env_noise = 0.0;
                }
            }
            RideBell => {
                modes(self, &[(1.0, 1.0, 1.0), (1.5, 0.5, 0.7), (2.33, 0.4, 0.5), (3.1, 0.25, 0.3), (4.8, 0.15, 0.2)]);
                self.f1.set(4500.0, 0.1, sr);
                self.f2.set(8000.0, 0.2, sr);
            }
            Tom | Conga | Bongo | Timbale | Taiko | Timpani | Cajon | Dhol => {
                let table: &[(f32, f32, f32)] = match p.kind {
                    Timpani => &[(1.0, 1.0, 1.0), (1.5, 0.6, 0.8), (1.99, 0.4, 0.6), (2.44, 0.25, 0.4), (2.98, 0.15, 0.3)],
                    Timbale => &[(1.0, 1.0, 0.6), (1.6, 0.5, 0.5), (2.7, 0.6, 1.0), (4.1, 0.3, 0.6)],
                    Conga | Bongo => &[(1.0, 1.0, 1.0), (1.5, 0.4, 0.5), (1.98, 0.25, 0.35), (2.44, 0.12, 0.25)],
                    _ => &[(1.0, 1.0, 1.0), (1.59, 0.45, 0.5), (2.14, 0.25, 0.3), (2.3, 0.15, 0.25)],
                };
                modes(self, table);
                let noise_hz = match p.kind {
                    Taiko | Dhol => 900.0,
                    Cajon => 600.0,
                    _ => 2500.0 + 3000.0 * tone,
                };
                self.f1.set(noise_hz, 0.2, sr);
                self.fall_noise = t60(0.02 + 0.04 * p.snap, sr);
                self.fall_bend = t60(match p.kind {
                    Taiko => 0.25,
                    Timpani => 0.4,
                    _ => 0.08,
                }, sr);
            }
            Rim | CrossStick | Clave | Woodblock | Snap | DholStick | CajonSlap => {
                let table: &[(f32, f32, f32)] = match p.kind {
                    Rim => &[(1.0, 1.0, 1.0), (0.32, 0.6, 1.5)],
                    CrossStick => &[(1.0, 1.0, 1.0), (2.1, 0.3, 0.6)],
                    Woodblock => &[(1.0, 1.0, 1.0), (2.33, 0.4, 0.6)],
                    DholStick => &[(1.0, 1.0, 1.0), (1.6, 0.5, 0.6), (2.4, 0.3, 0.4)],
                    CajonSlap => &[(1.0, 1.0, 1.0), (1.7, 0.4, 0.6)],
                    Snap => &[(1.0, 0.3, 1.0)],
                    _ => &[(1.0, 1.0, 1.0)],
                };
                modes(self, table);
                self.f1.set((pitch * 1.5).min(sr * 0.4), 0.4, sr);
                self.fall_noise = t60(match p.kind {
                    Snap => 0.04,
                    CajonSlap => 0.12,
                    DholStick => 0.06,
                    _ => 0.015,
                }, sr);
            }
            Cowbell | Agogo => {
                modes(self, &[(1.0, 1.0, 1.0), (1.48, 0.7, 0.8), (2.4, 0.3, 0.5), (3.6, 0.15, 0.3)]);
                self.b1 = Biquad::bandpass(pitch * 1.6, 2.0, sr);
            }
            Shaker => {
                self.f1.set(pitch.min(sr * 0.4), 0.2, sr);
                self.env_noise = 0.0;
            }
            Triangle => {
                modes(self, &[(1.0, 1.0, 1.0), (2.42, 0.6, 0.8), (4.6, 0.4, 0.6), (6.9, 0.2, 0.4)]);
            }
            TablaNa | TablaTin | TablaTun | TablaTe | TablaDha | TablaDhin => {
                // The right drum's paste makes its modes nearly harmonic.
                let table: &[(f32, f32, f32)] = match p.kind {
                    TablaNa | TablaDha => &[(1.0, 1.0, 1.0), (2.0, 0.7, 0.8), (3.0, 0.5, 0.6), (4.0, 0.35, 0.45), (5.0, 0.2, 0.3)],
                    TablaTin | TablaDhin => &[(1.0, 1.0, 1.0), (2.0, 0.45, 0.7), (3.0, 0.2, 0.5), (4.0, 0.1, 0.3)],
                    TablaTun => &[(1.0, 1.0, 1.0), (2.0, 0.25, 0.6), (3.0, 0.1, 0.4)],
                    _ => &[(1.0, 1.0, 1.0), (2.0, 0.5, 0.8), (3.0, 0.3, 0.6)],
                };
                modes(self, table);
                self.f1.set(3000.0 + 2000.0 * tone, 0.3, sr);
                self.fall_noise = t60(0.015, sr);
                if matches!(p.kind, TablaDha | TablaDhin) {
                    self.bass_env = 0.9;
                    self.bass_fall = t60(0.8, sr);
                }
            }
            Bayan | BayanKe => {
                self.f1.set(if p.kind == BayanKe { 1800.0 } else { 600.0 }, 0.2, sr);
                self.fall_noise = t60(if p.kind == BayanKe { 0.05 } else { 0.03 }, sr);
                self.fall_bend = t60(0.35, sr);
            }
            Boom => {
                self.f1.set(300.0, 0.1, sr);
                self.fall_noise = t60(d * 0.6, sr);
                self.fall_bend = t60(1.2, sr);
            }
            Chain => {
                // A link's ring: bright and clashing, a fifth of a second whatever the rattle's length.
                self.nmodes = 0;
                for (ratio, amp, dec) in [(1.0, 0.5, 0.3), (1.43, 0.4, 0.26), (2.17, 0.35, 0.22), (2.91, 0.3, 0.2), (3.76, 0.25, 0.16), (4.62, 0.2, 0.13)] {
                    let f = pitch * ratio;
                    if f < sr * 0.45 {
                        let i = self.nmodes;
                        self.modes[i] = Partial::new(f, amp, 0.0, dec, sr);
                        self.mode_hz[i] = f;
                        self.mode_dec[i] = dec;
                        self.nmodes += 1;
                    }
                }
                self.f1.set((pitch * 3.0).min(sr * 0.45), 0.2, sr);
                self.fall_click = t60(0.004, sr);
            }
            Scrape => {
                modes(self, &[(1.0, 0.1, 0.4), (2.31, 0.08, 0.3), (3.7, 0.06, 0.25), (5.2, 0.04, 0.2)]);
                self.f1.set((pitch * 4.0).min(sr * 0.45), 0.2, sr);
                self.env_click = 0.0;
                self.fall_click = t60(0.003, sr);
            }
            Anvil => {
                modes(self, &[(1.0, 1.0, 1.0), (2.32, 0.8, 0.8), (4.25, 0.6, 0.6), (6.63, 0.45, 0.45), (9.38, 0.3, 0.3), (12.5, 0.2, 0.2)]);
                self.f1.set((pitch * 3.0).min(sr * 0.45), 0.2, sr);
                self.fall_noise = t60(0.008, sr);
            }
            Pipe => {
                // A free tube's modes, far from harmonic.
                modes(self, &[(1.0, 1.0, 1.0), (2.756, 0.6, 0.6), (5.404, 0.4, 0.35), (8.933, 0.2, 0.2), (13.34, 0.1, 0.12)]);
                self.f1.set((pitch * 6.0).min(sr * 0.45), 0.3, sr);
                self.fall_noise = t60(0.01, sr);
            }
            Sheet => {
                modes(self, &[(1.0, 1.0, 1.0), (1.37, 0.8, 0.9), (1.92, 0.6, 0.8), (2.61, 0.5, 0.7), (3.4, 0.35, 0.5), (4.5, 0.25, 0.4)]);
                self.f1.set((pitch * 3.0).min(sr * 0.45), 0.3, sr);
                self.f2.set(220.0, 0.1, sr);
                self.fall_noise = t60(d * 0.5, sr);
                self.fall_bend = t60(d * 0.7, sr);
            }
            Clank => {
                modes(self, &[(1.0, 1.0, 1.0), (1.73, 0.8, 0.8), (2.91, 0.65, 0.6), (4.1, 0.5, 0.45), (5.6, 0.35, 0.35), (7.3, 0.25, 0.25)]);
                self.f1.set((pitch * 8.0).min(sr * 0.45), 0.15, sr);
                self.fall_noise = t60(0.05 + 0.1 * p.snap, sr);
            }
            Tick => {
                modes(self, &[(1.0, 1.0, 1.0), (1.59, 0.6, 0.7), (2.61, 0.4, 0.5)]);
                self.f1.set((pitch * 2.0).min(sr * 0.45), 0.3, sr);
                self.fall_noise = t60(0.004, sr);
            }
            Riser | Whoosh | Reverse => {
                // Shaped by the time, not by falling: `env_tone` stays whole unless the piece is choked.
                self.fall_tone = 1.0;
                self.fall_noise = 1.0;
                self.f1.set(300.0, 0.6, sr);
                self.f2.set(if p.kind == Reverse { 7000.0 } else { 2500.0 }, 0.2, sr);
                for (i, ph) in self.phase.iter_mut().enumerate() {
                    *ph = (i as f32 * 0.37).fract();
                }
            }
            SubDrop => {
                self.fall_bend = t60(d * 0.6, sr);
                self.f1.set(200.0, 0.1, sr);
            }
            Heartbeat => {
                self.fall_tone = t60(0.32, sr);
                self.bass_fall = t60(0.38, sr);
                self.f1.set(140.0, 0.1, sr);
            }
            Impact => {
                self.fall_bend = t60(0.8, sr);
                self.fall_noise = t60(0.25 + 0.3 * p.snap, sr);
                self.fall_click = t60(0.012, sr);
                self.f1.set(250.0, 0.1, sr);
                self.f2.set(2500.0 + 3000.0 * tone, 0.25, sr);
                for (i, ph) in self.phase.iter_mut().enumerate() {
                    *ph = (i as f32 * 0.37).fract();
                }
            }
            Braam => {
                self.fall_bend = t60(0.6, sr);
                self.f1.set(pitch * 4.0, 0.35, sr);
                for (i, ph) in self.phase.iter_mut().enumerate() {
                    *ph = (i as f32 * 0.29).fract();
                }
            }
        }
    }

    /// Fades the piece out within `secs` (choked).
    pub fn choke(&mut self, secs: f32) {
        let f = t60(secs.max(0.005), self.sr);
        self.fall_tone = self.fall_tone.min(f);
        self.fall_noise = self.fall_noise.min(f);
        self.bass_fall = self.bass_fall.min(f);
        let secs = secs.max(0.005);
        for i in 0..self.nmodes {
            self.modes[i].damp(secs, self.sr);
            self.mode_dec[i] = self.mode_dec[i].min(secs);
        }
    }

    pub fn render(&mut self, level: f32, out: &mut [f32]) -> bool {
        let sr = self.sr;
        let p = self.piece;
        let level = level * p.level * 0.8;
        let mut peak: f32 = 0.0;
        for o in out.iter_mut() {
            let secs = self.t as f32 / sr;
            let n = self.rng.noise();
            let v = match p.kind {
                Kick => {
                    // The pitch drops from several times the note to it.
                    let f = p.pitch * (1.0 + (1.5 + 3.5 * p.snap) * self.bend);
                    self.phase[0] += f / sr;
                    self.phase[0] -= self.phase[0].floor();
                    let body = sin_turns(self.phase[0]) * self.env_tone;
                    let click = self.f1.lp(n) * self.env_click * p.snap * 0.8;
                    let drive = 1.0 + p.tone * 3.0;
                    soft((body + click) * drive) / drive.sqrt() * 1.3
                }
                Snare => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let wires = self.f1.hp(n);
                    let wires = wires + 0.5 * self.f2.bp(wires);
                    tone * (1.0 - 0.5 * p.snap) + wires * self.env_noise * (0.4 + 0.7 * p.snap) + self.env_click * n * 0.3
                }
                Brush => {
                    // A swish that swells in, then settles.
                    let swell = (secs / 0.03).min(1.0);
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    self.f2.lp(self.f1.hp(n)) * swell * self.env_tone * 0.9 + tone * 0.2
                }
                Clap => {
                    // Three quick slaps, then the tail.
                    let ms = secs * 1000.0;
                    let burst = if ms < 30.0 {
                        let k = ms % 10.0;
                        (-k / 2.5).exp()
                    } else {
                        0.0
                    };
                    let tail = if ms >= 20.0 { self.env_tone * 0.6 } else { 0.0 };
                    self.f1.bp(n) * (burst + tail) * 2.0
                }
                HatClosed | HatOpen | HatPedal | Crash | Ride | China | Tambourine => {
                    let mut m = 0.0;
                    let k = p.pitch / 400.0;
                    for (i, ph) in self.phase.iter_mut().enumerate() {
                        *ph += METAL_HZ[i] * k * if p.kind == China { 1.3 } else { 1.0 } / sr;
                        *ph -= ph.floor();
                        m += if *ph < 0.5 { 1.0 } else { -1.0 };
                    }
                    let noise_mix = match p.kind {
                        Crash | China => 0.6,
                        Ride => 0.3,
                        Tambourine => 0.7,
                        _ => 0.35,
                    };
                    let src = m * 0.18 * (1.0 - noise_mix) + n * noise_mix;
                    let hp = self.f1.hp(src);
                    let shaped = self.f2.bp(hp) * 0.6 + hp * 0.5;
                    let attack = if p.kind == HatPedal { (secs / 0.004).min(1.0) } else { 1.0 };
                    let e = if p.kind == HatPedal { self.env_tone * 0.6 } else { self.env_tone };
                    shaped * e * attack * if p.kind == China { 1.4 } else { 1.0 }
                }
                RideBell => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let mut m = 0.0;
                    for (i, ph) in self.phase.iter_mut().enumerate() {
                        *ph += METAL_HZ[i] * p.pitch / 400.0 / sr;
                        *ph -= ph.floor();
                        m += if *ph < 0.5 { 1.0 } else { -1.0 };
                    }
                    tone * 0.6 + self.f2.bp(self.f1.hp(m * 0.15 + n * 0.2)) * self.env_tone * 0.5
                }
                Tom | Conga | Bongo | Timbale | Taiko | Timpani | Cajon | Dhol => {
                    // The head relaxes: the pitch bends down a little after the hit.
                    let depth = match p.kind {
                        Taiko | Dhol => 0.35,
                        Timpani => 0.08,
                        Cajon => 0.4,
                        _ => 0.25,
                    };
                    if self.t % 32 == 0 && self.bend > 1e-3 {
                        let f = 1.0 + depth * self.bend;
                        for i in 0..self.nmodes {
                            self.modes[i].tune(self.mode_hz[i] * f, self.mode_dec[i], sr);
                        }
                    }
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let slap = self.f1.bp(n) * self.env_noise * (0.2 + 1.2 * p.snap);
                    tone + slap
                }
                Rim | CrossStick | Clave | Woodblock | Snap | DholStick | CajonSlap => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let noise = match p.kind {
                        Snap => 1.0,
                        CajonSlap => 0.8,
                        DholStick => 0.6,
                        _ => 0.35,
                    };
                    tone + self.f1.bp(n) * self.env_noise * noise * 1.5
                }
                Cowbell | Agogo => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    // The bell's first ring drops quickly, then sustains a little.
                    let drop = 0.5 + 0.5 * (-secs / 0.03).exp();
                    self.b1.run(tone) * 1.4 * drop + tone * 0.3
                }
                Shaker => {
                    let swell = (secs / 0.012).min(1.0);
                    self.f1.hp(n) * swell * self.env_tone * 0.7
                }
                Triangle => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    tone * 0.7
                }
                TablaNa | TablaTin | TablaTun | TablaTe | TablaDha | TablaDhin => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let mut v = tone + self.f1.bp(n) * self.env_noise * p.snap * 1.2;
                    if self.bass_env > 1e-4 {
                        // Ge under the stroke: the bass bends up as the wrist presses.
                        let f = 92.0 * (1.0 + 0.25 * (1.0 - (-secs / 0.15).exp()));
                        self.bass_phase += f / sr;
                        self.bass_phase -= self.bass_phase.floor();
                        v += sin_turns(self.bass_phase) * self.bass_env * 0.9;
                        self.bass_env *= self.bass_fall;
                    }
                    v
                }
                Bayan => {
                    // Ge: a deep note that bends up a few semitones as the wrist slides.
                    let f = p.pitch * (1.0 + 0.3 * (1.0 - self.bend));
                    self.phase[0] += f / sr;
                    self.phase[0] -= self.phase[0].floor();
                    let tone = sin_turns(self.phase[0]) + 0.25 * sin_turns(self.phase[0] * 2.0);
                    tone * self.env_tone + self.f1.lp(n) * self.env_noise * p.snap
                }
                BayanKe => {
                    self.phase[0] += p.pitch / sr;
                    self.phase[0] -= self.phase[0].floor();
                    sin_turns(self.phase[0]) * self.env_tone * 0.6 + self.f1.bp(n) * self.env_noise * 1.2
                }
                Boom => {
                    let f = p.pitch * (1.0 + 2.5 * self.bend);
                    self.phase[0] += f / sr;
                    self.phase[0] -= self.phase[0].floor();
                    let sub = sin_turns(self.phase[0]) * self.env_tone;
                    let rumble = self.f1.lp(n) * self.env_noise * 0.8;
                    let crack = n * self.env_click * 0.6;
                    soft((sub + rumble + crack) * 1.6)
                }
                Chain => {
                    // Links strike now and then, thick at first and thinning out; each rings a few of the modes.
                    let rate = (25.0 + 500.0 * p.snap) * self.env_tone;
                    if self.rng.unit() * sr < rate {
                        let a = (0.25 + 0.75 * self.rng.unit()) * self.env_tone.sqrt();
                        for i in 0..self.nmodes {
                            if self.rng.unit() < 0.6 {
                                let k = a * (0.3 + 0.7 * self.rng.unit()) * 0.12;
                                self.modes[i].strike(k);
                            }
                        }
                        self.env_click = self.env_click.max(a);
                    }
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    soft(tone * 1.5) + self.f1.hp(n) * self.env_click * 0.35
                }
                Scrape => {
                    // The tool catches and slips unevenly (the hand speeds up and slows down), ringing the metal.
                    let swell = (secs / 0.06).min(1.0);
                    self.wob += 0.7 / sr;
                    self.wob -= self.wob.floor();
                    let rate = p.pitch * 0.2 * (1.0 + 0.35 * sin_turns(self.wob));
                    self.phase[0] += rate * (0.6 + 0.8 * self.rng.unit()) / sr;
                    if self.phase[0] >= 1.0 {
                        self.phase[0] -= self.phase[0].floor();
                        let a = (0.4 + 0.6 * self.rng.unit()) * 0.12 * self.env_tone * swell;
                        for i in 0..self.nmodes {
                            self.modes[i].strike(a);
                        }
                        self.env_click = self.env_click.max(0.5 * self.env_tone * swell);
                    }
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let grit = self.f1.bp(n) * (0.15 * swell * self.env_tone + self.env_click * 0.5);
                    soft(tone * 2.0) + grit
                }
                Anvil | Pipe | Tick => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let click = match p.kind {
                        Tick => self.f1.hp(n),
                        _ => self.f1.bp(n),
                    };
                    let (body, hit) = match p.kind {
                        Anvil => (0.7, 0.6 + p.snap),
                        Pipe => (0.8, 0.4 * p.snap),
                        _ => (0.8, 0.4 + p.snap),
                    };
                    tone * body + click * self.env_noise * hit
                }
                Sheet => {
                    // The sheet flexes: its modes wobble and it rumbles.
                    self.wob += (5.0 + 3.0 * p.tone) / sr;
                    self.wob -= self.wob.floor();
                    if self.t % 32 == 0 {
                        let f = 1.0 + 0.06 * self.bend * sin_turns(self.wob);
                        for i in 0..self.nmodes {
                            self.modes[i].tune(self.mode_hz[i] * f, self.mode_dec[i], sr);
                        }
                    }
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let flap = 0.6 + 0.4 * sin_turns(self.wob * 2.0).abs();
                    let rumble = self.f2.lp(n) * self.env_noise * 1.2 * flap;
                    tone * 0.6 + rumble + self.f1.bp(n) * self.env_noise * 0.3 * p.snap
                }
                Clank => {
                    let mut tone = 0.0;
                    for m in self.modes.iter_mut().take(self.nmodes) {
                        tone += m.next();
                    }
                    let hit = self.f1.bp(n) * self.env_noise * (0.4 + p.snap);
                    let drive = 1.5 + 2.0 * p.tone;
                    soft((tone + hit) * drive) / drive.sqrt() * 1.2
                }
                Riser => {
                    // Two octaves up and the noise's band from low to high, louder all the way, then it stops.
                    let d = p.decay.max(0.05);
                    let x = (secs / d).min(1.0);
                    if self.t % 32 == 0 {
                        self.f1.set(300.0 * (x * 4.3).exp2(), 0.6, sr);
                    }
                    let f = p.pitch * (x * 2.0).exp2();
                    let mut saw = 0.0;
                    for (i, k) in [1.0, 1.007, 2.0].into_iter().enumerate() {
                        self.phase[i] += f * k / sr;
                        self.phase[i] -= self.phase[i].floor();
                        saw += 2.0 * self.phase[i] - 1.0;
                    }
                    let e = (0.12 + 0.88 * x * x) * if secs < d { 1.0 } else { (1.0 - (secs - d) / 0.03).max(0.0) };
                    (self.f1.bp(n) * 1.2 + saw * 0.15) * e * self.env_tone
                }
                SubDrop => {
                    let f = p.pitch * (1.0 + 3.0 * self.bend);
                    self.phase[0] += f / sr;
                    self.phase[0] -= self.phase[0].floor();
                    let thump = self.f1.lp(n) * self.env_click * 0.5;
                    soft((sin_turns(self.phase[0]) * self.env_tone + thump) * 1.4)
                }
                Whoosh => {
                    // It comes, passes and goes: louder and higher to the middle, then away.
                    let d = p.decay.max(0.05);
                    let x = (secs / d).min(1.0);
                    let shape = (std::f32::consts::PI * x).sin();
                    if self.t % 32 == 0 {
                        self.f1.set(p.pitch * (0.3 + 4.0 * shape * (0.5 + 0.5 * p.tone)), 0.55, sr);
                    }
                    let e = if secs < d { 0.02 + shape * shape * (1.0 - 0.3 * x) } else { 0.0 };
                    (self.f1.bp(n) * 1.5 + self.f2.hp(n) * 0.1 * shape) * e * self.env_tone
                }
                Reverse => {
                    // A cymbal's swell, backwards: louder faster and faster, then cut off.
                    let d = p.decay.max(0.05);
                    let x = (secs / d).min(1.0);
                    let mut m = 0.0;
                    let k = p.pitch / 400.0;
                    for (i, ph) in self.phase.iter_mut().enumerate() {
                        *ph += METAL_HZ[i] * k / sr;
                        *ph -= ph.floor();
                        m += if *ph < 0.5 { 1.0 } else { -1.0 };
                    }
                    let hp = self.f1.hp(m * 0.07 + n * 0.6);
                    let e = if secs < d { 0.06 * (2.8 * x).exp() } else { 0.0 };
                    (self.f2.bp(hp) * 0.6 + hp * 0.5) * e * self.env_tone
                }
                Heartbeat => {
                    // Lub, then dub a third of a second later and a little higher.
                    if self.t == (0.3 * sr) as u32 {
                        self.bass_env = 0.75;
                    }
                    self.phase[0] += p.pitch * (1.0 + 0.6 * self.bend) / sr;
                    self.phase[0] -= self.phase[0].floor();
                    let lub = sin_turns(self.phase[0]) * self.env_tone;
                    self.bass_phase += p.pitch * 1.15 / sr;
                    self.bass_phase -= self.bass_phase.floor();
                    let dub = sin_turns(self.bass_phase) * self.bass_env;
                    self.bass_env *= self.bass_fall;
                    soft((lub + dub) * 1.5 + self.f1.lp(n) * (self.env_tone + self.bass_env) * 0.15)
                }
                Impact => {
                    // A sub that falls, a crack, metal and a rumble, all at once.
                    self.phase[0] += p.pitch * (1.0 + 2.0 * self.bend) / sr;
                    self.phase[0] -= self.phase[0].floor();
                    let sub = sin_turns(self.phase[0]) * self.env_tone;
                    let mut m = 0.0;
                    for i in 1..6 {
                        self.phase[i] += METAL_HZ[i] * 1.6 / sr;
                        self.phase[i] -= self.phase[i].floor();
                        m += if self.phase[i] < 0.5 { 1.0 } else { -1.0 };
                    }
                    let metal = self.f2.bp(m * 0.15 + n * 0.3) * self.env_noise * p.tone;
                    let rumble = self.f1.lp(n) * self.env_noise;
                    let crack = n * self.env_click;
                    soft((sub * 1.2 + rumble + metal + crack) * 1.4)
                }
                Braam => {
                    // Detuned saws an octave apart and a fifth, a filter that opens wide and slowly closes, and drive.
                    const DETUNE: [f32; 6] = [1.0, 1.006, 0.994, 2.0, 2.008, 1.5];
                    let mut saw = 0.0;
                    for (i, ph) in self.phase.iter_mut().enumerate() {
                        *ph += p.pitch * DETUNE[i] / sr;
                        *ph -= ph.floor();
                        saw += (2.0 * *ph - 1.0) * if i == 5 { 0.5 } else { 1.0 };
                    }
                    let attack = (secs / 0.04).min(1.0);
                    if self.t % 32 == 0 {
                        let open = attack * (0.25 + 0.75 * self.bend);
                        self.f1.set(p.pitch * (1.5 + 14.0 * open * (0.5 + p.tone)), 0.35, sr);
                    }
                    soft(self.f1.lp(saw * 0.25) * 3.0) * self.env_tone * attack
                }
            };
            self.env_tone *= self.fall_tone;
            self.env_noise *= self.fall_noise;
            self.env_click *= self.fall_click;
            self.bend *= self.fall_bend;
            self.t = self.t.saturating_add(1);
            let s = v * level;
            peak = peak.max(s.abs());
            *o += s;
        }
        if peak < 2e-5 && self.t > (0.01 * sr) as u32 {
            self.quiet += 1;
        } else {
            self.quiet = 0;
        }
        self.quiet < 4
    }
}
