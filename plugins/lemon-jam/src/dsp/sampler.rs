// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Recorded instruments: notes and hits from free sample libraries (listed with their licences in
//! `plugins/lemon-jam/samples/CREDITS.md`), kept in the program as FLAC files and decoded the first time they are
//! wanted.
//!
//! An instrument is a set of zones, each one recorded note covering the keys and velocities around it. A key plays
//! every zone it falls in (an ensemble layers a few), sped up or slowed down to its pitch. A held note loops the steady
//! middle of its recording; a ringing one (a piano's, a harp's) loops the quiet end of its recording while fading on at
//! the rate the recording faded, so it rings as long as the instrument would. A drum piece is a few recordings of one
//! hit, from soft to hard, with a couple of takes of each so that repeated hits differ.

use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;

use super::core::{db, key_hz, Adsr, Env, Rng, Svf};
use super::recs::{COUNT, RECS};
use super::NoteInfo;

/// A recording.
pub struct Rec {
    /// The FLAC file.
    pub flac: &'static [u8],
    /// Its pitch as a key (69 = A 440 Hz; between keys when it was played a little out of tune).
    pub key: f32,
    /// Its loop: once `end` is reached, frames `start..end` repeat (`end` 0: it plays once).
    pub start: u32,
    pub end: u32,
    /// dB per second it fades by once it has reached its loop (a ringing note; 0 for a held one).
    pub fade: f32,
}

/// A recording on a span of keys and velocities (0..=127).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub rec: u16,
    pub lo: u8,
    pub hi: u8,
    pub vlo: u8,
    pub vhi: u8,
    /// dB.
    pub gain: f32,
}

/// A recorded instrument.
#[derive(Clone, Copy, PartialEq)]
pub struct Inst {
    pub id: &'static str,
    pub zones: &'static [Zone],
}

impl fmt::Debug for Inst {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Inst({})", self.id)
    }
}

/// A drum piece's recordings: `layers` velocities from soft to hard, `takes` of each, in that order from `first`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hits {
    pub first: u16,
    pub layers: u8,
    pub takes: u8,
    /// Semitones the recordings are tuned by.
    pub tune: f32,
    /// dB.
    pub gain: f32,
}

impl Hits {
    pub const NONE: Hits = Hits { first: 0, layers: 0, takes: 0, tune: 0.0, gain: 0.0 };

    pub const fn tune(self, semis: f32) -> Hits {
        Hits { tune: semis, ..self }
    }

    pub const fn gain(self, db: f32) -> Hits {
        Hits { gain: db, ..self }
    }

    pub fn is_some(&self) -> bool {
        self.layers > 0 && self.takes > 0
    }

    fn recs(&self) -> std::ops::Range<usize> {
        let first = usize::from(self.first);
        first..first + usize::from(self.layers) * usize::from(self.takes)
    }
}

/// How a recorded instrument is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sampled {
    pub inst: &'static Inst,
    /// How much a soft touch darkens the sound, 0..1.
    pub soft: f32,
    /// Copies of each note played at once, a little apart in pitch and time and spread across the stereo field (a
    /// choir from a few singers, a honky-tonk piano's out-of-tune strings), 1..=3.
    pub unison: u8,
    /// Cents between the copies, and seconds between their starts.
    pub detune: f32,
    pub stagger: f32,
    /// Keys away from the played one that the zones are looked up at (a viola played on a violin's recordings from a
    /// fifth up, slowed to sound a fifth lower: the violin's body made bigger).
    pub shift: i8,
}

impl Sampled {
    pub const fn new(inst: &'static Inst) -> Sampled {
        Sampled { inst, soft: 0.4, unison: 1, detune: 0.0, stagger: 0.0, shift: 0 }
    }

    pub const fn soft(self, soft: f32) -> Sampled {
        Sampled { soft, ..self }
    }

    pub const fn unison(self, copies: u8, cents: f32, secs: f32) -> Sampled {
        Sampled { unison: copies, detune: cents, stagger: secs, ..self }
    }

    pub const fn shift(self, keys: i8) -> Sampled {
        Sampled { shift: keys, ..self }
    }
}

/// A recording decoded: mono 16-bit samples at `rate` (as the recordings are, so half the memory of floats and none
/// of their sound lost), and after its `frames` a few more for the interpolation to read (the loop's start again, or
/// silence).
pub struct Pcm {
    pub rate: f32,
    pub frames: usize,
    pub data: Box<[i16]>,
}

/// A 16-bit sample's value as a float.
const SCALE: f32 = 1.0 / 32768.0;

impl fmt::Debug for Pcm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pcm({} frames at {} Hz)", self.frames, self.rate)
    }
}

