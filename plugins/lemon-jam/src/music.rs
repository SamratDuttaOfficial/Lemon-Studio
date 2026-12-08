// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The music theory a player needs no knowledge of: scales, which note each computer key plays in one, the chords the
//! number keys play, and how a guitar would finger a chord in a given tuning.
//!
//! The keyboard rows play only the notes of the chosen scale, in order: the home row (A S D F G H J K L ; ') from the
//! root of the chosen octave, the row above (Q W E R T ...) an octave higher, the row below (Z X C V B ...) an octave
//! lower. The number row plays the scale's own chords (1 is the chord on the root, 2 on the second note, ...), so any
//! key played with any other sounds right. With chord keys on, the letter rows play chords too: each key the chord
//! built on its note.
//!
//! A chord is made of the scale's notes only (triads, sevenths, added ninths, suspended or power chords), so every chord
//! of a key fits with every other. It is voiced as a pianist would: the root low, the other notes close together in one
//! octave, so going from chord to chord the hand hardly moves.
//!
//! Keys are MIDI keys; octaves are named as Lemon Studio names them (key 60 is C5).

/// A scale: the semitones of its notes above the root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    pub id: &'static str,
    pub name: &'static str,
    pub steps: &'static [u8],
    /// Where it comes from, for grouping in a list.
    pub family: &'static str,
    /// What it sounds like, in a few words.
    pub hint: &'static str,
}

pub const SCALES: [Scale; 30] = [
    Scale { id: "major", name: "Major", steps: &[0, 2, 4, 5, 7, 9, 11], family: "Popular", hint: "Bright and happy: most pop songs" },
    Scale { id: "minor", name: "Minor", steps: &[0, 2, 3, 5, 7, 8, 10], family: "Popular", hint: "Sad, serious or moody" },
    Scale { id: "major-pentatonic", name: "Major pentatonic", steps: &[0, 2, 4, 7, 9], family: "Popular", hint: "Five notes that never clash: folk, country, the easiest start" },
    Scale { id: "minor-pentatonic", name: "Minor pentatonic", steps: &[0, 3, 5, 7, 10], family: "Popular", hint: "Rock and blues solos" },
    Scale { id: "blues", name: "Blues", steps: &[0, 3, 5, 6, 7, 10], family: "Popular", hint: "The minor pentatonic with the blue note" },
    Scale { id: "dorian", name: "Dorian", steps: &[0, 2, 3, 5, 7, 9, 10], family: "Modes", hint: "Minor, but hopeful: funk, soul, spacey rock" },
    Scale { id: "mixolydian", name: "Mixolydian", steps: &[0, 2, 4, 5, 7, 9, 10], family: "Modes", hint: "Major with a bluesy edge: classic rock" },
    Scale { id: "lydian", name: "Lydian", steps: &[0, 2, 4, 6, 7, 9, 11], family: "Modes", hint: "Dreamy and floating: film music" },
    Scale { id: "phrygian", name: "Phrygian", steps: &[0, 1, 3, 5, 7, 8, 10], family: "Modes", hint: "Dark, with a Spanish flavour" },
    Scale { id: "harmonic-minor", name: "Harmonic minor", steps: &[0, 2, 3, 5, 7, 8, 11], family: "Modes", hint: "Dramatic and classical" },
    Scale { id: "melodic-minor", name: "Melodic minor", steps: &[0, 2, 3, 5, 7, 9, 11], family: "Modes", hint: "Smooth, jazzy minor" },
    Scale { id: "bhupali", name: "Raag Bhupali", steps: &[0, 2, 4, 7, 9], family: "Indian", hint: "Calm evening raag of five notes" },
    Scale { id: "yaman", name: "Raag Yaman", steps: &[0, 2, 4, 6, 7, 9, 11], family: "Indian", hint: "Romantic evening raag, sharp Ma" },
    Scale { id: "bhairav", name: "Raag Bhairav", steps: &[0, 1, 4, 5, 7, 8, 11], family: "Indian", hint: "Devotional morning raag" },
    Scale { id: "bhairavi", name: "Raag Bhairavi", steps: &[0, 1, 3, 5, 7, 8, 10], family: "Indian", hint: "Tender and longing" },
    Scale { id: "kafi", name: "Raag Kafi", steps: &[0, 2, 3, 5, 7, 9, 10], family: "Indian", hint: "Folk and holi songs" },
    Scale { id: "khamaj", name: "Raag Khamaj", steps: &[0, 2, 4, 5, 7, 9, 10], family: "Indian", hint: "Light and playful: thumri, film songs" },
    Scale { id: "malkauns", name: "Raag Malkauns", steps: &[0, 3, 5, 8, 10], family: "Indian", hint: "Deep, meditative midnight raag" },
    Scale { id: "durga", name: "Raag Durga", steps: &[0, 2, 5, 7, 9], family: "Indian", hint: "Bright and joyful, five notes" },
    Scale { id: "todi", name: "Raag Todi", steps: &[0, 1, 3, 6, 7, 8, 11], family: "Indian", hint: "Serious, intense morning raag" },
    Scale { id: "in", name: "In (Miyako-bushi)", steps: &[0, 1, 5, 7, 8], family: "Japanese", hint: "Koto and shamisen: wistful" },
    Scale { id: "hirajoshi", name: "Hirajoshi", steps: &[0, 2, 3, 7, 8], family: "Japanese", hint: "Mysterious and haunting" },
    Scale { id: "yo", name: "Yo", steps: &[0, 2, 5, 7, 9], family: "Japanese", hint: "Folk songs, open and bright" },
    Scale { id: "kumoi", name: "Kumoi", steps: &[0, 2, 3, 7, 9], family: "Japanese", hint: "Gentle and sad" },
    Scale { id: "iwato", name: "Iwato", steps: &[0, 1, 5, 6, 10], family: "Japanese", hint: "Dark, temple bells" },
    Scale { id: "hijaz", name: "Hijaz", steps: &[0, 1, 4, 5, 7, 8, 10], family: "World", hint: "Middle Eastern and flamenco" },
    Scale { id: "double-harmonic", name: "Double harmonic", steps: &[0, 1, 4, 5, 7, 8, 11], family: "World", hint: "Exotic, Arabic and Byzantine" },
    Scale { id: "chinese", name: "Chinese pentatonic", steps: &[0, 2, 4, 7, 9], family: "World", hint: "The gong mode of Chinese folk music" },
    Scale { id: "whole-tone", name: "Whole tone", steps: &[0, 2, 4, 6, 8, 10], family: "World", hint: "Dreamy, like a dream sequence" },
    Scale { id: "chromatic", name: "All twelve notes", steps: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], family: "World", hint: "Every note, like a piano (for those who know)" },
];

