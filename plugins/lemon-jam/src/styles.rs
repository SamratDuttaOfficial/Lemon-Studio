// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Styles: a ready band for a jam in the spirit of an artist or a genre. A style sets the tempo, the key and the
//! scale, and fills the layers with instruments that suit it; the player then plays every part.
//!
//! The styles describe a general sound only (the instruments, tempo and harmony an artist is known for). They hold no
//! melodies, recordings or other material of the artists, who have nothing to do with Lemon Studio.

use crate::music::ChordKind;

/// One layer a style sets up: a preset (by id) and how its notes are helped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub preset: &'static str,
    /// Octaves up or down from the preset's own.
    pub octave: i8,
    /// Notes held down repeat at this many per beat (0: they don't), like tremolo picking or a drum roll.
    pub roll: u8,
    /// The chords its chord keys play (`None`: the instrument's own).
    pub chord: Option<ChordKind>,
}

const fn part(preset: &'static str) -> Part {
    Part { preset, octave: 0, roll: 0, chord: None }
}

const fn rolled(preset: &'static str, roll: u8) -> Part {
    Part { preset, octave: 0, roll, chord: None }
}

impl Part {
    /// Its chord keys play these chords.
    const fn chords(self, kind: ChordKind) -> Part {
        Part { chord: Some(kind), ..self }
    }
}

use ChordKind::{Add9, Power, Seventh, Sus};

/// What a style is in the spirit of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Artist,
    Genre,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    /// Where the sound comes from and what it is, in a few words ("UK, psychedelic rock").
    pub tag: &'static str,
    /// What to play to get close to it.
    pub tip: &'static str,
    pub tempo: f32,
    /// A scale id (`music::SCALES`) and its root, 0 = C.
    pub scale: &'static str,
    pub root: u8,
    /// Off-beat notes pushed late, 0..0.5 (0.33: a triplet swing).
    pub swing: f32,
    pub parts: &'static [Part],
}