/// Samples kept after a recording's end.
const GUARD: usize = 4;

static PCM: [OnceLock<Pcm>; COUNT] = [const { OnceLock::new() }; COUNT];

fn decode(i: usize) -> Pcm {
    let rec = &RECS[i];
    let (rate, mut data): (f32, Vec<i16>) = match os_engine::sample::decode_bytes(rec.flac.to_vec(), Some("flac")) {
        Ok(s) => (s.rate as f32, s.left.iter().map(|v| (v * 32768.0).round().clamp(-32768.0, 32767.0) as i16).collect()),
        Err(_) => (48_000.0, Vec::new()),
    };
    let (start, end) = (rec.start as usize, rec.end as usize);
    if end > start + GUARD && end <= data.len() {
        data.truncate(end);
        data.extend_from_within(start..start + GUARD);
        Pcm { rate, frames: end, data: data.into_boxed_slice() }
    } else {
        let frames = data.len();
        data.extend([0; GUARD]);
        Pcm { rate, frames, data: data.into_boxed_slice() }
    }
}

/// Recording `i`, decoded (the first call decodes it, which blocks: make it off the audio thread).
pub fn pcm(i: usize) -> Option<&'static Pcm> {
    PCM.get(i).map(|c| c.get_or_init(|| decode(i)))
}

/// Recording `i` if it has been decoded (never blocks).
fn ready(i: usize) -> Option<&'static Pcm> {
    PCM.get(i)?.get()
}

/// Decodes the recordings an instrument plays.
pub fn load_inst(inst: &Inst) {
    for z in inst.zones {
        pcm(usize::from(z.rec));
    }
}

/// Decodes a drum piece's recordings.
pub fn load_hits(h: &Hits) {
    for i in h.recs() {
        pcm(i);
    }
}

/// Decodes every recording, on a few threads at once (blocks until done).
pub fn load_all() {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= COUNT {
                    break;
                }
                pcm(i);
            });
        }
    });
}

/// Starts decoding every recording on a thread of its own (once), so that whatever is chosen later is ready.
pub fn load_all_soon() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if !STARTED.swap(true, Ordering::AcqRel) {
        let _ = std::thread::Builder::new().name("lemon-jam-recordings".into()).spawn(load_all);
    }
}

/// Copies of a note a voice plays at most (zones layered times unison copies).
const HEADS: usize = 4;
/// The most samples rendered at once (the synth's chunk).
const MAX_BLOCK: usize = 64;

/// One recording playing.
#[derive(Clone, Copy, Debug, Default)]
struct Head {
    pcm: Option<&'static Pcm>,
    /// Where it is, in the recording's frames.
    pos: f64,
    /// Frames to advance per sample for each Hz the voice plays at (or per sample, for a hit).
    rate: f32,
    gain: f32,
    gl: f32,
    gr: f32,
    /// The loop (`end` 0: none).
    start: f64,
    end: f64,
    /// The fade while looping: its level now, and what it is multiplied by for each frame of the recording.
    fade: f32,
    fall: f32,
    /// Samples before it starts.
    wait: u32,
    /// Blocks it has been all but silent for.
    quiet: u32,
    done: bool,
}

/// A note or hit playing from recordings.
#[derive(Clone, Copy, Debug, Default)]
pub struct SampledVoice {
    heads: [Head; HEADS],
    n: usize,
    /// Notes follow the pitch they are played at; hits keep their own.
    pitched: bool,
    env: Env,
    sr: f32,
    /// The soft-touch filter, one for each side.
    lp: [Svf; 2],
    lp_on: bool,
}

/// 4-point Hermite interpolation of `d` at `i + f` (`d` holds at least `i + 3` samples).
#[inline]
fn hermite(d: &[i16], i: usize, f: f32) -> f32 {
    let xm1 = f32::from(if i > 0 { d[i - 1] } else { d[i] });
    let (x0, x1, x2) = (f32::from(d[i]), f32::from(d[i + 1]), f32::from(d[i + 2]));
    let c = (x1 - xm1) * 0.5;
    let v = x0 - x1;
    let w = c + v;
    let a = w + v + (x2 - x0) * 0.5;
    let b = w + a;
    ((a * f - b) * f + c) * f + x0
}