/// A scale by id (the major scale when there is none).
pub fn scale(id: &str) -> &'static Scale {
    SCALES.iter().find(|s| s.id == id).unwrap_or(&SCALES[0])
}

/// The note names of the twelve pitch classes.
pub const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// A key's name as Lemon Studio writes it: 60 is "C5".
pub fn key_name(key: u8) -> String {
    format!("{}{}", NOTE_NAMES[usize::from(key % 12)], key / 12)
}

/// The rows of a computer keyboard that play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// 1 2 3 4 5 6 7 8 9 0 - =: chords.
    Number,
    /// Q W E R T Y U I O P [ ]: an octave up.
    Top,
    /// A S D F G H J K L ; ': from the root.
    Home,
    /// Z X C V B N M , . /: an octave down.
    Bottom,
}

/// Keys in each row.
pub const fn row_len(row: Row) -> usize {
    match row {
        Row::Number | Row::Top => 12,
        Row::Home => 11,
        Row::Bottom => 10,
    }
}

/// The labels printed on each row's keys (a US layout; other layouts play by position).
pub const ROW_LABELS: [&[&str]; 4] = [
    &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="],
    &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"],
    &["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'"],
    &["Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"],
];

/// The chords the chord keys play. Every one is made of the scale's own notes, so any of them fits with any other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChordKind {
    /// Three notes, every other note of the scale: the plain major and minor chords.
    #[default]
    Triad,
    /// Four notes: a triad and the seventh above it.
    Seventh,
    /// A triad and the ninth (the scale's second, an octave up) where that is a whole step above the root.
    Add9,
    /// The third left out for the second or the fourth, where the fifth is pure (else a triad).
    Sus,
    /// The root, the fifth (where the scale has it pure) and the octave.
    Power,
}