pub static STYLES: &[Style] = &[
    Style {
        id: "pink-floyd",
        name: "Pink Floyd",
        kind: Kind::Artist,
        tag: "UK, psychedelic and progressive rock",
        tip: "Slow and spacious: hold long notes on the lead and let the echoes answer",
        tempo: 64.0,
        scale: "dorian",
        root: 4,
        swing: 0.0,
        parts: &[part("kit-big-room"), part("bass-finger"), part("organ-soft"), part("electric-lead"), part("pad-strings")],
    },
    Style {
        id: "anuv-jain",
        name: "Anuv Jain",
        kind: Kind::Artist,
        tag: "India, soft acoustic indie",
        tip: "Gentle strums on the number keys, a quiet melody on the home row",
        tempo: 80.0,
        scale: "major",
        root: 7,
        swing: 0.0,
        parts: &[part("acoustic-bedroom").chords(Add9), part("ukulele"), part("piano-felt"), part("perc-cajon"), part("choir-hum")],
    },
    Style {
        id: "cigarettes-after-sex",
        name: "Cigarettes After Sex",
        kind: Kind::Artist,
        tag: "US, slow dream pop",
        tip: "Very slow and very soft: few notes, lots of space, everything drowned in reverb",
        tempo: 70.0,
        scale: "major",
        root: 9,
        swing: 0.0,
        parts: &[part("kit-jazz"), part("bass-finger"), part("electric-dream").chords(Add9), part("pad-warm").chords(Add9), part("piano-felt")],
    },
    Style {
        id: "mono",
        name: "Mono",
        kind: Kind::Artist,
        tag: "Japan, orchestral post-rock",
        tip: "Hold notes on the guitar to tremolo-pick them, and build slowly from quiet to huge",
        tempo: 72.0,
        scale: "minor",
        root: 2,
        swing: 0.0,
        parts: &[rolled("electric-ambient", 4), part("glockenspiel"), part("strings-cinematic"), part("perc-cinematic"), part("bass-pick")],
    },
    Style {
        id: "hans-zimmer",
        name: "Hans Zimmer",
        kind: Kind::Artist,
        tag: "Germany, epic film scores",
        tip: "Slow chords on the organ, a short repeating figure on the strings, big hits underneath",
        tempo: 70.0,
        scale: "minor",
        root: 9,
        swing: 0.0,
        parts: &[part("organ-church").chords(Sus), part("strings-staccato"), part("brass-epic").chords(Power), part("perc-cinematic"), part("piano-felt"), part("pad-dark")],
    },
    Style {
        id: "coldplay",
        name: "Coldplay",
        kind: Kind::Artist,
        tag: "UK, anthemic pop rock",
        tip: "Big piano chords on the number keys, a simple melody over them",
        tempo: 124.0,
        scale: "major",
        root: 5,
        swing: 0.0,
        parts: &[part("kit-big-room"), part("piano-pop").chords(Add9), part("electric-chorus"), part("bass-pick"), part("keys-supersaw").chords(Sus)],
    },
    Style {
        id: "daft-punk",
        name: "Daft Punk",
        kind: Kind::Artist,
        tag: "France, filtered house and disco",
        tip: "A four-on-the-floor beat, a bouncing bass line, short chords on the off-beats",
        tempo: 116.0,
        scale: "dorian",
        root: 6,
        swing: 0.0,
        parts: &[part("machine-909"), part("synthbass-funk"), part("keys-house").chords(Seventh), part("electric-funk"), part("voice-robot")],
    },
    Style {
        id: "tame-impala",
        name: "Tame Impala",
        kind: Kind::Artist,
        tag: "Australia, psychedelic pop",
        tip: "Swirling synth chords, a fat bass line and dry, punchy drums",
        tempo: 108.0,
        scale: "dorian",
        root: 9,
        swing: 0.0,
        parts: &[part("kit-pop"), part("synthbass-fat"), part("keys-psych").chords(Seventh), part("electric-fuzz"), part("pad-strings")],
    },
    Style {
        id: "ar-rahman",
        name: "A. R. Rahman",
        kind: Kind::Artist,
        tag: "India, film music",
        tip: "Tabla grooves, sweeping strings and a gliding bansuri melody",
        tempo: 92.0,
        scale: "kafi",
        root: 2,
        swing: 0.0,
        parts: &[part("perc-tabla"), part("strings-ensemble"), part("bansuri"), part("pad-warm"), part("santoor"), part("voice-aah")],
    },
    Style {
        id: "joe-hisaishi",
        name: "Joe Hisaishi",
        kind: Kind::Artist,
        tag: "Japan, animated film scores",
        tip: "A singing melody over gentle piano chords; the pentatonic scale keeps it innocent",
        tempo: 88.0,
        scale: "major-pentatonic",
        root: 0,
        swing: 0.0,
        parts: &[part("piano-grand"), part("strings-ensemble"), part("flute"), part("glockenspiel"), part("accordion")],
    },
    Style {
        id: "ludovico-einaudi",
        name: "Ludovico Einaudi",
        kind: Kind::Artist,
        tag: "Italy, minimalist piano",
        tip: "Repeat a few notes over and over on the piano and let the cello sing above",
        tempo: 72.0,
        scale: "minor",
        root: 9,
        swing: 0.0,
        parts: &[part("piano-felt"), part("cello"), part("strings-ensemble")],
    },
    Style {
        id: "radiohead",
        name: "Radiohead",
        kind: Kind::Artist,
        tag: "UK, art rock",
        tip: "Arpeggiated clean guitar, glitchy beats and an eerie gliding lead",
        tempo: 92.0,
        scale: "minor",
        root: 4,
        swing: 0.0,
        parts: &[part("machine-glitch"), part("electric-clean"), part("ep-tine"), part("lead-sine"), part("bass-finger")],
    },
    Style {
        id: "metallica",
        name: "Metallica",
        kind: Kind::Artist,
        tag: "US, heavy metal",
        tip: "Low, fast power chords and a pounding double kick",
        tempo: 140.0,
        scale: "minor",
        root: 4,
        swing: 0.0,
        parts: &[part("kit-metal"), part("electric-metal"), part("electric-lead"), part("bass-pick")],
    },
    Style {
        id: "bob-marley",
        name: "Bob Marley",
        kind: Kind::Artist,
        tag: "Jamaica, roots reggae",
        tip: "Short chords on the off-beats, a deep bass, the snare on the third beat",
        tempo: 76.0,
        scale: "major",
        root: 9,
        swing: 0.15,
        parts: &[part("kit-rock"), part("bass-finger"), part("electric-skank"), part("organ-jazz")],
    },
    Style {
        id: "prateek-kuhad",
        name: "Prateek Kuhad",
        kind: Kind::Artist,
        tag: "India, indie folk",
        tip: "Fingerpicked guitar and a soft piano, quiet and close",
        tempo: 84.0,
        scale: "major",
        root: 2,
        swing: 0.0,
        parts: &[part("acoustic-finger"), part("piano-felt"), part("kit-jazz"), part("bass-upright"), part("strings-ensemble")],
    },
    Style {
        id: "the-weeknd",
        name: "The Weeknd",
        kind: Kind::Artist,
        tag: "Canada, 80s-flavoured synth pop",
        tip: "Gated drums, a driving synth bass and a bright retro lead",
        tempo: 118.0,
        scale: "minor",
        root: 5,
        swing: 0.0,
        parts: &[part("machine-synthwave"), part("synthbass-fat"), part("lead-retro"), part("keys-brass"), part("pluck-arp")],
    },
    Style {
        id: "nujabes",
        name: "Nujabes",
        kind: Kind::Artist,
        tag: "Japan, jazzy hip-hop",
        tip: "Laid-back swung drums, jazzy electric piano chords and a soft flute",
        tempo: 88.0,
        scale: "dorian",
        root: 2,
        swing: 0.25,
        parts: &[part("kit-lofi"), part("ep-dusty").chords(Seventh), part("bass-upright"), part("flute"), part("pad-vapor")],
    },
    Style {
        id: "arijit-singh",
        name: "Arijit Singh",
        kind: Kind::Artist,
        tag: "India, romantic film ballads",
        tip: "Slow strummed guitar and piano under a gliding melody",
        tempo: 78.0,
        scale: "khamaj",
        root: 0,
        swing: 0.0,
        parts: &[part("acoustic-steel"), part("piano-grand"), part("strings-ensemble"), part("bansuri"), part("perc-dhol")],
    },
    Style {
        id: "sigur-ros",
        name: "Sigur Rós",
        kind: Kind::Artist,
        tag: "Iceland, ethereal post-rock",
        tip: "Long swelling notes, bells and voices, as slow as you like",
        tempo: 66.0,
        scale: "major",
        root: 4,
        swing: 0.0,
        parts: &[part("electric-ambient"), part("choir-angels").chords(Add9), part("glockenspiel"), part("strings-cinematic"), part("kit-big-room")],
    },
    Style {
        id: "ennio-morricone",
        name: "Ennio Morricone",
        kind: Kind::Artist,
        tag: "Italy, western film scores",
        tip: "A lonely whistle, twangy guitar and a trumpet across the canyon",
        tempo: 90.0,
        scale: "harmonic-minor",
        root: 9,
        swing: 0.0,
        parts: &[part("voice-whistle"), part("electric-surf"), part("trumpet-western"), part("choir-aah"), part("harmonica")],
    },
    Style {
        id: "ludwig-goransson",
        name: "Ludwig Göransson",
        kind: Kind::Artist,
        tag: "Sweden, tense film scores",
        tip: "Hold a key on the ticking pulse, let low strings tremble under metal and chains, then a braam and a dark choir",
        tempo: 118.0,
        scale: "phrygian",
        root: 2,
        swing: 0.0,
        parts: &[
            part("fx-metal"),
            rolled("tension-pulse", 4),
            part("strings-tremolo"),
            part("braam").chords(Power),
            part("choir-dark"),
            part("metal-bowed"),
            part("synthbass-sub"),
        ],
    },
    Style {
        id: "lofi-beats",
        name: "Lo-fi beats",
        kind: Kind::Genre,
        tag: "Study-and-relax hip-hop",
        tip: "Swung dusty drums, a few jazzy chords, and a short melody that repeats",
        tempo: 80.0,
        scale: "dorian",
        root: 9,
        swing: 0.3,
        parts: &[part("kit-lofi"), part("piano-lofi").chords(Seventh), part("bass-upright"), part("ep-dusty").chords(Seventh), part("pad-vapor")],
    },
    Style {
        id: "synthwave",
        name: "Synthwave",
        kind: Kind::Genre,
        tag: "Neon 80s night drive",
        tip: "Gated drums, an eighth-note bass and a big retro lead",
        tempo: 100.0,
        scale: "minor",
        root: 9,
        swing: 0.0,
        parts: &[part("machine-synthwave"), part("synthbass-fat"), part("lead-retro"), part("pad-strings"), part("pluck-arp")],
    },
    Style {
        id: "bollywood-folk",
        name: "Indian folk",
        kind: Kind::Genre,
        tag: "Dhol, harmonium and shehnai",
        tip: "A bouncing dhol rhythm with harmonium chords and a festive shehnai",
        tempo: 100.0,
        scale: "bhupali",
        root: 0,
        swing: 0.2,
        parts: &[part("perc-dhol"), part("harmonium"), part("shehnai"), part("sitar"), part("perc-tabla")],
    },
    Style {
        id: "japanese-traditional",
        name: "Japanese traditional",
        kind: Kind::Genre,
        tag: "Koto, shakuhachi and taiko",
        tip: "The In scale gives the sound of old Japan: play slowly and leave silences",
        tempo: 72.0,
        scale: "in",
        root: 9,
        swing: 0.0,
        parts: &[part("koto"), part("shakuhachi"), part("shamisen"), part("perc-cinematic")],
    },
    Style {
        id: "ambient",
        name: "Ambient",
        kind: Kind::Genre,
        tag: "Slow, floating soundscapes",
        tip: "Hold chords and let them drift; no drums needed",
        tempo: 60.0,
        scale: "lydian",
        root: 2,
        swing: 0.0,
        parts: &[part("pad-glass").chords(Add9), part("piano-ambient").chords(Add9), part("singing-bowl"), part("choir-ooh"), part("pad-dark")],
    },
    Style {
        id: "bossa-nova",
        name: "Bossa nova",
        kind: Kind::Genre,
        tag: "Brazil, gentle samba jazz",
        tip: "Soft nylon guitar chords, light percussion and a breathy flute",
        tempo: 128.0,
        scale: "major",
        root: 7,
        swing: 0.0,
        parts: &[part("acoustic-nylon").chords(Seventh), part("perc-latin"), part("bass-upright"), part("flute"), part("ep-tine").chords(Seventh)],
    },
    Style {
        id: "rock",
        name: "Classic rock",
        kind: Kind::Genre,
        tag: "Guitars, bass and drums",
        tip: "Crunchy power chords, a driving bass and a solo on the lead",
        tempo: 120.0,
        scale: "minor-pentatonic",
        root: 9,
        swing: 0.0,
        parts: &[part("kit-rock"), part("electric-crunch"), part("bass-pick"), part("electric-lead"), part("organ-rock")],
    },
    Style {
        id: "trap",
        name: "Trap",
        kind: Kind::Genre,
        tag: "Hard hip-hop beats",
        tip: "Booming 808s, rolling hi-hats (hold a hat key) and a dark bell melody",
        tempo: 140.0,
        scale: "harmonic-minor",
        root: 1,
        swing: 0.0,
        parts: &[part("machine-trap"), part("synthbass-sub"), part("pluck-fm-bells"), part("pad-dark")],
    },
    Style {
        id: "film-trailer",
        name: "Film trailer",
        kind: Kind::Genre,
        tag: "Epic, tense and huge",
        tip: "Braams and hits on the beat, risers from the trailer kit, low strings and an epic choir building up",
        tempo: 90.0,
        scale: "minor",
        root: 2,
        swing: 0.0,
        parts: &[part("fx-trailer"), part("braam").chords(Power), part("choir-epic"), part("strings-low"), part("brass-epic").chords(Power), part("piano-felt")],
    },
    Style {
        id: "celtic",
        name: "Celtic",
        kind: Kind::Genre,
        tag: "Ireland and Scotland",
        tip: "Bagpipes over their drone or a lively whistle, a fiddle, a harp and a light beat",
        tempo: 108.0,
        scale: "mixolydian",
        root: 9,
        swing: 0.2,
        parts: &[part("bagpipes-highland"), part("whistle-tin"), part("violin"), part("harp"), part("perc-cajon"), part("bagpipes-uilleann")],
    },
    Style {
        id: "chinese-traditional",
        name: "Chinese traditional",
        kind: Kind::Genre,
        tag: "Guzheng, dizi and erhu",
        tip: "Five notes that never clash: a flowing guzheng, a bright dizi or a soft xiao, and the erhu singing",
        tempo: 76.0,
        scale: "chinese",
        root: 2,
        swing: 0.0,
        parts: &[part("guzheng"), part("flute-dizi"), part("erhu"), part("flute-xiao"), part("perc-cinematic")],
    },
];

/// A style by id.
pub fn style(id: &str) -> Option<&'static Style> {
    STYLES.iter().find(|s| s.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_name_real_presets_and_scales() {
        for s in STYLES {
            assert!(crate::music::SCALES.iter().any(|x| x.id == s.scale), "{}: {}", s.id, s.scale);
            assert!(!s.parts.is_empty() && s.parts.len() <= 8, "{}", s.id);
            for p in s.parts {
                assert!(crate::catalog::find(p.preset).is_some(), "{}: {}", s.id, p.preset);
            }
            assert!((40.0..=200.0).contains(&s.tempo));
        }
    }
}