impl SampledVoice {
    /// Starts a note (`slur`: it follows on from another, so it starts in its recording's steady part, fading in).
    pub fn start(&mut self, p: &Sampled, amp: &Adsr, note: &NoteInfo, sr: f32, slur: bool) {
        *self = SampledVoice { pitched: true, sr, ..SampledVoice::default() };
        let mut rng = Rng::new(note.seed);
        let key = (i16::from(note.key) + i16::from(p.shift)).clamp(0, 127) as u8;
        let vel = (note.vel.clamp(0.0, 1.0) * 127.0).round() as u8;
        // The zones the key and velocity fall in; else the nearest one at this velocity (a key beyond the instrument's
        // range), else the nearest at any.
        let mut zones: [Option<&Zone>; HEADS] = [None; HEADS];
        let mut found = 0;
        for z in p.inst.zones {
            if found < HEADS && (z.lo..=z.hi).contains(&key) && (z.vlo..=z.vhi).contains(&vel) {
                zones[found] = Some(z);
                found += 1;
            }
        }
        if found == 0 {
            let dist = |z: &Zone| if key < z.lo { z.lo - key } else { key.saturating_sub(z.hi) };
            let near = p
                .inst
                .zones
                .iter()
                .filter(|z| (z.vlo..=z.vhi).contains(&vel))
                .min_by_key(|z| dist(z))
                .or_else(|| p.inst.zones.iter().min_by_key(|z| dist(z)));
            if let Some(z) = near {
                zones[0] = Some(z);
                found = 1;
            }
        }
        let copies = usize::from(p.unison.clamp(1, 3));
        let spread = if copies > 1 { 1.0 / (copies as f32).sqrt() } else { 1.0 };
        for z in zones.iter().take(found).flatten() {
            let Some(pcm) = ready(usize::from(z.rec)) else { continue };
            let rec = &RECS[usize::from(z.rec)];
            for c in 0..copies {
                if self.n == HEADS {
                    break;
                }
                let (cents, pan) = if copies > 1 {
                    let at = c as f32 / (copies - 1) as f32 * 2.0 - 1.0;
                    (at * p.detune * 0.5 + rng.soft_noise() * p.detune * 0.15, at * 0.6)
                } else {
                    (0.0, 0.0)
                };
                let looped = rec.end > rec.start && (rec.end as usize) <= pcm.frames;
                let mut pos = if slur && looped && rec.fade <= 0.0 { f64::from(rec.start) } else { 0.0 };
                if slur && !looped {
                    // No steady part to start in: skip the attack's first moments instead.
                    pos = (0.03 * pcm.rate as f64).min(pcm.frames as f64 * 0.5);
                }
                let wait = if c > 0 { ((c as f32 + rng.unit() * 0.5) * p.stagger * sr) as u32 } else { 0 };
                self.heads[self.n] = Head {
                    pcm: Some(pcm),
                    pos,
                    rate: pcm.rate / sr / key_hz(rec.key) * 2f32.powf(cents / 1200.0),
                    gain: db(z.gain) * spread,
                    gl: (1.0 - pan).min(1.0),
                    gr: (1.0 + pan).min(1.0),
                    start: if looped { f64::from(rec.start) } else { 0.0 },
                    end: if looped { f64::from(rec.end) } else { 0.0 },
                    fade: 1.0,
                    fall: if looped && rec.fade > 0.0 { db(-rec.fade / pcm.rate) } else { 1.0 },
                    wait,
                    quiet: 0,
                    done: false,
                };
                self.n += 1;
            }
        }
        let env = if slur { Adsr { a: amp.a.max(0.06), ..*amp } } else { *amp };
        self.env.start(&env, sr);
        // A soft touch is darker: the cutoff falls up to six octaves below the top at the softest.
        let cutoff = 20_000.0 * 2f32.powf(-p.soft.clamp(0.0, 1.0) * 6.0 * (1.0 - note.vel.clamp(0.0, 1.0)));
        if cutoff < 0.4 * sr {
            self.lp_on = true;
            for f in &mut self.lp {
                f.set(cutoff, 0.0, sr);
            }
        }
    }

    /// Starts a drum hit at `level` (the piece's in its kit): the layer its velocity reaches, one of that layer's takes.
    pub fn hit(&mut self, h: &Hits, level: f32, note: &NoteInfo, sr: f32) {
        *self = SampledVoice { pitched: false, sr, ..SampledVoice::default() };
        let mut rng = Rng::new(note.seed);
        let (layers, takes) = (usize::from(h.layers.max(1)), usize::from(h.takes.max(1)));
        let layer = ((note.vel.clamp(0.0, 1.0) * layers as f32) as usize).min(layers - 1);
        let take = rng.next_u32() as usize % takes;
        let i = usize::from(h.first) + layer * takes + take;
        if let Some(pcm) = ready(i) {
            self.heads[0] = Head {
                pcm: Some(pcm),
                rate: pcm.rate / sr * 2f32.powf(h.tune / 12.0),
                gain: db(h.gain) * level,
                gl: 1.0,
                gr: 1.0,
                fade: 1.0,
                fall: 1.0,
                ..Head::default()
            };
            self.n = 1;
        }
        self.env.start(&Adsr::new(0.0, 1.0, 1.0, 0.05), sr);
    }