impl ChordKind {
    pub const ALL: [ChordKind; 5] = [ChordKind::Triad, ChordKind::Seventh, ChordKind::Add9, ChordKind::Sus, ChordKind::Power];

    pub fn name(self) -> &'static str {
        match self {
            ChordKind::Triad => "Triads",
            ChordKind::Seventh => "Sevenths",
            ChordKind::Add9 => "Add nine",
            ChordKind::Sus => "Suspended",
            ChordKind::Power => "Power",
        }
    }

    /// What they sound like, for a tooltip.
    pub fn hint(self) -> &'static str {
        match self {
            ChordKind::Triad => "three notes: the plain major and minor chords of the key, the sound of most pop, rock and folk songs",
            ChordKind::Seventh => "four notes: softer and jazzier, for lo-fi, neo-soul, jazz and bossa nova",
            ChordKind::Add9 => "the plain chords with a sparkling ninth added: open and dreamy, for ballads and film music",
            ChordKind::Sus => "the third swapped for the second or the fourth: open, floating and unresolved, for ambient and post-rock",
            ChordKind::Power => "root and fifth only, neither happy nor sad: what rock and metal guitars play",
        }
    }
}

/// Where a player is: the scale, its root (0 = C .. 11 = B) and the octave the home row starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub scale: &'static Scale,
    pub root: u8,
    pub octave: u8,
}

impl Place {
    /// The key of the home row's first note.
    pub fn base(&self) -> i32 {
        12 * i32::from(self.octave) + i32::from(self.root % 12)
    }

    /// Scale degree `d` (0 = the root, may be negative) counted from key `base`.
    pub fn degree(&self, base: i32, d: i32) -> i32 {
        let n = self.scale.steps.len() as i32;
        let oct = d.div_euclid(n);
        base + 12 * oct + i32::from(self.scale.steps[d.rem_euclid(n) as usize])
    }

    /// The note a melody key plays (`None` for the number row, which plays chords, and outside the keys).
    pub fn note(&self, row: Row, index: usize) -> Option<u8> {
        if index >= row_len(row) {
            return None;
        }
        let n = self.scale.steps.len() as i32;
        let d = index as i32
            + match row {
                Row::Home => 0,
                Row::Top => n,
                Row::Bottom => -n,
                Row::Number => return None,
            };
        key(self.degree(self.base(), d))
    }

    /// The chord a number key plays: the scale's notes stacked in thirds on degree `index` (keys 8, 9, 0... go on up the
    /// scale), under the home row.
    pub fn chord(&self, index: usize) -> Vec<u8> {
        if index >= row_len(Row::Number) {
            return Vec::new();
        }
        let d = index as i32;
        let base = self.base() - 12;
        // Every other note of the scale: triads in a seven-note scale, open, ringing chords in a pentatonic one. In the
        // chromatic scale every key has a major triad.
        let stack: &[i32] = if self.scale.steps.len() >= 12 { &[0, 4, 7] } else { &[0, 2, 4] };
        stack.iter().filter_map(|&k| key(self.degree(base, d + k))).collect()
    }

    /// The name of a number key's chord: "C", "Dm", "Bdim", "Esus2"...
    pub fn chord_name(&self, index: usize) -> String {
        chord_name(&self.chord(index))
    }

