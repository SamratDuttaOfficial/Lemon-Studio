// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The Lemon Jam window (`crate::jam_win`): the instruments and the styles on the left; on the right the key and the
//! time, the chords and the drone, the keyboard as it plays now, the loop's buttons and the layers. Every control says
//! what it does in its tooltip, with its key where it has one.
// Lemon: ui/lemon-design.md

use std::borrow::Cow;

use os_theme::design::lemon as brand;
use os_ui::kit::{self, lemon as lk};
use os_ui::{Color, Font, Rect};

use super::FrameInfo;
use crate::app::{Action, State, Ui, Win};
use crate::icons::{self, Icon};
use crate::jam_win::{self as jw, JamAct, Menu, Slider, ROWS};
use lemon_jam::catalog::{self, Group};
use lemon_jam::music::{self, Row};
use lemon_jam::session::ChordPlay;
use lemon_jam::styles::{Kind, Style, STYLES};

pub const SIZE: (f32, f32) = (960.0, 664.0);

pub fn rect(s: &State) -> Rect {
    Rect::new(s.jam.pos.0, s.jam.pos.1, SIZE.0, SIZE.1)
}

pub fn bounds(s: &State) -> Rect {
    rect(s).outset(1.0)
}

/// What a button shows.
enum Face<'a> {
    Text(&'a str),
    Icon(Icon),
    Both(Icon, &'a str),
}

/// Text vertically centred on `cy` from `x` (or centred on `x` when `center`).
fn label(ui: &mut Ui, f: Font, x: f32, cy: f32, center: bool, col: Color, s: &str) {
    let lh = ui.c.line_height(f);
    let y = (cy - lh / 2.0).round();
    let x = if center { (x - ui.c.text_width(f, s) / 2.0).round() } else { x };
    ui.c.text(f, x, y, col, s);
}

/// Text centred in `r` when it fits, else from its left edge, cut at its right.
fn fit(ui: &mut Ui, f: Font, r: Rect, col: Color, s: &str) {
    let lh = ui.c.line_height(f);
    let y = (r.cy() - lh / 2.0).round();
    let w = ui.c.text_width(f, s);
    if w <= r.w {
        ui.c.text(f, (r.cx() - w / 2.0).round(), y, col, s);
    } else {
        ui.c.text_clip(f, r.x, y, r.w, col, s);
    }
}

/// Text from `x`, centred on `cy`, cut at width `w`.
fn clipped(ui: &mut Ui, f: Font, x: f32, cy: f32, w: f32, col: Color, s: &str) {
    let lh = ui.c.line_height(f);
    ui.c.text_clip(f, x, (cy - lh / 2.0).round(), w, col, s);
}

/// A caption over or before a group of controls ("KEY", "LAYERS").
fn caption(ui: &mut Ui, x: f32, cy: f32, s: &str) {
    let t = ui.t;
    label(ui, Font::new(11), x, cy, false, t.text_dim, s);
}

/// The lit colour: the brand's lemon, or the theme's pill colour in the Citrus skin.
fn lit(ui: &Ui) -> Color {
    if super::lemon(ui) { ui.t.brand_lit(brand::MAIN) } else { ui.t.pill }
}

/// A raised area of the window.
fn card(ui: &mut Ui, r: Rect) {
    let t = ui.t;
    if super::lemon(ui) {
        lk::outlined(ui.c, r, 8.0, t.s(0x151719), t.s(0x26292b));
    } else {
        ui.c.fill_rect(r, t.s(0x151719));
        ui.c.fill_rect(r.inset(1.0), t.s(0x2a2d2f));
    }
}

fn draw_face(ui: &mut Ui, r: Rect, face: &Face, ink: Color) {
    let f = Font::new(13);
    match face {
        Face::Text(s) => label(ui, f, r.cx(), r.cy(), true, ink, s),
        Face::Icon(i) => icons::draw(ui.c, *i, Rect::new(r.cx() - 7.0, r.cy() - 7.0, 14.0, 14.0), ink),
        Face::Both(i, s) => {
            let w = ui.c.text_width(f, s) + 19.0;
            let x = (r.cx() - w / 2.0).round();
            icons::draw(ui.c, *i, Rect::new(x, r.cy() - 7.0, 14.0, 14.0), ink);
            label(ui, f, x + 19.0, r.cy(), false, ink, s);
        }
    }
}

/// A button, lit while `on`. One that can't act now is drawn as an outline and its tooltip says why.
fn button(ui: &mut Ui, r: Rect, a: JamAct, hint: impl Into<Cow<'static, str>>, face: Face, on: bool, enabled: bool) {
    let t = ui.t;
    if !enabled {
        ui.hit(r, Action::Jam(JamAct::Info), hint);
        kit::button(ui.c, t, r, kit::State::NORMAL.with_disabled(true));
        draw_face(ui, r, &face, t.text_dim.with_alpha(120));
        return;
    }
    let a = Action::Jam(a);
    let hov = ui.hit(r, a.clone(), hint);
    let down = ui.down(r, &a);
    kit::button(ui.c, t, r, kit::State::new(hov, down, on));
    let ink = if on || down { t.pill_text } else if hov { t.tx(0xffffff) } else { t.text };
    draw_face(ui, r, &face, ink);
}

/// A choice of a set (a tab, a family, a key): lit when it is the one chosen.
fn pill(ui: &mut Ui, r: Rect, a: JamAct, text: &str, hint: impl Into<Cow<'static, str>>, on: bool) {
    let a = Action::Jam(a);
    let hov = ui.hit(r, a.clone(), hint);
    let down = ui.down(r, &a);
    kit::pill(ui.c, ui.t, r, text, Font::new(13), kit::State::new(hov, down, on));
}

/// A box that opens a menu.
fn combo(ui: &mut Ui, r: Rect, a: JamAct, text: &str, hint: impl Into<Cow<'static, str>>, enabled: bool) {
    let t = ui.t;
    let a = Action::Jam(if enabled { a } else { JamAct::Info });
    let hov = ui.hit(r, a.clone(), hint);
    let st = kit::State::new(hov && enabled, enabled && ui.down(r, &a), false).with_disabled(!enabled);
    kit::combo(ui.c, t, r, text, Font::new(13), st);
    if !enabled {
        ui.veil(r, t.s(0x26292b));
    }
}

/// A row of a list (an instrument, a preset, a style): marked when chosen; `dot`: the one playing.
fn row_button(ui: &mut Ui, r: Rect, a: JamAct, text: &str, hint: impl Into<Cow<'static, str>>, on: bool, dot: bool) {
    let t = ui.t;
    let a = Action::Jam(a);
    let hov = ui.hit(r, a.clone(), hint);
    let lemon = super::lemon(ui);
    if on {
        if lemon {
            lk::outlined(ui.c, r, 5.0, t.s(0x0f1112), t.s(0x17191b));
        } else {
            ui.c.fill_rect(r, t.s(0x17191b));
        }
    } else if hov {
        ui.c.fill_rrect(r, 5.0, t.s(0x34383b));
    }
    let lit = lit(ui);
    if dot {
        ui.c.fill_rrect(Rect::new(r.x + 4.0, r.cy() - 3.0, 6.0, 6.0), 3.0, lit);
    }
    let ink = if on { lit } else if hov { t.tx(0xffffff) } else { t.text };
    clipped(ui, Font::new(13), r.x + 14.0, r.cy(), r.w - 17.0, ink, text);
}

/// A slider: a dark track filled to its value (from the middle when it goes either way), its name on the left and its
/// value on the right.
#[allow(clippy::too_many_arguments)]
fn slider(ui: &mut Ui, r: Rect, sl: Slider, hint: impl Into<Cow<'static, str>>, name: &str, value: &str, v: f32, enabled: bool) {
    let t = ui.t;
    let a = Action::Jam(if enabled { JamAct::Slider(sl) } else { JamAct::Info });
    let hov = ui.hit(r, a.clone(), hint) && enabled;
    let held = enabled && ui.held(&a);
    let base = t.s(0x15181a);
    lk::outlined(ui.c, r, 5.0, t.s(0x0e1011), if hov || held { base.shade(0.08) } else { base });
    let fill = lit(ui).with_alpha(if !enabled { 35 } else if hov || held { 120 } else { 90 });
    let inner = r.inset(2.0);
    let v = v.clamp(0.0, 1.0);
    let (a0, a1) = if sl.bipolar() {
        let (m, x) = (inner.x + inner.w / 2.0, inner.x + inner.w * v);
        (m.min(x), m.max(x))
    } else {
        (inner.x, inner.x + inner.w * v)
    };
    if a1 - a0 >= 1.0 {
        ui.c.fill_rrect(Rect::new(a0, inner.y, a1 - a0, inner.h), 3.0, fill);
    }
    if sl.bipolar() {
        ui.c.fill_rect(Rect::new((inner.x + inner.w / 2.0).round(), inner.y + 2.0, 1.0, inner.h - 4.0), t.text_dim.with_alpha(110));
    }
    let f = Font::new(12);
    let (ink, dim) = if enabled { (t.text, t.text_dim) } else { (t.text_dim, t.text_dim.with_alpha(120)) };
    label(ui, f, r.x + 7.0, r.cy(), false, ink, name);
    let w = ui.c.text_width(f, value);
    label(ui, f, r.right() - 7.0 - w, r.cy(), false, dim, value);
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn percent(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

/// A sound slider's value round its preset's: "As the preset", "+30%".
fn around(v: f32) -> String {
    let p = ((v - 0.5) * 200.0).round() as i32;
    if p == 0 { "Preset".into() } else { format!("{p:+}%") }
}

pub fn paint(ui: &mut Ui, s: &State, _f: &FrameInfo) {
    let t = ui.t;
    let win = rect(s);
    let (x0, y0) = (win.x, win.y);
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let lemon = super::lemon(ui);
    let (bg, line) = (t.s(0x1d2022), t.s(0x111315));
    if lemon {
        lk::outlined(ui.c, win, lk::r_panel(t), line, bg);
    } else {
        ui.c.fill_rect(win, line);
        ui.c.fill_rect(win.inset(1.0), bg);
    }
    ui.hit(win, Action::Swallow, "");
    ui.hit(at(1.0, 1.0, SIZE.0 - 2.0, 29.0), Action::WinDrag(Win::Jam), "");
    let lit = lit(ui);
    icons::draw(ui.c, Icon::Jam, at(10.0, 6.0, 18.0, 18.0), lit);
    let title = Font::new(17);
    label(ui, title, x0 + 34.0, y0 + 15.0, false, t.text, "Lemon Jam");
    let tw = ui.c.text_width(title, "Lemon Jam");
    label(ui, Font::new(13), x0 + 34.0 + tw + 12.0, y0 + 16.0, false, t.text_dim, "Play any instrument in key with your computer keyboard");
    if let Some(st) = s.jam.session.style.and_then(lemon_jam::styles::style) {
        let text = format!("In the style of {}", st.name);
        let f = Font::new(13);
        let w = ui.c.text_width(f, &text);
        label(ui, f, x0 + SIZE.0 - 42.0 - w, y0 + 16.0, false, lit, &text);
    }
    let close = at(SIZE.0 - 22.0, 10.0, 10.0, 10.0);
    let hov = ui.hit(close.outset(3.0), Action::CloseWin(Win::Jam), "Close Lemon Jam (Alt+J); the jam stays here for the next time");
    icons::draw(ui.c, Icon::Close, close.outset(1.0), if hov { t.tx(0xffffff) } else { t.glyph });

    sounds(ui, s, x0, y0);
    key_and_time(ui, s, x0, y0);
    chords(ui, s, x0, y0);
    keyboard(ui, s, x0, y0);
    transport(ui, s, x0, y0);
    layers(ui, s, x0, y0);
    let help = "Shift louder  \u{b7}  ` chords  \u{b7}  \\ drone  \u{b7}  Space play  \u{b7}  Enter record  \u{b7}  Up/Down octave  \u{b7}  Left/Right sound  \u{b7}  Tab layer  \u{b7}  Esc stop";
    let f = Font::new(12);
    clipped(ui, f, x0 + 302.0, y0 + 649.0, 646.0, t.text_dim, help);
}

/// The left side: the instruments (families, instruments, presets and the layer's sound) or the styles.
fn sounds(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let j = &s.jam;
    card(ui, at(8.0, 36.0, 280.0, 620.0));
    pill(ui, at(14.0, 42.0, 132.0, 24.0), JamAct::Tab(false), "Instruments", "Instruments: pick what the keys play, and how it sounds", !j.styles);
    pill(ui, at(150.0, 42.0, 132.0, 24.0), JamAct::Tab(true), "Styles", "Styles: set the jam up like a band, a composer or a genre: its instruments, tempo, key and scale", j.styles);
    if j.styles {
        styles(ui, s, x0, y0);
    } else {
        instruments(ui, s, x0, y0);
    }
}

fn instruments(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let t = ui.t;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let j = &s.jam;
    let ses = &j.session;
    let cur = ses.layer();
    let n = ses.current + 1;
    for (k, g) in Group::ALL.iter().enumerate() {
        let (col, row) = (k % 4, k / 4);
        let r = at(14.0 + col as f32 * 68.0, 72.0 + row as f32 * 26.0, 64.0, 22.0);
        pill(ui, r, JamAct::Group(k as u8), jw::group_short(*g), format!("{}: {}", g.name(), jw::group_hint(*g)), j.group == *g);
    }
    ui.c.fill_rect(at(14.0, 155.0, 268.0, 1.0), t.s(0x1a1d1f));
    let shown = j.shown_instrument();
    for (k, (name, presets)) in jw::instruments_of(j.group).iter().enumerate() {
        let r = at(14.0, 161.0 + k as f32 * 22.0, 127.0, 21.0);
        let playing = *name == cur.preset().instrument;
        let hint = if playing {
            format!("{name}: layer {n} plays it. Its {} preset{} are on the right", presets.len(), plural(presets.len()))
        } else {
            format!("{name}: {} preset{}. Click to play it on layer {n}", presets.len(), plural(presets.len()))
        };
        row_button(ui, r, JamAct::Instrument(presets[0] as u16), name, hint, *name == shown, playing);
    }
    for (k, &p) in jw::presets_of(shown).iter().enumerate() {
        let pr = catalog::preset(p);
        let r = at(144.0, 161.0 + k as f32 * 22.0, 138.0, 21.0);
        let hint = format!("{} \u{2013} {}: {}. Click to play it on layer {n} (Left and Right step through the presets)", pr.instrument, pr.name, pr.hint);
        row_button(ui, r, JamAct::Preset(p as u16), pr.name, hint, p == cur.preset, false);
    }
    caption(ui, x0 + 16.0, y0 + 543.0, &format!("LAYER {n}'S SOUND"));
    let tr = at(14.0, 553.0, 268.0, 22.0);
    if j.strummed() {
        let tu = music::tuning(cur.tuning);
        let hint = format!("Tuning: {}. The chords (the number row's, and every key's with chords on) are played on these strings. Click to pick another tuning", tu.name);
        combo(ui, tr, JamAct::Menu(Menu::Tuning), &format!("Tuning: {}", tu.name), hint, true);
    } else {
        combo(ui, tr, JamAct::Menu(Menu::Tuning), "Tuning", "Tuning: for guitars, ukulele, mandolin and banjo, whose chords are strummed across their strings", false);
    }
    let m = |sl: Slider| sl.value(s);
    let sliders = [
        (Slider::Tone, "Tone", "Tone: darker to the left, brighter to the right of the preset's sound. Drag to change, the middle is the preset's", 14.0, 581.0),
        (Slider::Space, "Space", "Space: less or more room (reverb) than the preset has. Drag to change, the middle is the preset's", 150.0, 581.0),
        (Slider::Echo, "Echo", "Echo: less or more echo (delay, in time with the tempo) than the preset has. Drag to change", 14.0, 609.0),
        (Slider::Drive, "Drive", "Drive: cleaner or dirtier than the preset: from clean to crunch to fuzz. Drag to change", 150.0, 609.0),
    ];
    for (sl, name, hint, x, y) in sliders {
        let v = m(sl);
        slider(ui, at(x, y, 132.0, 22.0), sl, hint, name, &around(v), v, true);
    }
}

fn styles(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let t = ui.t;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let chosen = s.jam.session.style;
    let style_hint = |st: &Style| {
        let scale = music::scale(st.scale);
        format!(
            "{}: {}. {} BPM, {} {}. Click to set the jam up this way: its band becomes your layers",
            st.name,
            st.tip,
            st.tempo,
            music::NOTE_NAMES[usize::from(st.root % 12)],
            scale.name
        )
    };
    let mut y = 78.0;
    for (kind, title) in [(Kind::Artist, "ARTISTS AND COMPOSERS"), (Kind::Genre, "GENRES")] {
        caption(ui, x0 + 16.0, y0 + y, title);
        y += 10.0;
        let list: Vec<(usize, &Style)> = STYLES.iter().enumerate().filter(|(_, st)| st.kind == kind).collect();
        for (k, (i, st)) in list.iter().enumerate() {
            let r = at(14.0 + (k % 2) as f32 * 135.0, y + (k / 2) as f32 * 25.0, 131.0, 22.0);
            row_button(ui, r, JamAct::Style(*i as u8), st.name, style_hint(st), chosen == Some(st.id), false);
        }
        y += list.len().div_ceil(2) as f32 * 25.0 + 16.0;
    }
    let note = "Styles set up instruments, tempo, key and scale for a general feel of the music. They are not made or approved by the artists named.";
    let f = Font::new(12);
    let lines = super::wrap(ui.c, f, note, 262.0);
    let top = 652.0 - lines.len() as f32 * 16.0;
    for (k, l) in lines.iter().enumerate() {
        ui.c.text(f, x0 + 16.0, y0 + top + k as f32 * 16.0, t.text_dim, l);
    }
}

/// The key, the scale, the octave, the tempo and the metronome, the loop's length, and the jam's feel.
fn key_and_time(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let t = ui.t;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let ses = &s.jam.session;
    card(ui, at(296.0, 36.0, 656.0, 88.0));
    caption(ui, x0 + 306.0, y0 + 52.0, "KEY");
    for r in 0..12u8 {
        let name = music::NOTE_NAMES[usize::from(r)];
        let hint = format!("Key of {name}: the scale starts on {name}, the home row's first key (A) plays it (the mouse wheel steps the key)");
        pill(ui, at(336.0 + f32::from(r) * 29.0, 41.0, 27.0, 22.0), JamAct::Root(r), name, hint, ses.root == r);
    }
    caption(ui, x0 + 698.0, y0 + 52.0, "SCALE");
    let hint = format!("Scale: {} \u{2013} {}. The keys play only its notes, so nothing is out of key. Click to pick another", ses.scale.name, ses.scale.hint);
    combo(ui, at(740.0, 41.0, 204.0, 22.0), JamAct::Menu(Menu::Scale), ses.scale.name, hint, true);

    let layer = ses.layer();
    let drums = layer.preset().is_drums();
    caption(ui, x0 + 306.0, y0 + 80.0, "OCTAVE");
    if drums {
        let why = "Drums have no octave: each key plays a drum or a cymbal";
        button(ui, at(354.0, 69.0, 22.0, 22.0), JamAct::Octave(-1), why, Face::Text("\u{2212}"), false, false);
        button(ui, at(408.0, 69.0, 22.0, 22.0), JamAct::Octave(1), why, Face::Text("+"), false, false);
        fit(ui, Font::new(13), at(378.0, 69.0, 28.0, 22.0), t.text_dim, "\u{2013}");
    } else {
        button(ui, at(354.0, 69.0, 22.0, 22.0), JamAct::Octave(-1), "One octave lower for this layer (Down arrow)", Face::Text("\u{2212}"), false, layer.octave > 1);
        button(ui, at(408.0, 69.0, 22.0, 22.0), JamAct::Octave(1), "One octave higher for this layer (Up arrow)", Face::Text("+"), false, layer.octave < 8);
        fit(ui, Font::new(14), at(378.0, 69.0, 28.0, 22.0), t.text, &layer.octave.to_string());
    }
    caption(ui, x0 + 442.0, y0 + 80.0, "TEMPO");
    button(ui, at(484.0, 69.0, 22.0, 22.0), JamAct::Tempo(-1), "Slower: 1 BPM less (Shift: 5)", Face::Text("\u{2212}"), false, ses.tempo > 20.0);
    let tb = at(508.0, 69.0, 72.0, 22.0);
    let hov = ui.hit(tb, Action::Jam(JamAct::TempoBox), format!("The jam's tempo: {} BPM. Turn the mouse wheel over it to change it (Shift: 5 at a time)", ses.tempo));
    kit::value_box(ui.c, t, tb, &format!("{} BPM", ses.tempo), Font::new(13), kit::State::hover(hov));
    button(ui, at(582.0, 69.0, 22.0, 22.0), JamAct::Tempo(1), "Faster: 1 BPM more (Shift: 5)", Face::Text("+"), false, ses.tempo < 300.0);
    let metro = if ses.metronome { "Metronome on: a click on every beat. Click to turn it off" } else { "Metronome off. Click to hear a click on every beat while you play" };
    button(ui, at(614.0, 69.0, 30.0, 22.0), JamAct::Metronome, metro, Face::Icon(Icon::Metronome), ses.metronome, true);
    let hint = format!("Metronome level: {}. Drag to change", percent(ses.click));
    slider(ui, at(648.0, 69.0, 100.0, 22.0), Slider::Click, hint, "Click", &percent(ses.click), ses.click, true);
    caption(ui, x0 + 758.0, y0 + 80.0, "LOOP");
    button(ui, at(792.0, 69.0, 22.0, 22.0), JamAct::Bars(-1), "A bar shorter loop (notes past its end go; Undo brings them back)", Face::Text("\u{2212}"), false, ses.bars > 1);
    let bars = format!("{} bar{}", ses.bars, plural(ses.bars as usize));
    let br = at(816.0, 69.0, 62.0, 22.0);
    ui.hit(br, Action::Jam(JamAct::Bars(0)), format!("The loop is {bars} of 4 beats long; recording goes round it (the mouse wheel changes it)"));
    fit(ui, Font::new(13), br, t.text, &bars);
    button(ui, at(880.0, 69.0, 22.0, 22.0), JamAct::Bars(1), "A bar longer loop (up to 16 bars)", Face::Text("+"), false, ses.bars < 16);

    let hint = format!("Human touch: {}. A little timing, loudness and tuning wobble in what you record and play, as real hands play; 0% is machine-exact. Drag to change", percent(ses.human));
    slider(ui, at(306.0, 97.0, 150.0, 22.0), Slider::Human, hint, "Human touch", &percent(ses.human), ses.human, true);
    let sw = ses.swing * 2.0;
    let hint = format!("Swing: {}. Every other 1/8 or 1/16 note you record moves late, for a shuffle or a groove. Drag to change", percent(ses.swing));
    slider(ui, at(462.0, 97.0, 120.0, 22.0), Slider::Swing, hint, "Swing", &percent(ses.swing), sw, true);
    let breath = if ses.breath {
        "Breath on: wind instruments (flutes, saxophones, brass, harmonica...) breathe in before each phrase you record. Click to turn it off"
    } else {
        "Breath off: wind instruments play without breathing in. Click to turn it on"
    };
    button(ui, at(588.0, 97.0, 84.0, 22.0), JamAct::Breath, breath, Face::Text("Breath"), ses.breath, true);
    caption(ui, x0 + 682.0, y0 + 108.0, "SNAP");
    let hint = if ses.snap == lemon_jam::session::Snap::Off {
        "Snap off: recorded notes stay exactly where you played them. Click to change".to_string()
    } else {
        format!("Snap: recorded notes move to the nearest {} note, so they land in time. Click to change", ses.snap.name())
    };
    combo(ui, at(714.0, 97.0, 92.0, 22.0), JamAct::Menu(Menu::Snap), ses.snap.name(), hint, true);
    caption(ui, x0 + 814.0, y0 + 108.0, "REPEAT");
    let roll = layer.roll;
    let hint = if roll == 0 {
        "Repeat off: a held key plays once. Click to make held keys repeat, for drum rolls and tremolo".to_string()
    } else {
        format!("Repeat: a held key plays {roll} times a beat on this layer, for drum rolls and tremolo. Click to change")
    };
    combo(ui, at(856.0, 97.0, 88.0, 22.0), JamAct::Menu(Menu::Repeat), &jw::repeat_text(roll), hint, true);
}

/// The current layer's chords: on every key or the number row only, which chords, how they play, and its drone.
fn chords(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let ses = &s.jam.session;
    let l = ses.layer();
    let p = l.preset();
    card(ui, at(296.0, 130.0, 656.0, 34.0));
    caption(ui, x0 + 306.0, y0 + 147.0, "CHORDS");
    let can = l.plays_chords();
    let keys = at(358.0, 136.0, 152.0, 22.0);
    let hint = if !can {
        jw::no_chords(p)
    } else if l.chord_keys {
        "Chords on every key: on. Each letter key plays a chord of the key: the home row from the key's own chord (A), the row above \
         an octave up, the row below an octave down. Click (or press `) to play single notes again"
            .to_string()
    } else {
        "Chords on every key: off, so the letter keys play single notes and the number row chords. Click (or press `) to make every \
         letter key play a chord of the key, all in key so nothing clashes. Try A, G, H, F: chords 1, 5, 6, 4"
            .to_string()
    };
    button(ui, keys, JamAct::ChordKeys, hint, Face::Text("Chords on every key"), can && l.chord_keys, can);
    caption(ui, x0 + 520.0, y0 + 147.0, "TYPE");
    let hint = if can { format!("Chords: {} \u{2013} {}. Click to pick another kind", l.chord.name(), l.chord.hint()) } else { jw::no_chords(p) };
    combo(ui, at(552.0, 136.0, 108.0, 22.0), JamAct::Menu(Menu::Chord), if can { l.chord.name() } else { "\u{2013}" }, hint, can);
    caption(ui, x0 + 670.0, y0 + 147.0, "PLAY");
    let hint = if can { format!("How chords play: {} \u{2013} {}. Click to pick another way", l.play.name(), l.play.hint()) } else { jw::no_chords(p) };
    combo(ui, at(702.0, 136.0, 124.0, 22.0), JamAct::Menu(Menu::Play), if can { l.play.name() } else { "\u{2013}" }, hint, can);
    let root = music::NOTE_NAMES[usize::from(ses.root % 12)];
    let drone = l.can_drone();
    let droning = ses.droning(ses.current);
    let hint = if !drone {
        jw::no_drone(p)
    } else if droning {
        format!("Drone on: a low {root}, the key's root, sounds under what you play. Click (or press \\) to stop it; Esc silences it until your next key")
    } else if l.drone {
        format!("Drone on: a low {root}, the key's root, starts with your first key and sounds under what you play. Click (or press \\) to turn it off")
    } else {
        format!("Drone: a low {root}, the key's root, that goes on under what you play, as with bagpipes or an Indian tanpura. Each layer has its own. Click (or press \\) to start it")
    };
    button(ui, at(836.0, 136.0, 108.0, 22.0), JamAct::Drone, hint, Face::Text("Drone"), drone && l.drone, drone);
}

/// How a layer's chords are played, as the keyboard's rows say it.
fn played(p: ChordPlay) -> &'static str {
    match p {
        ChordPlay::Together => "all at once",
        ChordPlay::Strum => "strummed (play a chord again quickly to strum back up)",
        ChordPlay::Arp8 => "as arpeggios in eighth notes",
        ChordPlay::Arp16 => "as arpeggios in sixteenth notes",
    }
}

/// The keyboard as the current layer plays it now: each key with its letter and what it plays.
fn keyboard(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let t = ui.t;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let ses = &s.jam.session;
    card(ui, at(296.0, 170.0, 656.0, 212.0));
    let i = ses.current.min(ses.layers.len() - 1);
    let preset = ses.layer().preset();
    let drums = preset.is_drums();
    let held: Vec<(Row, usize)> = ses.held_keys().collect();
    let lit = lit(ui);
    let offsets = [0.0, 23.0, 34.0, 57.0];
    let names: [(&str, String); 4] = if drums {
        [
            ("Percussion", "1 to =: more percussion (timbales, agogos, shakers, whistles...)".to_string()),
            ("More drums", "Q to ]: more drums and cymbals".to_string()),
            ("Main kit", "A to ': the kit's main pieces: kick, snare, hi-hats, toms and cymbals. Rest your fingers here".to_string()),
            ("Hand drums", "Z to /: hand drums and percussion (congas, bongos, claves, triangle...)".to_string()),
        ]
    } else {
        let layer = ses.layer();
        let kind = layer.chord.name().to_lowercase();
        let chords = match preset.chords {
            catalog::Chords::Root => "1 to =: the root of each of the scale's chords, an octave up (an instrument that plays one note at a time)".to_string(),
            _ => format!("1 to =: the scale's chords ({kind}), {}", played(layer.play)),
        };
        if ses.chordal(i, Row::Home) {
            [
                ("Chords", chords),
                ("Chords up", format!("Q to ]: the scale's chords ({kind}) an octave higher")),
                ("Home chords", format!("A to ': a chord ({kind}) on every note of the scale, from the key's own chord. Try A, G, H, F")),
                ("Chords low", format!("Z to /: the scale's chords ({kind}) an octave lower")),
            ]
        } else {
            [
                ("Chords", chords),
                ("Octave up", "Q to ]: the scale an octave higher".to_string()),
                ("Home row", "A to ': the scale from its root. Rest your fingers here and play with both hands".to_string()),
                ("Octave down", "Z to /: the scale an octave lower".to_string()),
            ]
        }
    };
    let steps = ses.scale.steps.len().max(1);
    for (ri, &row) in ROWS.iter().enumerate() {
        let y = 176.0 + ri as f32 * 51.0;
        let chordal = !drums && ses.chordal(i, row);
        for k in 0..music::row_len(row) {
            let r = at(306.0 + offsets[ri] + k as f32 * 46.0, y, 42.0, 46.0);
            let cap = jw::key_cap(row, k as u8);
            let keys = ses.keys_of(i, row, k);
            if keys.is_empty() {
                ui.hit(r, Action::Jam(JamAct::Info), format!("{cap}: nothing to play on this key for the {}", preset.instrument.to_lowercase()));
                ui.c.stroke_rrect(r.inset(0.5), 6.0, 1.0, t.s(0x34383b));
                label(ui, Font::new(11), r.x + 5.0, r.y + 9.0, false, t.text_dim.with_alpha(110), cap);
                continue;
            }
            let name = ses.label(i, row, k);
            let on = held.contains(&(row, k));
            // The key's own note, or its own chord.
            let tonic = !drums && if chordal { k % steps == 0 } else { row != Row::Number && keys[0] % 12 == ses.root % 12 };
            let hint = if drums {
                format!("{name} \u{2013} press {cap} to play it (Shift: louder)")
            } else if chordal {
                let notes: Vec<String> = keys.iter().map(|&k| music::key_name(k)).collect();
                let own = if tonic { ", the key's own chord" } else { "" };
                format!("{name} chord ({}){own} \u{2013} press {cap} to play it (Shift: louder)", notes.join(" "))
            } else if row == Row::Number {
                format!("{name}, the root of the scale's {} chord \u{2013} press {cap} to play it (Shift: louder)", ses.place(i).chord_name(k))
            } else if tonic {
                format!("{name}, the key's root \u{2013} press {cap} to play it (Shift: louder)")
            } else {
                format!("{name} \u{2013} press {cap} to play it (Shift: louder)")
            };
            let hov = ui.hit(r, Action::Jam(JamAct::Key(row, k as u8)), hint);
            let face = if on { lit } else if hov { t.s(0x3b4044) } else { t.s(0x2f3337) };
            let rim = if tonic && !on { lit.with_alpha(170) } else { t.s(0x141618) };
            lk::outlined(ui.c, r, 6.0, rim, face);
            let (ink, dim) = if on { (t.pill_text, t.pill_text.with_alpha(170)) } else { (t.text, t.text_dim) };
            label(ui, Font::new(11), r.x + 5.0, r.y + 9.0, false, dim, cap);
            key_name(ui, Rect::new(r.x + 3.0, r.y + 18.0, r.w - 6.0, 25.0), ink, &name);
        }
        let cr = at(884.0, y, 64.0, 46.0);
        let (name, hint) = &names[ri];
        ui.hit(cr, Action::Jam(JamAct::Info), hint.clone());
        label(ui, Font::new(11), cr.x, cr.cy(), false, t.text_dim, name);
    }
}

/// What a key plays, as large as fits its face: one line, else two (a drum's name), else shortened.
fn key_name(ui: &mut Ui, r: Rect, ink: Color, name: &str) {
    for size in [14, 11] {
        let f = Font::new(size);
        if ui.c.text_width(f, name) <= r.w {
            return fit(ui, f, r, ink, name);
        }
    }
    fn short(w: &str) -> &str {
        match w {
            "Tambourine" => "Tamb.",
            "Suspended" => "Susp.",
            w => w,
        }
    }
    let words: Vec<&str> = name.split(' ').map(short).collect();
    for size in [10, 9] {
        let f = Font::new(size);
        // The split whose longer line is shortest.
        let best = (1..words.len())
            .map(|k| (words[..k].join(" "), words[k..].join(" ")))
            .map(|(a, b)| {
                let w = ui.c.text_width(f, &a).max(ui.c.text_width(f, &b));
                (w, a, b)
            })
            .min_by(|x, y| x.0.total_cmp(&y.0));
        match best {
            Some((w, a, b)) if w <= r.w || size == 9 => {
                let h = (r.h / 2.0).floor();
                fit(ui, f, Rect::new(r.x, r.y, r.w, h), ink, &a);
                fit(ui, f, Rect::new(r.x, r.y + h, r.w, h), ink, &b);
                return;
            }
            None if ui.c.text_width(f, &words.join(" ")) <= r.w || size == 9 => return fit(ui, f, r, ink, &words.join(" ")),
            _ => {}
        }
    }
}

/// Play, Record, Undo, Clear, the loop's position and Add to song.
fn transport(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let t = ui.t;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let j = &s.jam;
    let ses = &j.session;
    let n = ses.current + 1;
    let (playing, rec, counting) = (j.playing(), j.recording(), j.counting());
    let (play_hint, play_face) = if playing { ("Stop the loop (Space)", Face::Both(Icon::Stop, "Stop")) } else { ("Play the loop from its start, with every layer (Space)", Face::Both(Icon::Play, "Play")) };
    button(ui, at(296.0, 388.0, 96.0, 34.0), JamAct::Play, play_hint, play_face, playing && !rec, true);
    // Record: red while it records.
    let rr = at(396.0, 388.0, 110.0, 34.0);
    let hint = if rec {
        "Stop recording (Enter); what you played stays".to_string()
    } else if playing {
        format!("Record into layer {n} from now, as the loop plays (Enter)")
    } else {
        format!("Record layer {n}: a bar of count-in clicks, then the loop plays and keeps what you play (Enter)")
    };
    let a = Action::Jam(JamAct::Record);
    let hov = ui.hit(rr, a.clone(), hint);
    let down = ui.down(rr, &a);
    let red = Color::rgb(0xe5484d);
    if rec {
        lk::outlined(ui.c, rr.inset(1.0), lk::r_btn(t).max(4.0), red.shade(-0.3), if hov { red.shade(0.08) } else { red });
    } else {
        kit::button(ui.c, t, rr, kit::State::new(hov, down, false));
    }
    let text = if counting { "Count-in" } else if rec { "Recording" } else { "Record" };
    let ink = if rec { Color::rgb(0xffffff) } else if hov { t.tx(0xffffff) } else { t.text };
    let f = Font::new(13);
    let w = ui.c.text_width(f, text) + 18.0;
    let x = (rr.cx() - w / 2.0).round();
    ui.c.fill_rrect(Rect::new(x + 1.0, rr.cy() - 5.0, 10.0, 10.0), 5.0, if rec { Color::rgb(0xffffff) } else { red });
    label(ui, f, x + 18.0, rr.cy(), false, ink, text);
    let layer = ses.layer();
    let undo = !layer.undo.is_empty();
    button(ui, at(510.0, 388.0, 72.0, 34.0), JamAct::Undo, if undo { "Take back the last recording on this layer (Backspace)" } else { "Nothing to take back on this layer yet" }, Face::Both(Icon::Undo, "Undo"), false, undo);
    let has = !layer.notes.is_empty();
    let clear = if has { format!("Clear layer {n}'s notes (Undo brings them back)") } else { format!("Layer {n} has no notes to clear") };
    button(ui, at(586.0, 388.0, 72.0, 34.0), JamAct::Clear, clear, Face::Both(Icon::Delete, "Clear"), false, has);
    // The loop: its bars and beats, where it is, and the level.
    let lr = at(664.0, 390.0, 144.0, 30.0);
    let loop_ticks = f64::from(ses.loop_ticks());
    let pos = j.position();
    let place = match pos {
        Some(p) if p < 0.0 => {
            let beats_left = (-p / f64::from(lemon_jam::jam::PPQ)).ceil() as i64;
            format!("counting in, {beats_left} to go")
        }
        Some(p) => {
            let beat = (p / f64::from(lemon_jam::jam::PPQ)) as i64;
            format!("now bar {}, beat {}", beat / 4 + 1, beat % 4 + 1)
        }
        None => "stopped".to_string(),
    };
    ui.hit(lr, Action::Jam(JamAct::Info), format!("The loop: {} bar{} of 4 beats at {} BPM, {place}. Space plays it", ses.bars, plural(ses.bars as usize), ses.tempo));
    lk::outlined(ui.c, lr, 6.0, t.s(0x0e1011), t.s(0x15181a));
    let inner = lr.inset(3.0);
    let beats = ses.bars * 4;
    for b in 0..=beats {
        let x = (inner.x + inner.w * b as f32 / beats as f32).round();
        let (h, col) = if b % 4 == 0 { (inner.h, t.text_dim.with_alpha(120)) } else { (inner.h * 0.35, t.text_dim.with_alpha(60)) };
        ui.c.fill_rect(Rect::new(x, inner.bottom() - h, 1.0, h), col);
    }
    let lit = lit(ui);
    match pos {
        Some(p) if p < 0.0 => {
            let beats_left = (-p / f64::from(lemon_jam::jam::PPQ)).ceil() as i64;
            fit(ui, Font::new(15), inner, red, &beats_left.to_string());
        }
        Some(p) => {
            let x = inner.x + inner.w * (p / loop_ticks).clamp(0.0, 1.0) as f32;
            ui.c.fill_rect(Rect::new(inner.x, inner.y, x - inner.x, inner.h), lit.with_alpha(40));
            ui.c.fill_rect(Rect::new(x.round(), inner.y - 1.0, 2.0, inner.h + 2.0), if rec { red } else { lit });
        }
        None => {}
    }
    let level = j.level.sqrt().min(1.0);
    if level > 0.0 {
        ui.c.fill_rect(Rect::new(inner.x, lr.bottom() - 2.0, inner.w * level, 1.0), lit.with_alpha(200));
    }
    let can = !ses.song_layers().is_empty();
    let hint = if can {
        "Add your layers to the song at the song position: each gets a channel of its own played by Lemon Jam, and one new pattern on the playlist holds their notes. Ctrl+Z takes it back"
    } else {
        "Record something first: Add to song puts the layers you recorded (and hear) on the playlist"
    };
    button(ui, at(814.0, 388.0, 138.0, 34.0), JamAct::AddToSong, hint, Face::Both(Icon::Playlist, "Add to song"), can, can);
}

/// The layers: which one the keys play, what each recorded, and their mute, solo, level and remove buttons.
fn layers(ui: &mut Ui, s: &State, x0: f32, y0: f32) {
    let t = ui.t;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x0 + x, y0 + y, w, h);
    let j = &s.jam;
    let ses = &j.session;
    card(ui, at(296.0, 430.0, 656.0, 206.0));
    caption(ui, x0 + 306.0, y0 + 443.0, "LAYERS");
    let count = ses.layers.len();
    let max = lemon_jam::jam::MAX_LAYERS;
    label(ui, Font::new(12), x0 + 356.0, y0 + 443.0, false, t.text_dim, &format!("{count} of {max}  \u{b7}  the keys play the lit one (Tab moves to the next)"));
    let add = if count < max {
        format!("Add a layer: another instrument to play over the loop (up to {max}). It starts with this layer's sound; pick another on the left")
    } else {
        format!("A jam has at most {max} layers")
    };
    button(ui, at(852.0, 433.0, 92.0, 21.0), JamAct::AddLayer, add, Face::Both(Icon::Plus, "Add layer"), false, count < max);
    let lit = lit(ui);
    let loop_ticks = ses.loop_ticks().max(1) as f32;
    let pos = j.position().filter(|p| *p >= 0.0);
    for (i, l) in ses.layers.iter().enumerate() {
        let y = 458.0 + i as f32 * 22.0;
        let cur = i == ses.current;
        let heard = ses.heard(i);
        let p = l.preset();
        let k = i as u8;
        let notes = l.played();
        let sel = at(300.0, y, 458.0, 21.0);
        let hint = if cur {
            format!("Layer {}: {} \u{2013} {}, {notes} note{}. The keys play it", i + 1, p.instrument, p.name, plural(notes))
        } else {
            format!("Layer {}: {} \u{2013} {}, {notes} note{}. Click to play it with the keys (Tab)", i + 1, p.instrument, p.name, plural(notes))
        };
        let hov = ui.hit(sel, Action::Jam(JamAct::Layer(k)), hint);
        if cur {
            lk::outlined(ui.c, sel, 5.0, lit.with_alpha(150), t.s(0x1a1d1f));
        } else if hov {
            ui.c.fill_rrect(sel, 5.0, t.s(0x303437));
        }
        let chip = Rect::new(sel.x + 4.0, sel.y + 2.0, 18.0, 17.0);
        ui.c.fill_rrect(chip, 4.0, if cur { lit } else { t.s(0x3a3f43) });
        fit(ui, Font::new(12), chip, if cur { t.pill_text } else { t.text }, &(i + 1).to_string());
        let ink = if !heard { t.text_dim.with_alpha(130) } else if cur { t.tx(0xffffff) } else { t.text };
        clipped(ui, Font::new(13), sel.x + 28.0, sel.cy(), 226.0, ink, &format!("{} \u{2013} {}", p.instrument, p.name));
        // What it recorded, round the loop.
        let lane = Rect::new(x0 + 560.0, y0 + y + 3.0, 194.0, 15.0);
        ui.c.fill_rrect(lane, 3.0, t.s(0x15181a));
        let (lo, hi) = l.notes.iter().filter(|n| n.key != lemon_jam::dsp::BREATH_KEY).fold((127u8, 0u8), |(lo, hi), n| (lo.min(n.key), hi.max(n.key)));
        let span = f32::from(hi.saturating_sub(lo).max(1));
        let ncol = if heard { lit.with_alpha(220) } else { t.text_dim.with_alpha(110) };
        for n in &l.notes {
            let x = lane.x + lane.w * n.start as f32 / loop_ticks;
            let w = (lane.w * n.len as f32 / loop_ticks).max(1.5).min(lane.right() - x);
            if n.key == lemon_jam::dsp::BREATH_KEY {
                ui.c.fill_rect(Rect::new(x, lane.bottom() - 2.0, w, 1.0), t.text_dim.with_alpha(120));
                continue;
            }
            let ny = lane.bottom() - 3.0 - (lane.h - 5.0) * f32::from(n.key - lo.min(n.key)) / span;
            ui.c.fill_rect(Rect::new(x, ny.round(), w, 2.0), ncol);
        }
        if let Some(p) = pos {
            let x = lane.x + lane.w * (p as f32 / loop_ticks).clamp(0.0, 1.0);
            ui.c.fill_rect(Rect::new(x.round(), lane.y, 1.0, lane.h), t.tx(0xffffff).with_alpha(160));
        }
        let mute = if l.mute { format!("Layer {} is muted. Click to hear it again", i + 1) } else { format!("Mute layer {}: silence it (a muted layer stays out of Add to song)", i + 1) };
        button(ui, at(764.0, y + 1.0, 24.0, 19.0), JamAct::Mute(k), mute, Face::Text("M"), l.mute, true);
        let solo = if l.solo { format!("Layer {} is soloed. Click to hear every layer again", i + 1) } else { format!("Solo layer {}: hear only the soloed layers", i + 1) };
        button(ui, at(792.0, y + 1.0, 24.0, 19.0), JamAct::Solo(k), solo, Face::Text("S"), l.solo, true);
        let v = Slider::Volume(k).value(s);
        let db = jw::db_text(l.volume);
        slider(ui, at(820.0, y + 1.0, 100.0, 19.0), Slider::Volume(k), format!("Layer {}'s level: {db}. Drag to change", i + 1), "Level", &db, v, true);
        let remove = if count > 1 { format!("Remove layer {} and its notes", i + 1) } else { "A jam keeps at least one layer".to_string() };
        button(ui, at(924.0, y + 1.0, 20.0, 19.0), JamAct::Remove(k), remove, Face::Icon(Icon::Close), false, count > 1);
    }
}