    /// The key went up.
    pub fn release(&mut self) {
        self.env.release();
    }

    /// Fades out in `secs` (the voice is wanted, or a hi-hat closed on it).
    pub fn choke(&mut self, secs: f32) {
        self.env.fade(secs, self.sr);
    }

    /// Adds the next `l.len()` samples (at most 64) at `hz` to `l` and `r`; false once it has ended.
    pub fn render(&mut self, hz: f32, level: f32, l: &mut [f32], r: &mut [f32]) -> bool {
        let n = l.len().min(r.len()).min(MAX_BLOCK);
        let mut env = [0.0f32; MAX_BLOCK];
        for e in env.iter_mut().take(n) {
            *e = self.env.next();
        }
        let mut alive = false;
        for h in self.heads.iter_mut().take(self.n) {
            let Some(pcm) = h.pcm else { continue };
            if h.done {
                continue;
            }
            let data = &pcm.data[..];
            let step = f64::from(if self.pitched { hz * h.rate } else { h.rate });
            let frames = pcm.frames as f64;
            let gain = h.gain * h.fade * level * SCALE;
            let mut peak = 0.0f32;
            let mut moved = 0.0f64;
            for k in 0..n {
                if h.wait > 0 {
                    h.wait -= 1;
                    continue;
                }
                if h.end <= 0.0 && h.pos >= frames {
                    h.done = true;
                    break;
                }
                let i = h.pos as usize;
                let x = hermite(data, i, (h.pos - i as f64) as f32) * gain * env[k];
                peak = peak.max(x.abs());
                l[k] += x * h.gl;
                r[k] += x * h.gr;
                h.pos += step;
                moved += step;
                if h.end > 0.0 && h.pos >= h.end {
                    h.pos -= h.end - h.start;
                }
            }
            if h.fall < 1.0 && h.end > 0.0 && h.pos >= h.start {
                h.fade *= h.fall.powf(moved as f32);
            }
            // A note faded to nothing in its loop, or a hit's silent tail, has ended.
            let past_attack = h.pos > (0.05 * pcm.rate) as f64;
            h.quiet = if past_attack && h.wait == 0 && peak < 2e-5 { h.quiet + 1 } else { 0 };
            if h.quiet > 16 {
                h.done = true;
            }
            alive |= !h.done;
        }
        if self.lp_on {
            for k in 0..n {
                l[k] = self.lp[0].lp(l[k]);
                r[k] = self.lp[1].lp(r[k]);
            }
        }
        alive && !self.env.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hermite_passes_through_its_points() {
        let d = [0, 1, 4, 9, 16, 25];
        assert_eq!(hermite(&d, 2, 0.0), 4.0);
        assert!((hermite(&d, 2, 0.5) - 6.25).abs() < 0.2);
    }

    #[test]
    fn every_recording_decodes_with_its_loop() {
        load_all();
        for (i, rec) in RECS.iter().enumerate() {
            let p = pcm(i).unwrap();
            assert!(p.frames > 100, "recording {i} is empty");
            assert!(p.data.len() == p.frames + GUARD);
            assert!(p.data[..p.frames].iter().any(|&v| v.unsigned_abs() > 100), "recording {i} is silent");
            if rec.end > 0 {
                assert_eq!(p.frames, rec.end as usize, "recording {i}: its loop ends where it does");
                assert!(rec.start > 0 && rec.start + 64 < rec.end, "recording {i}: a loop too short");
            }
            assert!((0.0..=128.0).contains(&rec.key));
        }
    }

    #[test]
    fn zones_cover_their_instruments() {
        for inst in super::super::recs::INSTS {
            assert!(!inst.zones.is_empty(), "{}", inst.id);
            for z in inst.zones {
                assert!(usize::from(z.rec) < COUNT && z.lo <= z.hi && z.vlo <= z.vhi, "{}", inst.id);
            }
            // Every velocity finds a zone at every key from the lowest zone to the highest.
            let (lo, hi) = (inst.zones.iter().map(|z| z.lo).min().unwrap(), inst.zones.iter().map(|z| z.hi).max().unwrap());
            for key in lo..=hi {
                for vel in [1u8, 40, 64, 90, 127] {
                    assert!(
                        inst.zones.iter().any(|z| (z.lo..=z.hi).contains(&key) && (z.vlo..=z.vhi).contains(&vel)),
                        "{}: key {key} velocity {vel}",
                        inst.id
                    );
                }
            }
        }
    }
}