    /// Every key this place's melody rows can play (sorted, each once).
    pub fn keys(&self) -> Vec<u8> {
        let mut v: Vec<u8> =
            [Row::Bottom, Row::Home, Row::Top].iter().flat_map(|&r| (0..row_len(r)).filter_map(move |i| self.note(r, i))).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Key `k` (any octave) is a note of the scale.
    pub fn has(&self, k: i32) -> bool {
        let pc = (k - i32::from(self.root)).rem_euclid(12);
        self.scale.steps.iter().any(|&s| i32::from(s) == pc)
    }

    /// The chord of kind `kind` on scale degree `d` counted from key `base` (the key's root in some octave): its root,
    /// a key, and its notes as semitones above the root (0 first). Only the scale's notes are used (a power chord's
    /// fifth, a suspended chord's second or fourth only where the scale has them), so every chord fits the key. In the
    /// chromatic scale, every root has the major chords.
    pub fn chord_of(&self, base: i32, d: i32, kind: ChordKind) -> (i32, Vec<i32>) {
        let root = self.degree(base, d);
        let at = |k: i32| self.degree(base, d + k) - root;
        let has = |s: i32| self.has(root + s);
        let chromatic = self.scale.steps.len() >= 12;
        let triad = if chromatic { vec![0, 4, 7] } else { vec![0, at(2), at(4)] };
        let shape = match kind {
            ChordKind::Triad => triad,
            ChordKind::Seventh if chromatic => vec![0, 4, 7, 10],
            ChordKind::Seventh => vec![0, at(2), at(4), at(6)],
            ChordKind::Add9 => {
                let mut v = triad;
                if has(2) {
                    v.push(14);
                }
                v
            }
            ChordKind::Sus if has(7) && has(2) => vec![0, 2, 7],
            ChordKind::Sus if has(7) && has(5) => vec![0, 5, 7],
            ChordKind::Sus => triad,
            ChordKind::Power if has(7) => vec![0, 7, 12],
            ChordKind::Power => vec![0, 12],
        };
        (root, shape)
    }

    /// The chord a key plays as a chord key: its root and notes (`chord_of`, on the key's own note) and the bottom of
    /// the octave it is voiced in (`smooth`). The number row and the row below play the chords under the home row, the
    /// row above over it; a row's keys past the scale's first octave play their chords an octave up.
    pub fn chord_key(&self, row: Row, index: usize, kind: ChordKind) -> Option<(i32, Vec<i32>, i32)> {
        if index >= row_len(row) {
            return None;
        }
        let n = self.scale.steps.len() as i32;
        let d = index as i32;
        let base = self.base()
            + match row {
                Row::Number | Row::Bottom => -12,
                Row::Home => 0,
                Row::Top => 12,
            };
        let (root, shape) = self.chord_of(base, d, kind);
        Some((root, shape, base + 12 * d.div_euclid(n)))
    }
}

/// A key number as a MIDI key (`None` outside 1..=127).
pub fn key(k: i32) -> Option<u8> {
    (1..=127).contains(&k).then_some(k as u8)
}

/// The lowest a chord's bass note goes (C2, about 65 Hz): lower, it rumbles more than it sounds.
const LOWEST_BASS: i32 = 36;

/// A chord as a pianist plays it: the root low as a bass note, the other notes close together in the octave from key
/// `low` up (the root among them), so going from chord to chord the hand hardly moves. Low to high.
pub fn smooth(root: i32, shape: &[i32], low: i32) -> Vec<u8> {
    let place = |k: i32| low + (k - low).rem_euclid(12);
    let mut v: Vec<i32> = shape.iter().map(|&s| place(root + s)).collect();
    v.sort_unstable();
    v.dedup();
    let bass = place(root) - 12;
    if bass >= LOWEST_BASS {
        v.insert(0, bass);
    }
    v.into_iter().filter_map(key).collect()
}

/// Chord qualities by their notes above the root, the richer first.
const QUALITIES: [(&[i32], &str); 18] = [
    (&[0, 4, 7, 11], "maj7"),
    (&[0, 3, 7, 10], "m7"),
    (&[0, 4, 7, 10], "7"),
    (&[0, 3, 6, 10], "m7b5"),
    (&[0, 3, 6, 9], "dim7"),
    (&[0, 3, 7, 11], "mMaj7"),
    (&[0, 4, 8, 11], "maj7#5"),
    (&[0, 4, 8, 10], "7#5"),
    (&[0, 2, 4, 7], "add9"),
    (&[0, 2, 3, 7], "madd9"),
    (&[0, 2, 4, 9], "6/9"),
    (&[0, 4, 7], ""),
    (&[0, 3, 7], "m"),
    (&[0, 3, 6], "dim"),
    (&[0, 4, 8], "aug"),
    (&[0, 2, 7], "sus2"),
    (&[0, 5, 7], "sus4"),
    (&[0, 7], "5"),
];

/// A chord's name from its notes: "C", "Dm", "Bdim", "Gsus4", "Am7", "Fmaj7", "Cadd9", "E5"... On the lowest note
/// whose chord it is exactly; else, as a triad, on the lowest note that makes one (so an inversion is named by its root).
pub fn chord_name(keys: &[u8]) -> String {
    let mut sorted: Vec<u8> = keys.to_vec();
    sorted.sort_unstable();
    let Some(&lowest) = sorted.first() else { return String::new() };
    let exact = sorted.iter().find_map(|&root| {
        let mut set = [false; 12];
        for &k in keys {
            set[usize::from((k + 12 - root % 12) % 12)] = true;
        }
        QUALITIES
            .iter()
            .find(|(notes, _)| set.iter().filter(|x| **x).count() == notes.len() && notes.iter().all(|&n| set[n as usize]))
            .map(|(_, q)| format!("{}{q}", NOTE_NAMES[usize::from(root % 12)]))
    });
    if let Some(name) = exact {
        return name;
    }
    let quality = |root: u8| {
        let mut set = [false; 12];
        for &k in keys {
            set[usize::from((k + 12 - root % 12) % 12)] = true;
        }
        match (set[3], set[4], set[6], set[7], set[8], set[2], set[5]) {
            (false, true, _, true, _, _, _) => Some(""),
            (true, false, _, true, _, _, _) => Some("m"),
            (true, false, true, false, _, _, _) => Some("dim"),
            (false, true, _, false, true, _, _) => Some("aug"),
            (false, false, _, true, _, true, _) => Some("sus2"),
            (false, false, _, true, _, _, true) => Some("sus4"),
            (false, false, _, true, _, _, _) => Some("5"),
            _ => None,
        }
    };
    let (root, q) = sorted.iter().find_map(|&k| quality(k).map(|q| (k, q))).unwrap_or((lowest, ""));
    format!("{}{q}", NOTE_NAMES[usize::from(root % 12)])
}

/// The General MIDI drum key each key of a row plays: the main pieces on the home row, more drums and cymbals above,
/// hand percussion below, the rest of the percussion on the number row.
pub fn drum_key(row: Row, index: usize) -> Option<u8> {
    const NUMBER: [u8; 12] = [65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 78, 79];
    const TOP: [u8; 12] = [35, 37, 40, 44, 54, 41, 43, 48, 57, 52, 55, 56];
    const HOME: [u8; 11] = [36, 38, 42, 46, 39, 45, 47, 50, 49, 51, 53];
    const BOTTOM: [u8; 10] = [64, 63, 62, 60, 61, 82, 75, 76, 77, 81];
    match row {
        Row::Number => NUMBER.get(index),
        Row::Top => TOP.get(index),
        Row::Home => HOME.get(index),
        Row::Bottom => BOTTOM.get(index),
    }
    .copied()
}

/// A stringed instrument's tuning: its open strings, lowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning {
    pub id: &'static str,
    pub name: &'static str,
    pub strings: &'static [u8],
}

pub const TUNINGS: [Tuning; 12] = [
    Tuning { id: "standard", name: "Standard (E A D G B E)", strings: &[40, 45, 50, 55, 59, 64] },
    Tuning { id: "drop-d", name: "Drop D (D A D G B E)", strings: &[38, 45, 50, 55, 59, 64] },
    Tuning { id: "half-down", name: "Half step down (Eb)", strings: &[39, 44, 49, 54, 58, 63] },
    Tuning { id: "open-g", name: "Open G (D G D G B D)", strings: &[38, 43, 50, 55, 59, 62] },
    Tuning { id: "open-d", name: "Open D (D A D F# A D)", strings: &[38, 45, 50, 54, 57, 62] },
    Tuning { id: "dadgad", name: "DADGAD", strings: &[38, 45, 50, 55, 57, 62] },
    Tuning { id: "open-e", name: "Open E (E B E G# B E)", strings: &[40, 47, 52, 56, 59, 64] },
    Tuning { id: "drop-c", name: "Drop C (C G C F A D)", strings: &[36, 43, 48, 53, 57, 62] },
    Tuning { id: "open-c", name: "Open C (C G C G C E)", strings: &[36, 43, 48, 55, 60, 64] },
    Tuning { id: "ukulele", name: "Ukulele (G C E A)", strings: &[67, 60, 64, 69] },
    Tuning { id: "mandolin", name: "Mandolin (G D A E)", strings: &[55, 62, 69, 76] },
    Tuning { id: "banjo", name: "Banjo, open G (g D G B D)", strings: &[67, 50, 55, 59, 62] },
];

/// A tuning by id (standard when there is none).
pub fn tuning(id: &str) -> &'static Tuning {
    TUNINGS.iter().find(|t| t.id == id).unwrap_or(&TUNINGS[0])
}

/// How a guitarist would play a chord in a tuning: one note per string that can take a note of the chord within a
/// four-fret hand position (open strings too), the lowest string that plays starting on the chord's root. Strings
/// left out are not strummed. Returned in string order.
pub fn voicing(chord: &[u8], t: &Tuning) -> Vec<u8> {
    let Some(&root) = chord.iter().min() else { return Vec::new() };
    let pcs: Vec<u8> = chord.iter().map(|k| k % 12).collect();
    let in_chord = |k: u8| pcs.contains(&(k % 12));
    let mut best: Option<(f32, Vec<Option<u8>>)> = None;
    for pos in 0..10u8 {
        let mut notes: Vec<Option<u8>> = Vec::with_capacity(t.strings.len());
        for &s in t.strings {
            let fret = std::iter::once(0).chain(pos.max(1)..pos.max(1) + 4).find(|&f| in_chord(s + f));
            notes.push(fret.map(|f| s + f));
        }
        // The bass must be the root: strings below the first root are left out (except re-entrant tunings, whose
        // first string is not the lowest).
        let lowest_first = t.strings.windows(2).all(|w| w[0] <= w[1]);
        if lowest_first {
            if let Some(first_root) = notes.iter().position(|n| n.is_some_and(|k| k % 12 == root % 12)) {
                for n in notes.iter_mut().take(first_root) {
                    *n = None;
                }
            } else {
                continue;
            }
        }
        let played = notes.iter().filter(|n| n.is_some()).count();
        let covered = pcs.iter().filter(|pc| notes.iter().any(|n| n.is_some_and(|k| k % 12 == **pc))).count();
        let cost = (t.strings.len() - played) as f32 * 2.0 + (pcs.len() - covered) as f32 * 4.0 + f32::from(pos) * 0.3;
        if best.as_ref().is_none_or(|b| cost < b.0) {
            best = Some((cost, notes));
        }
    }
    best.map(|b| b.1.into_iter().flatten().collect()).unwrap_or_else(|| chord.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(scale: &str, root: u8, octave: u8) -> Place {
        Place { scale: self::scale(scale), root, octave }
    }

    #[test]
    fn the_home_row_walks_the_scale_from_the_root() {
        let p = at("major", 0, 5);
        let home: Vec<u8> = (0..11).filter_map(|i| p.note(Row::Home, i)).collect();
        assert_eq!(home, vec![60, 62, 64, 65, 67, 69, 71, 72, 74, 76, 77]);
        assert_eq!(p.note(Row::Top, 0), Some(72));
        assert_eq!(p.note(Row::Bottom, 0), Some(48));
        let p = at("minor-pentatonic", 9, 4);
        let home: Vec<u8> = (0..6).filter_map(|i| p.note(Row::Home, i)).collect();
        assert_eq!(home, vec![57, 60, 62, 64, 67, 69]);
    }

    #[test]
    fn number_keys_play_the_scales_chords() {
        let p = at("major", 0, 5);
        let names: Vec<String> = (0..7).map(|i| p.chord_name(i)).collect();
        assert_eq!(names, ["C", "Dm", "Em", "F", "G", "Am", "Bdim"]);
        assert_eq!(p.chord(0), vec![48, 52, 55]);
        let p = at("minor", 9, 5);
        assert_eq!(p.chord_name(0), "Am");
        // C E A is A minor over C; D G C is G suspended.
        assert_eq!(chord_name(&[48, 52, 57]), "Am");
        assert_eq!(chord_name(&[50, 55, 60]), "Gsus4");
    }

    #[test]
    fn chord_keys_play_chords_of_the_key() {
        let p = at("major", 0, 5);
        let names = |kind: ChordKind| -> Vec<String> {
            (0..7)
                .map(|i| {
                    let (root, shape, low) = p.chord_key(Row::Home, i, kind).unwrap();
                    chord_name(&smooth(root, &shape, low))
                })
                .collect()
        };
        assert_eq!(names(ChordKind::Triad), ["C", "Dm", "Em", "F", "G", "Am", "Bdim"]);
        assert_eq!(names(ChordKind::Seventh), ["Cmaj7", "Dm7", "Em7", "Fmaj7", "G7", "Am7", "Bm7b5"]);
        // The ninth only where it is a whole step up (E and B have a half step: they stay triads).
        assert_eq!(names(ChordKind::Add9), ["Cadd9", "Dmadd9", "Em", "Fadd9", "Gadd9", "Amadd9", "Bdim"]);
        // The second where the fifth is pure, else the fourth; B has no pure fifth.
        assert_eq!(names(ChordKind::Sus), ["Csus2", "Dsus2", "Esus4", "Fsus2", "Gsus2", "Asus2", "Bdim"]);
        assert_eq!(names(ChordKind::Power)[..6], ["C5", "D5", "E5", "F5", "G5", "A5"]);
        // Every note of every chord is in the scale.
        for kind in ChordKind::ALL {
            for row in [Row::Number, Row::Top, Row::Home, Row::Bottom] {
                for i in 0..row_len(row) {
                    let (root, shape, low) = p.chord_key(row, i, kind).unwrap();
                    assert!(smooth(root, &shape, low).iter().all(|&k| p.has(i32::from(k))), "{kind:?} {row:?} {i}");
                }
            }
        }
    }

    #[test]
    fn chords_are_voiced_close_over_their_root() {
        let p = at("major", 0, 5);
        // C: C3 under C4 E4 G4; G: G3 under D4 G4 B4 (the hand stays where it was).
        let (root, shape, low) = p.chord_key(Row::Home, 0, ChordKind::Triad).unwrap();
        assert_eq!(smooth(root, &shape, low), vec![48, 60, 64, 67]);
        let (root, shape, low) = p.chord_key(Row::Home, 4, ChordKind::Triad).unwrap();
        assert_eq!(smooth(root, &shape, low), vec![55, 62, 67, 71]);
        // Past the scale's first octave, a row goes up an octave; the row above is an octave over the home row.
        let (root, shape, low) = p.chord_key(Row::Home, 7, ChordKind::Triad).unwrap();
        assert_eq!(smooth(root, &shape, low), vec![60, 72, 76, 79]);
        let (root, shape, low) = p.chord_key(Row::Top, 0, ChordKind::Triad).unwrap();
        assert_eq!(smooth(root, &shape, low), vec![60, 72, 76, 79]);
        // No bass below C2.
        let low_place = at("major", 0, 3);
        let (root, shape, low) = low_place.chord_key(Row::Number, 0, ChordKind::Triad).unwrap();
        assert_eq!(smooth(root, &shape, low), vec![24, 28, 31]);
    }

    #[test]
    fn drums_map_to_general_midi() {
        assert_eq!(drum_key(Row::Home, 0), Some(36));
        assert_eq!(drum_key(Row::Home, 1), Some(38));
        assert_eq!(drum_key(Row::Home, 2), Some(42));
        assert_eq!(drum_key(Row::Home, 11), None);
    }

    #[test]
    fn a_guitar_fingers_open_chords() {
        let std = tuning("standard");
        // C major: x 3 2 0 1 0.
        assert_eq!(voicing(&[48, 52, 55], std), vec![48, 52, 55, 60, 64]);
        // E minor: all six strings.
        assert_eq!(voicing(&[40, 43, 47], std), vec![40, 47, 52, 55, 59, 64]);
        // Every voicing holds only chord notes and starts on the root.
        for c in 0..12u8 {
            let chord = [48 + c, 52 + c, 55 + c];
            let v = voicing(&chord, std);
            assert!(v.len() >= 3, "{c}: {v:?}");
            assert_eq!(v[0] % 12, chord[0] % 12);
            assert!(v.iter().all(|k| chord.iter().any(|c| c % 12 == k % 12)));
        }
    }
}
