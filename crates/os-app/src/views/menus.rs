// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 thacer13
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Menu bar contents and the dropdown.
//!
//! Structure, sizes and colours follow the captured menus (spec: ui/menus.md). Product names and
//! cloud / shop entries are not reproduced; entries with no behaviour yet are greyed out: dim, never
//! highlighted, and they only answer "not available yet".
// spec: ui/menus.md, ui/main-window.md §3

use os_ui::{Font, Rect};

use crate::app::{Action, State, Ui, Win};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Item,
    /// Section header row (not clickable).
    Head,
    Sep,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    None,
    Check(bool),
    Radio(bool),
}

/// What a menu entry does. `App::menu_item` and the menus' own logic (what works, what is ticked, which ▸ entries open
/// a submenu) read it, never the label, so a label can change alone (the naming pass renamed most of them).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MenuCmd {
    /// Nothing yet (greyed out), a heading or separator, or an entry dispatched by its place (FILE's first entries,
    /// About: `FILE_NEW`, ...).
    None,
    SaveToNewFolder,
    SaveAsTemplate,
    DeleteUnused,
    ExportZip,
    RestoreBackup,
    Undo,
    Redo,
    MorePlugins,
    Sampler,
    AudioClip,
    AutomationClip,
    Layer,
    /// ADD's display modes of the plugin menus.
    View(crate::plugin_db::MenuView),
    PluginPalette,
    ClipPalette,
    Rescan,
    /// ADD > Pattern: a new empty pattern.
    NewPattern,
    Pattern(crate::patterns::Cmd),
    /// VIEW's window entries: toggle the window.
    Window(Win),
    CloseAll(crate::app::CloseAll),
    IntoWorkspace,
    /// VIEW > Align all channel editors.
    AlignEditors,
    /// TOOLS > Save MIDI clipboard to browser.
    SaveMidiClip,
    /// HELP's entries that open a page in the web browser (`crate::help_links`).
    Web(&'static str),
    /// The menu bar's ways into the browser.
    Jump(crate::browser::Jump),
    /// A settings tab.
    Settings(usize),
    Midi(crate::midi_cfg::Switch),
    Typing,
    Metronome,
    Record(crate::record::Opt),
    StepEdit,
    Autoscroll,
    Groups,
    Multilink,
    ClearLog,
    /// TOOLS > Retro audio capture: Enabled, and Open capture in audio editor.
    AudioLog,
    DumpAudioLog,
    /// The last tweaked parameters' entries.
    Params(crate::params::MenuEntry),
    StopSound,
    /// The pattern selector's Input a number...: the value box for the pattern's number.
    InputPattern,
    CancelRecording,
    SelectUnused,
    PurgeClips,
    ResetEmptyTracks,
    RemoveTeslas,
    /// TOOLS > Comp selected takes (`crate::timing`).
    CompTakes,
    /// A ▸ entry with a submenu built (`sub_items`).
    Sub(Sub),
}

/// The submenus the dropdown builds (`sub_items`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sub {
    Templates,
    /// FILE > Open recent (`crate::recent::items`).
    OpenRecent,
    Import,
    Effect,
    Toolbars,
    Arrange,
    Background,
    OneClick,
    DumpLog,
    AudioLog,
    ClipsAll,
    ClipsSel,
    Editors,
    Declick,
    /// TOOLS > Vocal timing's Fit and Match (`crate::timing`).
    Fit,
    Match,
}

#[derive(Clone, Copy)]
pub struct Item {
    pub kind: Kind,
    pub label: &'static str,
    pub cmd: MenuCmd,
    pub shortcut: &'static str,
    /// Implemented in this build.
    pub works: bool,
    pub mark: Mark,
    /// Opens a submenu (drawn with an arrow); `submenu` gives the ones built so far, the others are greyed out.
    pub sub: bool,
}

const fn it(label: &'static str, shortcut: &'static str) -> Item {
    Item { kind: Kind::Item, label, cmd: MenuCmd::None, shortcut, works: false, mark: Mark::None, sub: false }
}
const fn head(label: &'static str) -> Item {
    Item { kind: Kind::Head, label, cmd: MenuCmd::None, shortcut: "", works: false, mark: Mark::None, sub: false }
}
const SEP: Item = Item { kind: Kind::Sep, label: "", cmd: MenuCmd::None, shortcut: "", works: false, mark: Mark::None, sub: false };

impl Item {
    const fn cmd(self, cmd: MenuCmd) -> Item {
        Item { cmd, ..self }
    }
    const fn on(self) -> Item {
        Item { works: true, ..self }
    }
    const fn sub(self) -> Item {
        Item { sub: true, ..self }
    }
    const fn tick(self) -> Item {
        Item { mark: Mark::Check(false), ..self }
    }
    const fn radio(self, on: bool) -> Item {
        Item { mark: Mark::Radio(on), ..self }
    }
}

/// One dropdown: its title, column widths and the items of each column.
pub struct Menu {
    pub title: &'static str,
    pub cols: &'static [(f32, &'static [Item])],
}

// Flat item indices (columns in order) used by the app; `tests::indices` checks them.
pub const FILE_NEW: usize = 0;
pub const FILE_OPEN: usize = 2;
pub const FILE_SAVE: usize = 5;
pub const FILE_SAVE_AS: usize = 6;
pub const FILE_SAVE_VERSION: usize = 7;
/// FILE > Export audio (Ctrl+R; the toolbar's render button) and Export MP3 (Shift+Ctrl+R): the Export form (spec:
/// audio/export.md §2).
pub const FILE_EXPORT: usize = 13;
pub const FILE_EXPORT_MP3: usize = 14;
/// FILE > Export MIDI... (Shift+Ctrl+M; spec: ui/midi-files.md §10.1).
pub const FILE_EXPORT_MIDI: usize = 15;
/// FILE > Open recent ▸: every recent project, the ten newest with their Alt keys (`crate::recent::items`).
pub const OPEN_RECENT_LABEL: &str = "Open recent";
/// FILE > Export zipped project...: the project and its samples in one .zip (`crate::zipped`).
pub const EXPORT_ZIP_LABEL: &str = "Export zipped project...";
pub const FILE_EXIT: usize = 20;
/// OPTIONS > Theme settings (flat index: header counts).
#[cfg(test)]
pub const OPT_THEME: usize = 5;
/// OPTIONS > Metronome (spec: ui/metronome.md §1).
pub const METRONOME_LABEL: &str = "Metronome";
/// OPTIONS > the record options (spec: ui/recording.md §3).
pub const PRECOUNT_LABEL: &str = "Count-in";
pub const WAIT_LABEL: &str = "Start on input";
pub const BLEND_LABEL: &str = "Blend recorded notes";
pub const LOOP_LABEL: &str = "Loop record";

/// OPTIONS > Auto scrolling (spec: ui/auto-scrolling.md §1).
pub const AUTOSCROLL_LABEL: &str = "Auto scrolling";
/// OPTIONS > Enable groups (spec: ui/enable-groups.md §1).
pub const GROUPS_LABEL: &str = "Grouped clips move together";
/// OPTIONS > Step edit (spec: ui/step-edit.md).
pub const STEP_EDIT_LABEL: &str = "Step edit";
/// OPTIONS ▸ Switches: Multilink to controllers (spec: ui/remote-control.md §4).
pub const MULTILINK_LABEL: &str = "Multi MIDI learn";
/// VIEW > Into workspace: windows partly outside the workspace move fully back in (`App::move_into_workspace`). A plain
/// entry after "Arrange windows" (spec: ui/settings-choices.md "Advanced: Don't limit
/// windows to screen (2026-10-16)").
pub const INTO_WORKSPACE_LABEL: &str = "Into workspace";
pub const ALIGN_LABEL: &str = "Align all channel editors";
/// Index of the OPTIONS menu.
pub const OPTIONS_MENU: usize = 5;
/// OPTIONS > Project info (the toolbar's info button).
pub const OPT_INFO: usize = 9;
/// HELP > About (the toolbar logo).
pub const HELP_MENU: usize = 7;
pub const HELP_ABOUT: usize = 6;
/// Index of the ADD and TOOLS menus.
pub const ADD_MENU: usize = 2;
pub const TOOLS_MENU: usize = 6;
/// `MenuItem(PATTERNS, PATTERN_PICK + n)` selects pattern `n` (the pattern list column).
pub const PATTERNS: usize = 3;
pub const PATTERN_PICK: usize = 1000;
/// `MenuItem(0, RECENT_PICK + n)` opens recent project `n` (FILE's Recent projects rows, `crate::recent`);
/// `MenuSub(0, RECENT_MORE)` opens their More ▸.
pub const RECENT_PICK: usize = 1000;
pub const RECENT_MORE: usize = RECENT_PICK + crate::recent::KEEP;
pub const VIEW: usize = 4;
pub const EDIT_MENU: usize = 1;

const FILE: &[Item] = &[
    it("New", "").on(),
    it("New from template", "").sub().cmd(MenuCmd::Sub(Sub::Templates)),
    it("Open...", "Ctrl+O").on(),
    it(OPEN_RECENT_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::OpenRecent)),
    SEP,
    it("Save", "Ctrl+S").on(),
    it("Save as...", "Shift+Ctrl+S").on(),
    it("Save new version", "Ctrl+N").on(),
    it("Save to new project folder...", "").on().cmd(MenuCmd::SaveToNewFolder),
    it("Save as template...", "").on().cmd(MenuCmd::SaveAsTemplate),
    it(DELETE_UNUSED_LABEL, "").on().cmd(MenuCmd::DeleteUnused),
    SEP,
    it("Import", "").sub().cmd(MenuCmd::Sub(Sub::Import)),
    it("Export audio...", "Ctrl+R").on(),
    it("Export MP3...", "Shift+Ctrl+R").on(),
    it("Export MIDI...", "Shift+Ctrl+M").on(),
    it(EXPORT_ZIP_LABEL, "").on().cmd(MenuCmd::ExportZip),
    SEP,
    it("Restore backup...", "").on().cmd(MenuCmd::RestoreBackup),
    SEP,
    it("Exit", "").on(),
];

/// The project's undo history (spec: ui/settings-choices.md "Undo history: the four checks (2026-10-16)"): the first
/// entry names what Ctrl+Z does next, Redo (Ctrl+Alt+Z) is there with Alternate undo mode on and a history to act on
/// (`label_now`, `in_menu`).
const EDIT: &[Item] = &[it("Undo", "Ctrl+Z").cmd(MenuCmd::Undo), it("Redo", "Ctrl+Alt+Z").cmd(MenuCmd::Redo)];

const ADD_PLUGINS: &[Item] = &[
    it("More plugins...", "").on().cmd(MenuCmd::MorePlugins),
    SEP,
    head("Channel"),
    it("Sampler", "").on().cmd(MenuCmd::Sampler),
    head("Misc"),
    it("Audio clip", "").on().cmd(MenuCmd::AudioClip),
    it("Automation clip", "").on().cmd(MenuCmd::AutomationClip),
    it("Layer", "").on().cmd(MenuCmd::Layer),
    SEP,
    // The plugin menus' display mode (spec: ui/plugin-menu.md §2-3; `mark_of` puts the dot).
    it("Categories", "").radio(true).on().cmd(MenuCmd::View(crate::plugin_db::MenuView::Categories)),
    it("Simple", "").radio(false).on().cmd(MenuCmd::View(crate::plugin_db::MenuView::Simple)),
    it("By vendor", "").radio(false).on().cmd(MenuCmd::View(crate::plugin_db::MenuView::Vendor)),
];
const ADD_OTHER: &[Item] = &[
    head("Other"),
    it("Effect", "").sub().cmd(MenuCmd::Sub(Sub::Effect)),
    it("Plugin palette", "F8").on().cmd(MenuCmd::PluginPalette),
    it("Browse plugin library", "").cmd(MenuCmd::Jump(crate::browser::Jump::PluginDb)),
    it("Browse all installed plugins", "").cmd(MenuCmd::Jump(crate::browser::Jump::Installed)),
    it("Browse presets", "").cmd(MenuCmd::Jump(crate::browser::Jump::Presets)),
    SEP,
    it("Rescan plugins (fast)", "").on().cmd(MenuCmd::Rescan),
    it("Manage plugins", "").cmd(MenuCmd::Settings(crate::views::settings::PLUGINS)),
    SEP,
    it("Automation for the most recent parameter", "").cmd(MenuCmd::Params(crate::params::MenuEntry::Automation)),
    SEP,
    it("Pattern", "").on().cmd(MenuCmd::NewPattern),
];

/// The pattern list column is built from the project; this is its placeholder (never drawn).
const PAT_LIST: &[Item] = &[];
const PAT_CMDS: &[Item] = &[
    it(crate::typein::INPUT_LABEL, "").on().cmd(MenuCmd::InputPattern),
    it("New empty pattern...", "Shift+F4").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::FindFirst)),
    it("Next empty pattern...", "F4").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::FindNext)),
    it("Next empty pattern (unnamed)", "Ctrl+F4").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::FindNextNoName)),
    SEP,
    it("Select in arranger", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::SelectInPlaylist)),
    it("Rename and colour...", "F2").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::Rename)),
    it("Change color...", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::ChangeColor)),
    it("Random color", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::RandomColor)),
    it("Open in project browser", "Shift+Ctrl+P").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::OpenInBrowser)),
    it("Set time signature...", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::TimeSignature)),
    it("Transpose...", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::Transpose)),
    SEP,
    it("Insert one", "Shift+Ctrl+Ins").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::InsertOne)),
    it("Clone", "Shift+Ctrl+C").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::Clone)),
    it("Delete", "Shift+Ctrl+Del").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::Delete)),
    SEP,
    it("Move up", "Shift+Ctrl+Up").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::MoveUp)),
    it("Move down", "Shift+Ctrl+Down").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::MoveDown)),
    SEP,
    it("Split by instrument", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::SplitByChannel)),
    // Spec: ui/pattern-render.md.
    it("Render to audio clip", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::QuickRender)),
    it("Render as audio clip...", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::RenderAsClip)),
    it("Render and replace...", "").on().cmd(MenuCmd::Pattern(crate::patterns::Cmd::RenderReplace)),
];

const VIEW_ITEMS: &[Item] = &[
    // The Arranger, the Instrument rack and the Browser are always there: they are not listed to be shown or hidden.
    head("Windows"),
    it("Piano roll", "F7").on().tick().cmd(MenuCmd::Window(Win::PianoRoll)),
    it("Mixer", "F9").on().tick().cmd(MenuCmd::Window(Win::Mixer)),
    it("Clip palette", "Ctrl+F8").on().cmd(MenuCmd::ClipPalette),
    it("Plugin palette", "F8").on().cmd(MenuCmd::PluginPalette),
    it("Tap tempo", "Ctrl+F5").tick().cmd(MenuCmd::Window(Win::Tapper)),
    it("Touch controller", "Alt+F7").tick().cmd(MenuCmd::Window(Win::Touch)),
    it("Lemon Jam", "Alt+J").tick().cmd(MenuCmd::Window(Win::Jam)),
    it("Script output", ""),
    it("Toolbars", "").sub().cmd(MenuCmd::Sub(Sub::Toolbars)),
    it("Plugin performance monitor", "").cmd(MenuCmd::Window(Win::Perf)),
    head("Layout"),
    it("Close all windows", "F12").on().cmd(MenuCmd::CloseAll(crate::app::CloseAll::All)),
    it("Close all plugin windows", "Alt+F12").on().cmd(MenuCmd::CloseAll(crate::app::CloseAll::Plugins)),
    it("Close all unfocused windows", "Ctrl+F12").on().cmd(MenuCmd::CloseAll(crate::app::CloseAll::Unfocused)),
    it(ALIGN_LABEL, "Shift+F12").on().cmd(MenuCmd::AlignEditors),
    it("Arrange windows", "").sub().cmd(MenuCmd::Sub(Sub::Arrange)),
    it(INTO_WORKSPACE_LABEL, "").on().cmd(MenuCmd::IntoWorkspace),
    it("Background", "").sub().cmd(MenuCmd::Sub(Sub::Background)),
    head("Browser"),
    it("Undo history", "").cmd(MenuCmd::Jump(crate::browser::Jump::Section("History"))),
    it("Patterns", "").cmd(MenuCmd::Jump(crate::browser::Jump::Section("Patterns"))),
    it("Instruments in use", "").cmd(MenuCmd::Jump(crate::browser::Jump::Section("Generators"))),
    it("Effects in use", "").cmd(MenuCmd::Jump(crate::browser::Jump::Section("Effects"))),
    it("Remote control", "").cmd(MenuCmd::Jump(crate::browser::Jump::Section("Remote control"))),
    it("Plugin library", "Shift+F8").cmd(MenuCmd::Jump(crate::browser::Jump::PluginDb)),
];

const OPTIONS: &[Item] = &[
    head("System"),
    it("MIDI settings", "F10").cmd(MenuCmd::Settings(crate::views::settings::MIDI)),
    it("Audio settings", "").cmd(MenuCmd::Settings(crate::views::settings::AUDIO)),
    it("General settings", "").cmd(MenuCmd::Settings(crate::views::settings::GENERAL)),
    it("File settings", "").cmd(MenuCmd::Settings(crate::views::settings::FILE)),
    it("Theme settings", "").cmd(MenuCmd::Settings(crate::views::settings::THEME)),
    it("Manage plugins", "").cmd(MenuCmd::Settings(crate::views::settings::PLUGINS)),
    head("Project"),
    it("Project general settings", "").cmd(MenuCmd::Settings(crate::views::settings::PROJECT)),
    it("Project info", "F11").cmd(MenuCmd::Settings(crate::views::settings::INFO)),
    head("Info"),
    it("Debugging log", "").cmd(MenuCmd::Settings(crate::views::settings::DEBUG)),
    head("MIDI"),
    it("Enable MIDI remote control", "").on().tick().cmd(MenuCmd::Midi(crate::midi_cfg::Switch::Remote)),
    it("Enable MIDI output", "").on().tick().cmd(MenuCmd::Midi(crate::midi_cfg::Switch::Output)),
    it("Enable MIDI master sync", "").on().tick().cmd(MenuCmd::Midi(crate::midi_cfg::Switch::MasterSync)),
    head("Switches"),
    it("Computer MIDI keyboard", "Ctrl+T").on().tick().cmd(MenuCmd::Typing),
    it(METRONOME_LABEL, "Ctrl+M").on().tick().cmd(MenuCmd::Metronome),
    it(PRECOUNT_LABEL, "Ctrl+P").on().tick().cmd(MenuCmd::Record(crate::record::Opt::Precount)),
    it(WAIT_LABEL, "Ctrl+I").on().tick().cmd(MenuCmd::Record(crate::record::Opt::Wait)),
    it(BLEND_LABEL, "Ctrl+B").on().tick().cmd(MenuCmd::Record(crate::record::Opt::Blend)),
    it(STEP_EDIT_LABEL, "Ctrl+E").on().tick().cmd(MenuCmd::StepEdit),
    it(LOOP_LABEL, "").on().tick().cmd(MenuCmd::Record(crate::record::Opt::Loop)),
    it(AUTOSCROLL_LABEL, "").on().tick().cmd(MenuCmd::Autoscroll),
    it(GROUPS_LABEL, "Shift+Alt+G").on().tick().cmd(MenuCmd::Groups),
    it(MULTILINK_LABEL, "Ctrl+J").on().tick().cmd(MenuCmd::Multilink),
];

const TOOLS_A: &[Item] = &[
    it("Browser find...", "Ctrl+F").cmd(MenuCmd::Jump(crate::browser::Jump::Find)),
    it(ONE_CLICK_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::OneClick)),
    it("Chord progression tool...", ""),
    it("Control builder", ""),
    head("Clipboard"),
    it("Save audio clipboard to browser", ""),
    it(SAVE_MIDI_CLIP_LABEL, "").on().cmd(MenuCmd::SaveMidiClip),
    head("MIDI capture"),
    it(DUMP_LOG_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::DumpLog)),
    it(CLEAR_LOG_LABEL, "").on().cmd(MenuCmd::ClearLog),
    head(LOGGER_HEAD),
    it(LOGGER_ON_LABEL, "").on().tick().cmd(MenuCmd::AudioLog),
    it(LOGGER_SETTINGS_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::AudioLog)),
    it(LOGGER_DUMP_LABEL, "").on().cmd(MenuCmd::DumpAudioLog),
    head("Recent parameters"),
    it("Most recent", "").sub().cmd(MenuCmd::Params(crate::params::MenuEntry::Last)),
    it("Second most recent", "").sub().cmd(MenuCmd::Params(crate::params::MenuEntry::NextToLast)),
    head("Vocal timing"),
    it(FIT_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::Fit)),
    it(MATCH_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::Match)),
    it(COMP_LABEL, "").on().cmd(MenuCmd::CompTakes),
];
const TOOLS_B: &[Item] = &[
    head("Project clean-up"),
    it("Stop sound", "Ctrl+H").on().cmd(MenuCmd::StopSound),
    it("Cancel recording", "").on().cmd(MenuCmd::CancelRecording),
    SEP,
    it("Set up for live performance", ""),
    it("Set up for MIDI export", ""),
    it("Select unused instruments", "").on().cmd(MenuCmd::SelectUnused),
    it("Remove unused audio clips", "").on().cmd(MenuCmd::PurgeClips),
    it("Switch auto-bypass for all plugins", ""),
    it(CLIPS_ALL_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::ClipsAll)),
    it(CLIPS_SEL_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::ClipsSel)),
    it("Lock all tracks to their clips", ""),
    it("Unlock all tracks from their clips", ""),
    it("Reset empty tracks", "").on().cmd(MenuCmd::ResetEmptyTracks),
    it(REMOVE_TESLAS_LABEL, "").on().cmd(MenuCmd::RemoveTeslas),
    it(DELETE_UNUSED_LABEL, "").on().cmd(MenuCmd::DeleteUnused),
    it(EDITORS_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::Editors)),
    it("Set keyboard focus of all plugins to", "").sub(),
    it(DECLICK_LABEL, "").sub().cmd(MenuCmd::Sub(Sub::Declick)),
];

const HELP: &[Item] = &[
    it("Help index", "").on().cmd(MenuCmd::Web(crate::help_links::HELP_INDEX_URL)),
    it("Tutorials", "").sub(),
    head("Support"),
    it("Diagnostics", ""),
    it("What's new", "").on().cmd(MenuCmd::Web(crate::help_links::WHATS_NEW_URL)),
    SEP,
    it("About...", "").on(),
];

pub const MENUS: &[Menu] = &[
    Menu { title: "FILE", cols: &[(216.0, FILE)] },
    Menu { title: "EDIT", cols: &[(121.0, EDIT)] },
    Menu { title: "ADD", cols: &[(176.0, ADD_PLUGINS), (239.0, ADD_OTHER)] },
    Menu { title: "PATTERNS", cols: &[(80.0, PAT_LIST), (243.0, PAT_CMDS)] },
    Menu { title: "VIEW", cols: &[(244.0, VIEW_ITEMS)] },
    Menu { title: "OPTIONS", cols: &[(217.0, OPTIONS)] },
    Menu { title: "TOOLS", cols: &[(212.0, TOOLS_A), (247.0, TOOLS_B)] },
    Menu { title: "HELP", cols: &[(207.0, HELP)] },
];

/// Flat item `i` of `menu` (columns in order; the pattern list column has no items).
pub fn item_at(menu: usize, i: usize) -> Option<&'static Item> {
    MENUS.get(menu)?.cols.iter().flat_map(|(_, items)| items.iter()).nth(i)
}

/// Menu bar font: Cuprum 18 px condensed (spec §3).
pub const BAR_FONT: Font = Font::condensed(18, 6);

/// Menu bar item layout: (x0, x1, average character width of the font). Left edges are the measured word
/// starts. The words are as wide as the font makes them; where a text engine sets them wider than the slots
/// were measured for, all eight are condensed one step further so that no word runs into the next.
pub fn bar_layout(c: &mut os_ui::Canvas) -> [(f32, f32, f32); 8] {
    const X: [f32; 8] = [8.0, 35.0, 61.0, 88.0, 143.0, 176.0, 226.0, 266.0];
    const END: f32 = 300.0;
    let mut out = [(0.0, 0.0, 6.0); 8];
    for width in [BAR_FONT.width, 5, 4] {
        let f = Font::condensed(BAR_FONT.size, width);
        let mut fits = true;
        for (i, m) in MENUS.iter().enumerate() {
            let x1 = X[i] + c.text_width(f, m.title);
            fits &= x1 + 4.0 <= X.get(i + 1).copied().unwrap_or(END);
            out[i] = (X[i], x1, f32::from(width));
        }
        if fits {
            break;
        }
    }
    out
}


/// Whether an entry does something in this build: its static flag, or one of the label-dispatched commands
/// `App::menu_item` handles (settings tabs, pattern commands, window toggles, plugin picker, undo, the ways into the
/// browser), or a ▸ entry whose submenu is built.
pub fn works(menu: usize, item: &Item) -> bool {
    item.works
        || opens_sub(menu, item)
        || match item.cmd {
            MenuCmd::Settings(_) | MenuCmd::Pattern(_) | MenuCmd::Window(_) | MenuCmd::PluginPalette | MenuCmd::ClipPalette | MenuCmd::Undo | MenuCmd::Redo | MenuCmd::Params(_) => true,
            MenuCmd::Jump(j) => j.available(),
            _ => false,
        }
}

/// An entry's text now: FILE's first item names the Default template, "New (<name>)" (spec: ui/settings-choices.md
/// "Miscellaneous: seven more checks, Default template and Startup project").
pub fn label_of(menu: usize, item: &Item) -> std::borrow::Cow<'static, str> {
    match (menu, item.label) {
        (0, "New") => format!("New ({})", crate::templates::name()).into(),
        (_, l) => l.into(),
    }
}

/// The key shown beside `item`: the browser's and the pickers' follow General ▸ Input ▸ Manage shortcuts
/// (`crate::shortcuts::menu_key`).
pub fn shortcut_now(item: &Item) -> &'static str {
    crate::shortcuts::menu_key(item.label, item.shortcut)
}

/// `label_of` for the project as it is now: EDIT's entries name the step they act on, "Undo step seq edit" (spec:
/// ui/settings-choices.md "Undo history: the four checks (2026-10-16)").
pub fn label_now(s: &State, menu: usize, item: &Item) -> std::borrow::Cow<'static, str> {
    match (menu, item.label) {
        (EDIT_MENU, "Undo") => crate::history::edit_label(s, false).into(),
        (EDIT_MENU, "Redo") => crate::history::edit_label(s, true).into(),
        (TOOLS_MENU, LOGGER_HEAD) => format!("{LOGGER_HEAD} (memory used: {}MB)", crate::audio_log::memory_mb()).into(),
        _ => label_of(menu, item),
    }
}

/// Whether an entry is in its menu now: EDIT's Redo only with Alternate undo mode on and a history to act on (spec:
/// ui/menus.md "EDIT": only Undo while the history is empty).
pub fn in_menu(s: &State, menu: usize, item: &Item) -> bool {
    !(menu == EDIT_MENU && item.label == "Redo") || crate::history::redo_shown(s)
}

/// Whether an entry can be chosen now: it works (`works`), EDIT's have a step to act on, the project file rows
/// that need a saved project have one (`needs_file`), and Save MIDI clipboard to browser has notes to save.
pub fn active(s: &State, menu: usize, item: &Item) -> bool {
    works(menu, item)
        && (menu != EDIT_MENU || crate::history::edit_enabled(s, item.label == "Redo"))
        && (s.path.is_some() || !needs_file(menu, item.label))
        && (!matches!(item.cmd, MenuCmd::SaveMidiClip) || !s.piano.clipboard.is_empty())
}

/// TOOLS ▸ Save MIDI clipboard to browser (`App::save_midi_clipboard`).
pub const SAVE_MIDI_CLIP_LABEL: &str = "Save MIDI clipboard to browser";

/// FILE / TOOLS ▸ Delete unused files and save project.
pub const DELETE_UNUSED_LABEL: &str = "Clean up and save";

/// The rows greyed out for a project that was never saved (spec: ui/menu-submenus.md §1): Save to new project
/// folder..., Delete unused files and save project, and Revert to last backup (Lemon Studio rule: a project never
/// saved has no backups of its own; "untitled" ones may be any other's).
pub fn needs_file(menu: usize, label: &str) -> bool {
    match menu {
        0 => matches!(label, "Save to new project folder..." | DELETE_UNUSED_LABEL | "Restore backup..."),
        TOOLS_MENU => label == DELETE_UNUSED_LABEL,
        _ => false,
    }
}

fn item_action(menu: usize, i: usize, item: &Item) -> Action {
    if let MenuCmd::Window(w) = item.cmd {
        return Action::ToggleWin(w);
    }
    if opens_sub(menu, item) {
        return Action::MenuSub(menu, i);
    }
    Action::MenuItem(menu, i)
}

/// A ▸ entry whose submenu the dropdown opens (`submenu`). Last tweaked ▸ and Next to last tweaked ▸ open theirs at the
/// mouse from `App::menu_item` instead (`MenuCmd::Params`).
fn opens_sub(_menu: usize, item: &Item) -> bool {
    item.sub && sub_items(item.cmd).is_some()
}

/// TOOLS > Switch all plugin editors to ▸ and Change declicking for selected channels to ▸, also in the channel rack's
/// options menu (spec: ui/channel-rack.md §17).
pub const ONE_CLICK_LABEL: &str = "Quick record";
/// TOOLS > Macros: every Tesla in the mixer goes, after a question (FL: Remove all Edison instances; spec:
/// plugins/tesla/README.md "Recording into Tesla from Lemon Studio").
pub const REMOVE_TESLAS_LABEL: &str = "Remove all audio editor instances";
pub const DUMP_LOG_LABEL: &str = "Capture MIDI into pattern";
pub const CLEAR_LOG_LABEL: &str = "Clear log";
/// TOOLS > Retro audio capture (spec: ui/audio-logger.md); its header shows the memory the capture takes.
pub const LOGGER_HEAD: &str = "Retro audio capture";
pub const LOGGER_ON_LABEL: &str = "Enabled";
pub const LOGGER_SETTINGS_LABEL: &str = "Settings";
pub const LOGGER_DUMP_LABEL: &str = "Open capture in audio editor";
pub const EDITORS_LABEL: &str = "Set all plugin windows to";
pub const DECLICK_LABEL: &str = "Change click removal of selected channels to";
/// TOOLS > Switch all / selected audio clip channels to ▸, also in the channel rack's options menu (spec:
/// ui/channel-switches.md §1).
pub const CLIPS_ALL_LABEL: &str = "Set all audio clip channels to";
pub const CLIPS_SEL_LABEL: &str = "Switch selected audio clip channels to";
/// TOOLS > Vocal timing on the selected audio clips (`crate::timing`).
pub const FIT_LABEL: &str = "Fit selected clips to tempo";
pub const MATCH_LABEL: &str = "Match selected clips to track";
pub const COMP_LABEL: &str = "Comp selected takes";

/// What a dropdown entry does, shown beside it while the mouse is over it and in the hint bar (`views::menu_tip`).
/// Found by what the entry does (`Item::cmd`), so a label can change alone; the entries with nothing to do yet by
/// their label.
pub fn tip(menu: usize, item: &Item) -> &'static str {
    use crate::params::MenuEntry;
    if menu != TOOLS_MENU {
        return "";
    }
    match item.cmd {
        MenuCmd::Jump(crate::browser::Jump::Find) => "Searches the browser's folders for a file by its name",
        MenuCmd::Sub(Sub::OneClick) => "Records from an audio input straight into a new audio clip at the song position, or into the audio editor",
        MenuCmd::SaveMidiClip => "Saves the notes copied in the piano roll as a MIDI file the browser lists",
        MenuCmd::Sub(Sub::DumpLog) => "Puts what was played on MIDI in the last few minutes into the selected pattern, recording or not",
        MenuCmd::ClearLog => "Forgets everything the MIDI capture has kept",
        MenuCmd::AudioLog => "Keeps the last few minutes of what plays, so a moment that was not recorded can still be kept",
        MenuCmd::Sub(Sub::AudioLog) => "How many minutes of what plays the capture keeps",
        MenuCmd::DumpAudioLog => "Opens what the capture kept in the audio editor on the master track",
        MenuCmd::Params(MenuEntry::Last) => "The last control moved: link it to a controller or automate it",
        MenuCmd::Params(MenuEntry::NextToLast) => "The control moved before the last one: link it to a controller or automate it",
        MenuCmd::Sub(Sub::Fit) => crate::timing::FIT_TIP,
        MenuCmd::Sub(Sub::Match) => crate::timing::MATCH_TIP,
        MenuCmd::CompTakes => crate::timing::COMP_TIP,
        MenuCmd::StopSound => "Silences everything now: hanging notes, long tails, plugins stuck on",
        MenuCmd::InputPattern => "Type the number of the pattern to select",
        MenuCmd::CancelRecording => "Stops recording and throws away what this take recorded",
        MenuCmd::SelectUnused => "Selects the instruments that no pattern or clip plays",
        MenuCmd::PurgeClips => "Deletes the audio clip channels that no clip in the arranger uses",
        MenuCmd::Sub(Sub::ClipsAll) => "Sets how every audio clip channel stretches its audio to the tempo",
        MenuCmd::Sub(Sub::ClipsSel) => "Sets how the selected audio clip channels stretch their audio to the tempo",
        MenuCmd::ResetEmptyTracks => "Gives the tracks without clips their default name, colour and size back",
        MenuCmd::RemoveTeslas => "Removes every audio editor from the mixer",
        MenuCmd::DeleteUnused => "Deletes the files in the project's folder that it no longer uses, then saves",
        MenuCmd::Sub(Sub::Editors) => "Shows every plugin's editor inside its plugin window, or in a window of its own",
        MenuCmd::Sub(Sub::Declick) => "How the selected channels fade their sounds in and out so that they do not click",
        _ => match item.label {
            "Chord progression tool..." => "Writes chord progressions into the piano roll (not available yet)",
            "Control builder" => "Builds a panel of your own controls (not available yet)",
            "Save audio clipboard to browser" => "Saves audio copied to the clipboard as a file the browser lists (not available yet)",
            "Set up for live performance" => "Sets the arranger up for playing clips live (not available yet)",
            "Set up for MIDI export" => "Readies the project to export cleanly as MIDI (not available yet)",
            "Switch auto-bypass for all plugins" => "Lets every plugin rest while it is silent, to save processing (not available yet)",
            "Lock all tracks to their clips" => "Ties each track to the source its clips play (not available yet)",
            "Unlock all tracks from their clips" => "Frees the tracks from their sources (not available yet)",
            "Set keyboard focus of all plugins to" => "Whether typing goes to the plugins' editors or to Lemon Studio (not available yet)",
            _ => "",
        },
    }
}

/// A dropdown row's hint: its tip (`tip`), else what the entry does, else its label. Found by what the entry does, as
/// `tip` is; the entries dispatched by their place (`MenuCmd::None`) by their label.
pub fn row_hint(menu: usize, item: &Item) -> &'static str {
    use crate::app::CloseAll;
    use crate::browser::Jump;
    use crate::params::MenuEntry;
    use crate::patterns::Cmd as P;
    use crate::plugin_db::MenuView;
    use crate::record::Opt;
    use crate::views::settings as tab;
    let about = tip(menu, item);
    if !about.is_empty() {
        return about;
    }
    match item.cmd {
        MenuCmd::None => match item.label {
            "New" => "Start a new project from the default template",
            "Open..." => "Open a project file",
            "Save" => "Save the project",
            "Save as..." => "Save the project under another name",
            "Save new version" => "Save the project as its next numbered version",
            "Export audio..." => "Render the project to audio files",
            "Export MP3..." => "Render the project to an MP3 file",
            "Export MIDI..." => "Save the project's notes as a MIDI file",
            "Exit" => "Exit Lemon Studio",
            "About..." => "Show the version and the licence",
            label => label,
        },
        // FILE.
        MenuCmd::Sub(Sub::Templates) => "Start a new project from a template",
        MenuCmd::Sub(Sub::OpenRecent) => "Open one of your recent projects",
        MenuCmd::SaveToNewFolder => "Save the project into a new folder of its own",
        MenuCmd::SaveAsTemplate => "Save a copy of the project as a template",
        MenuCmd::DeleteUnused => "Delete the files in the project's folder it no longer uses, then save",
        MenuCmd::Sub(Sub::Import) => "Import a MIDI file",
        MenuCmd::ExportZip => "Save the project and its samples in one .zip file",
        MenuCmd::RestoreBackup => "Open the newest backup of this project",
        // EDIT.
        MenuCmd::Undo => "Undo the last change",
        MenuCmd::Redo => "Redo the change just undone",
        // ADD.
        MenuCmd::MorePlugins => "Pick a plugin to add as a new channel",
        MenuCmd::Sampler => "Add a Lemon Sampler channel to the Instrument rack",
        MenuCmd::AudioClip => "Add an audio clip channel to the Instrument rack",
        MenuCmd::AutomationClip => "Add an automation clip channel to the Instrument rack",
        MenuCmd::Layer => "Add a layer channel that holds the selected channels",
        MenuCmd::View(MenuView::Categories) => "The plugin menus list plugins by category",
        MenuCmd::View(MenuView::Simple) => "The plugin menus list plugins in one plain list",
        MenuCmd::View(MenuView::Vendor) => "The plugin menus list plugins by vendor",
        MenuCmd::Sub(Sub::Effect) => "Add an effect to the selected mixer track's first empty slot",
        MenuCmd::PluginPalette => "Open the Plugin palette",
        MenuCmd::Jump(Jump::PluginDb) => "Show the plugin library in the browser",
        MenuCmd::Jump(Jump::Installed) => "Show all installed plugins in the browser",
        MenuCmd::Jump(Jump::Presets) => "Show the plugin presets in the browser",
        MenuCmd::Rescan => "Look for plugins that are new or have changed",
        MenuCmd::Params(MenuEntry::Automation) => "Make an automation clip for the last control moved",
        MenuCmd::NewPattern => "Make a new empty pattern",
        // PATTERNS.
        MenuCmd::InputPattern => "Type the number of the pattern to select",
        MenuCmd::Pattern(P::FindFirst) => "Go to the first empty pattern and name it",
        MenuCmd::Pattern(P::FindNext) => "Go to the next empty pattern and name it",
        MenuCmd::Pattern(P::FindNextNoName) => "Go to the next empty pattern without naming it",
        MenuCmd::Pattern(P::SelectInPlaylist) => "Select this pattern's clips in the Arranger",
        MenuCmd::Pattern(P::Rename) => "Rename the pattern and set its colour",
        MenuCmd::Pattern(P::ChangeColor) => "Choose the pattern's colour",
        MenuCmd::Pattern(P::RandomColor) => "Give the pattern a random colour",
        MenuCmd::Pattern(P::OpenInBrowser) => "Show the patterns in the browser",
        MenuCmd::Pattern(P::TimeSignature) => "Set the pattern's time signature",
        MenuCmd::Pattern(P::Transpose) => "Move the pattern's notes up or down by semitones",
        MenuCmd::Pattern(P::InsertOne) => "Insert an empty pattern here, moving the later ones up",
        MenuCmd::Pattern(P::Clone) => "Copy the pattern to the next number",
        MenuCmd::Pattern(P::Delete) => "Delete the pattern",
        MenuCmd::Pattern(P::MoveUp) => "Swap the pattern with the one before it",
        MenuCmd::Pattern(P::MoveDown) => "Swap the pattern with the one after it",
        MenuCmd::Pattern(P::SplitByChannel) => "Make one pattern per instrument with notes",
        MenuCmd::Pattern(P::QuickRender) => "Render the pattern to a new audio clip",
        MenuCmd::Pattern(P::RenderAsClip) => "Choose the settings, then render the pattern to a new audio clip",
        MenuCmd::Pattern(P::RenderReplace) => "Render the pattern to a clip over its clips and mute those",
        // VIEW.
        MenuCmd::Window(Win::Playlist) => "Show or hide the Arranger",
        MenuCmd::Window(Win::PianoRoll) => "Show or hide the Piano roll",
        MenuCmd::Window(Win::ChannelRack) => "Show or hide the Instrument rack",
        MenuCmd::Window(Win::Mixer) => "Show or hide the Mixer",
        MenuCmd::Window(Win::Browser) => "Show or hide the Browser",
        MenuCmd::Window(Win::Tapper) => "Show or hide Tap tempo",
        MenuCmd::Window(Win::Touch) => "Show or hide the Touch controller",
        MenuCmd::Window(Win::Jam) => "Show or hide Lemon Jam, the easy instrument player: play instruments from the keyboard in a key, record layers and add them to the song",
        MenuCmd::Window(Win::Perf) => "Show or hide the Plugin performance monitor",
        MenuCmd::ClipPalette => "Open the Clip palette",
        MenuCmd::Sub(Sub::Toolbars) => "Choose what the toolbar shows, or edit it",
        MenuCmd::CloseAll(CloseAll::All) => "Close every window",
        MenuCmd::CloseAll(CloseAll::Plugins) => "Close the channel settings and plugin windows",
        MenuCmd::CloseAll(CloseAll::Unfocused) => "Close every window but the focused one",
        MenuCmd::AlignEditors => "Put the channel window back and cascade the plugin windows from there",
        MenuCmd::Sub(Sub::Arrange) => "Lay out the Arranger, Mixer and Piano roll windows",
        MenuCmd::IntoWorkspace => "Move windows partly outside the workspace back in",
        MenuCmd::Sub(Sub::Background) => "Set a picture behind the windows",
        MenuCmd::Jump(Jump::Section("History")) => "Show the undo history in the browser",
        MenuCmd::Jump(Jump::Section("Patterns")) => "Show the patterns in the browser",
        MenuCmd::Jump(Jump::Section("Generators")) => "Show the instruments in use in the browser",
        MenuCmd::Jump(Jump::Section("Effects")) => "Show the effects in use in the browser",
        MenuCmd::Jump(Jump::Section("Remote control")) => "Show the remote control links in the browser",
        // OPTIONS.
        MenuCmd::Settings(tab::MIDI) => "Open the MIDI settings",
        MenuCmd::Settings(tab::AUDIO) => "Open the audio settings",
        MenuCmd::Settings(tab::GENERAL) => "Open the general settings",
        MenuCmd::Settings(tab::FILE) => "Open the file settings",
        MenuCmd::Settings(tab::PLUGINS) => "Open the plugin manager",
        MenuCmd::Settings(tab::THEME) => "Open the theme settings",
        MenuCmd::Settings(tab::PROJECT) => "Open this project's settings",
        MenuCmd::Settings(tab::INFO) => "Open this project's info",
        MenuCmd::Settings(tab::DEBUG) => "Open the debugging log",
        MenuCmd::Midi(crate::midi_cfg::Switch::Remote) => "Take MIDI input (off: every input message is ignored)",
        MenuCmd::Midi(crate::midi_cfg::Switch::Output) => "Send MIDI output (off: nothing is sent)",
        MenuCmd::Midi(crate::midi_cfg::Switch::MasterSync) => "Send the MIDI master clock (off: no clock)",
        MenuCmd::Typing => "Play notes with the computer keyboard",
        MenuCmd::Metronome => "Metronome on or off",
        MenuCmd::Record(Opt::Precount) => "Count in before recording starts",
        MenuCmd::Record(Opt::Wait) => "Recording starts when input comes in",
        MenuCmd::Record(Opt::Blend) => "Keep a pattern's earlier notes when recording over them",
        MenuCmd::Record(Opt::Loop) => "Playback loops while recording (off: it runs on past the end)",
        MenuCmd::StepEdit => "While stopped, played notes are written at the song position",
        MenuCmd::Autoscroll => "Views follow the playhead while playing",
        MenuCmd::Groups => "Grouped clips select and move together",
        MenuCmd::Multilink => "Change knobs, then move a controller for each, to link them",
        // HELP.
        MenuCmd::Web(crate::help_links::HELP_INDEX_URL) => "Open the help pages in your web browser",
        MenuCmd::Web(crate::help_links::WHATS_NEW_URL) => "Open the list of recent changes in your web browser",
        _ => item.label,
    }
}

/// What the click removal modes do (`lemon_sampler::params::DECLICK`, in order).
const DECLICK_TIPS: [&str; 6] = [
    "Only the end of each sound is faded; a new note cuts the last one off",
    "A very short fade that keeps attacks punchy; a new note cuts the last one off",
    "A very short fade that keeps attacks punchy; the last note fades out under the new one",
    "A short fade for most sounds; the last note fades out under the new one",
    "Longer fades for soft and held sounds; the last note fades out under the new one",
    "The longest fades: each note fades out slowly under the next",
];

/// What the stretch methods do (`lemon_sampler::params::STRETCH`, in order).
const STRETCH_TIPS: [&str; 12] = [
    "No stretching: the audio plays faster or slower, its pitch moving with it",
    "Stretched while it plays, keeping its pitch",
    "Stretched while it plays at a higher quality, keeping its pitch",
    "Stretched once beforehand, for most material",
    "Stretched once beforehand, for a single voice or instrument",
    "Cut at its beats and the pieces stretched, for drum loops",
    "Cut at its beats and the pieces moved without stretching, for drum loops",
    "A method picked from what the audio sounds like",
    "The older stretcher, for most material",
    "The older stretcher, keeping drum hits sharp",
    "The older stretcher, for a single voice or instrument",
    "The older stretcher, for speech",
];

/// What an entry of a TOOLS submenu does (`tip`), wherever the submenu shows (the channel rack's options too).
fn sub_tip(p: &crate::playlist::PItem) -> std::borrow::Cow<'static, str> {
    use crate::playlist::Cmd;
    use crate::rack::RCmd;
    use crate::record::RecCmd;
    match &p.cmd {
        Cmd::Rack(RCmd::DetachAll(false)) => "Each plugin's editor shows inside its plugin window".into(),
        Cmd::Rack(RCmd::DetachAll(true)) => "Each plugin's editor opens in a window of its own".into(),
        Cmd::Rack(RCmd::DeclickSel(m)) => DECLICK_TIPS.get(usize::from(*m)).copied().unwrap_or("").into(),
        Cmd::Rack(RCmd::StretchClips(_, method)) => STRETCH_TIPS.get(lemon_sampler::params::stretch_index(*method) as usize).copied().unwrap_or("").into(),
        Cmd::OneClickEditor => "Records into the audio editor on the master track instead of the arranger; asks for the input".into(),
        Cmd::OneClick(..) => format!("Records from {} into a new audio clip at the song position", p.label).into(),
        Cmd::Rec(RecCmd::Dump(_)) => format!("Puts the notes played in the {} into the selected pattern", p.label.to_lowercase()).into(),
        Cmd::Rec(RecCmd::AudioLog(_)) => format!("The capture keeps the last {} of what plays", p.label).into(),
        _ => "".into(),
    }
}

/// `items` with their tips (`sub_tip`).
pub(crate) fn tipped(items: Vec<crate::playlist::PItem>) -> Vec<crate::playlist::PItem> {
    items
        .into_iter()
        .map(|p| {
            if p.tip.is_empty() && !p.head && !p.sep {
                let t = sub_tip(&p);
                p.tip(t)
            } else {
                p
            }
        })
        .collect()
}

/// What fills the submenu of ▸ entry `label` of `menu`: the app's own popup items, as the same submenu shows them
/// elsewhere (the channel rack's options menu, the plugin menus). `None` while it is not built: the entry stays greyed
/// out. The dropdown opens it to the right of the row (`App::open_menu_sub`).
pub fn sub_items(cmd: MenuCmd) -> Option<fn(&State) -> Vec<crate::playlist::PItem>> {
    let MenuCmd::Sub(sub) = cmd else { return None };
    Some(match sub {
        // spec: ui/midi-files.md §1: FL's Import holds only MIDI file...
        Sub::Import => |_| vec![crate::playlist::PItem::new("MIDI file...", crate::playlist::Cmd::MidiImport(false))],
        // spec: ui/project-templates.md
        Sub::Templates => crate::project_files::template_items,
        Sub::OpenRecent => crate::recent::items,
        // spec: ui/plugin-menu.md §1: the effects, a pick into the selected mixer track's first empty slot as from F8.
        Sub::Effect => |s| crate::plugin_menu::items(s, crate::plugin_menu::Target::Fx(None), true),
        Sub::Editors => |_| crate::rack::editor_items(),
        // spec: ui/one-click-recording.md §2
        Sub::OneClick => crate::one_click::items,
        // spec: ui/recording.md §6
        Sub::DumpLog => crate::score_log::items,
        Sub::AudioLog => crate::audio_log::items,
        Sub::Declick => crate::rack::declick_items,
        Sub::ClipsAll => |_| crate::rack::stretch_items(true),
        Sub::ClipsSel => |_| crate::rack::stretch_items(false),
        Sub::Fit => |_| crate::timing::fit_items(crate::timing::Target::Selected),
        Sub::Match => |s| crate::timing::match_items(s, crate::timing::Target::Selected, None),
        // spec: ui/toolbar-menu.md §8
        Sub::Toolbars => toolbar_items,
        // spec: ui/menu-submenus.md §2
        Sub::Arrange => crate::arrange::items,
        // spec: ui/menu-submenus.md §3
        Sub::Background => crate::wallpaper::items,
    })
}

/// The submenu of ▸ entry `label` of `menu` (`sub_items`; a test's or another view's way to it by name).
pub fn submenu(menu: usize, label: &str) -> Option<fn(&State) -> Vec<crate::playlist::PItem>> {
    MENUS.get(menu)?.cols.iter().flat_map(|(_, items)| items.iter()).find(|it| it.label == label).and_then(|it| sub_items(it.cmd))
}

/// The submenu that row `i` of `menu`'s dropdown opens: a ▸ entry's (`submenu`), or FILE's More ▸ with the older recent
/// projects.
pub fn sub_at(menu: usize, i: usize) -> Option<fn(&State) -> Vec<crate::playlist::PItem>> {
    if (menu, i) == (0, RECENT_MORE) {
        return Some(crate::recent::more_items);
    }
    item_at(menu, i).and_then(|it| sub_items(it.cmd))
}

/// A row of FILE's Recent projects section (spec: ui/recent-projects.md §2): the heading, a project with its key, More ▸.
#[derive(Debug, Clone, PartialEq)]
enum Recent {
    Head,
    Project(usize, std::path::PathBuf),
    More,
}

/// FILE's Recent projects section: nothing while the list is empty, else the heading, the ten newest, and More ▸ when
/// there are older ones.
fn recent_rows() -> Vec<Recent> {
    let list = crate::recent::list();
    if list.is_empty() {
        return Vec::new();
    }
    let mut rows = vec![Recent::Head];
    rows.extend(list.iter().take(crate::recent::SHOWN).cloned().enumerate().map(|(n, p)| Recent::Project(n, p)));
    if list.len() > crate::recent::SHOWN {
        rows.push(Recent::More);
    }
    rows
}

/// Whether FILE's Recent projects section goes before item `i` of `items`: the separator over Revert to last backup,
/// so it follows the exports as in FL.
fn recent_before(menu: usize, items: &[Item], i: usize) -> bool {
    menu == 0 && items.get(i + 1).is_some_and(|n| n.cmd == MenuCmd::RestoreBackup)
}


/// An entry's tick or radio state now: window entries follow their window (the browser its panel), the typing keyboard
/// switch its toggle, ADD's display modes the plugin menus' mode; other ticks are drawn unticked.
fn mark_of(s: &State, _menu: usize, item: &Item) -> Mark {
    let on = match (item.mark, item.cmd) {
        (Mark::Radio(_), MenuCmd::View(v)) => return Mark::Radio(s.plugdb.prefs.menu_view == v),
        (Mark::Check(_), cmd) => match cmd {
            // The browser is a panel of its own, shown by its own switch.
            MenuCmd::Window(Win::Browser) => s.show_browser,
            MenuCmd::Window(w) => s.shown(w),
            MenuCmd::Typing => s.toggles.contains(&"typing"),
            MenuCmd::Metronome => crate::metronome::on(),
            MenuCmd::Record(o) => o.on(),
            MenuCmd::Autoscroll => crate::autoscroll::on(),
            MenuCmd::Groups => crate::enable_groups::on(),
            MenuCmd::StepEdit => crate::step_edit::on(),
            MenuCmd::Multilink => s.multilink.on,
            MenuCmd::Midi(sw) => sw.on(),
            MenuCmd::AudioLog => crate::audio_log::enabled(),
            _ => false,
        },
        (mk, _) => return mk,
    };
    Mark::Check(on)
}

// ---------------------------------------------------------------------------------------------------------------
// The menus as a native menu bar shows them (macOS): the same entries and what they do, built from `MENUS` and the
// project as the dropdown is, so the two never differ (but for the ▸ entries: no native submenus yet).

/// One row of a menu in the native menu bar.
#[derive(Clone, PartialEq)]
pub struct BarRow {
    pub kind: Kind,
    pub label: String,
    /// As written in `MENUS` ("Shift+Ctrl+S").
    pub shortcut: &'static str,
    pub enabled: bool,
    pub mark: Mark,
    /// What choosing it does (`pick`): menu and flat item index (`PATTERN_PICK + n` for pattern `n`).
    pub pick: Option<(usize, usize)>,
}

/// A menu of the native menu bar: its title ("File") and rows; columns follow one another, a separator between them.
#[derive(Clone, PartialEq)]
pub struct BarMenu {
    pub title: String,
    pub rows: Vec<BarRow>,
}

/// The menu bar for the project and windows as they are now.
pub fn bar_model(s: &State) -> Vec<BarMenu> {
    MENUS
        .iter()
        .enumerate()
        .map(|(mi, m)| {
            let mut rows = Vec::new();
            let mut flat = 0usize;
            for (ci, (_, items)) in m.cols.iter().enumerate() {
                if ci > 0 && !rows.is_empty() {
                    rows.push(BarRow { kind: Kind::Sep, label: String::new(), shortcut: "", enabled: false, mark: Mark::None, pick: None });
                }
                if mi == PATTERNS && ci == 0 {
                    for n in crate::patterns::listed(s) {
                        let mark = Mark::Radio(n == s.pattern);
                        rows.push(BarRow { kind: Kind::Item, label: crate::patterns::name_of(s, n), shortcut: "", enabled: true, mark, pick: Some((mi, PATTERN_PICK + n as usize)) });
                    }
                }
                for (i, item) in items.iter().enumerate() {
                    if recent_before(mi, items, i) {
                        rows.extend(recent_rows().into_iter().map(|r| match r {
                            Recent::Head => BarRow { kind: Kind::Head, label: crate::recent::HEADING.into(), shortcut: "", enabled: false, mark: Mark::None, pick: None },
                            Recent::Project(n, p) => {
                                let pick = Some((mi, RECENT_PICK + n));
                                BarRow { kind: Kind::Item, label: crate::recent::label(&p), shortcut: crate::recent::KEYS[n], enabled: true, mark: Mark::None, pick }
                            }
                            // Native submenus are not built yet.
                            Recent::More => BarRow { kind: Kind::Item, label: crate::recent::MORE.into(), shortcut: "", enabled: false, mark: Mark::None, pick: None },
                        }));
                    }
                    if !in_menu(s, mi, item) {
                        flat += 1;
                        continue;
                    }
                    // Native submenus are not built yet: a ▸ entry the dropdown opens stays greyed out there.
                    let enabled = item.kind == Kind::Item && active(s, mi, item) && !opens_sub(mi, item);
                    let pick = enabled.then_some((mi, flat));
                    rows.push(BarRow { kind: item.kind, label: label_now(s, mi, item).into_owned(), shortcut: shortcut_now(item), enabled, mark: mark_of(s, mi, item), pick });
                    flat += 1;
                }
            }
            BarMenu { title: bar_title(m.title), rows }
        })
        .collect()
}

/// A menu's title as a native menu bar writes it: "FILE" is "File".
pub fn bar_title(title: &str) -> String {
    title.chars().enumerate().map(|(i, c)| if i == 0 { c } else { c.to_ascii_lowercase() }).collect()
}

/// What choosing the menu bar row `pick` (`BarRow::pick`) does: what the same row of the dropdown does.
pub fn pick(menu: usize, i: usize) -> Action {
    match item_at(menu, i) {
        Some(item) if i < PATTERN_PICK => item_action(menu, i, item),
        _ => Action::MenuItem(menu, i),
    }
}

// Row heights follow the display scale like FL's popup menus (spec: ui/ui-scaling.md §2).
fn row_h(m: &os_ui::kit::menu::Metrics, it: &Item) -> f32 {
    match it.kind {
        Kind::Item => m.row,
        Kind::Head => m.head,
        Kind::Sep => m.sep,
    }
}

/// Paints menu `menu`'s dropdown under its title. `k`: the canvas is at the Pop-ups scaling, a window position `x` is
/// `x / k` (see `Ui::scaled`).
pub fn paint_dropdown(ui: &mut Ui, s: &State, menu: usize, k: f32) {
    let Some(m) = MENUS.get(menu) else { return };
    let x0 = bar_layout(ui.c)[menu].0;
    let t = ui.t;
    let mt = os_ui::kit::menu::metrics(ui.c.scale);
    let (row, border) = (mt.row, mt.border);

    // Pattern list column: one row per project pattern (spec: ui/menus.md, PATTERNS).
    // spec: ui/pattern-menu.md §2: only used patterns, the column as wide as the longest name.
    let pats: Vec<(u16, String)> = if menu == PATTERNS {
        crate::patterns::listed(s).into_iter().map(|n| (n, crate::patterns::name_of(s, n))).collect()
    } else {
        Vec::new()
    };
    let list_w = pats.iter().map(|(_, n)| ui.c.text_width(Font::new(14), n) + 28.0).fold(80.0f32, f32::max).ceil();
    // FILE's Recent projects section (spec: ui/recent-projects.md §2).
    let recent = if menu == 0 { recent_rows() } else { Vec::new() };
    let recent_h: f32 = recent.iter().map(|r| if *r == Recent::Head { mt.head } else { row }).sum();
    let has_recent = |items: &[Item]| (0..items.len()).any(|i| recent_before(menu, items, i));
    // A column is FL's width, or wider when an entry needs it in this font: its label, then its shortcut or its ▸
    // (EDIT grows with the step its entries name, "Undo piano roll delete note  Ctrl+Z").
    let mut col_ws = Vec::with_capacity(m.cols.len());
    for (ci, (w, items)) in m.cols.iter().enumerate() {
        if menu == PATTERNS && ci == 0 {
            col_ws.push(list_w);
            continue;
        }
        let f = Font::new(14);
        let mut need = *w;
        for it in items.iter().filter(|it| matches!(it.kind, Kind::Item) && in_menu(s, menu, it)) {
            let key = if it.shortcut.is_empty() { 0.0 } else { ui.c.text_width(f.italic(), shortcut_now(it)) + 16.0 };
            need = need.max(20.0 + ui.c.text_width(f, &label_now(s, menu, it)) + key + if it.sub { 18.0 } else { 8.0 });
        }
        if has_recent(items) {
            for r in recent.iter().filter(|r| **r != Recent::Head) {
                let (label, key, sub) = recent_text(r);
                let key = if key.is_empty() { 0.0 } else { ui.c.text_width(f.italic(), key) + 16.0 };
                need = need.max(20.0 + ui.c.text_width(f, &label) + key + if sub { 18.0 } else { 8.0 });
            }
        }
        col_ws.push(need.ceil());
    }

    let width: f32 = col_ws.iter().sum::<f32>() + border * 2.0;
    let col_h = |items: &[Item]| items.iter().filter(|it| in_menu(s, menu, it)).map(|it| row_h(&mt, it)).sum::<f32>();
    let body_h = m
        .cols
        .iter()
        .enumerate()
        .map(|(ci, (_, items))| match (menu == PATTERNS && ci == 0, has_recent(items)) {
            (true, _) => pats.len() as f32 * row,
            (false, true) => col_h(items) + recent_h,
            (false, false) => col_h(items),
        })
        .fold(0.0, f32::max);
    // Under its title in the menu bar, wherever the toolbar's layout puts it, at Toolbars scaling (`super::band_rect`;
    // spec: ui/ui-scaling.md §1, ui/toolbar-menu.md §8).
    let (ax, ay) = match (menu == PATTERNS, s.pat_ui.menu_at) {
        (true, Some(at)) => at,
        _ => {
            let at = super::band_rect(s, Rect::new(x0 - 4.0, 78.0, 0.0, 0.0));
            (at.x, at.y)
        }
    };
    let r = Rect::new((ax / k).min(s.screen.0 / k - width).max(0.0), ay / k, width, body_h + border * 2.0);
    let away = !r.contains(ui.mouse.0, ui.mouse.1);
    // Lemon (spec: ui/lemon-design.md §9): a rounded panel, rounded row highlights.
    let lemon = super::lemon(ui);
    if lemon {
        os_ui::kit::popup(ui.c, t, r);
    } else {
        ui.c.fill_rect(r, t.menu_pop);
        ui.c.stroke_rrect(Rect::new(r.x + mt.line, r.y + mt.line, r.w - 2.0 * mt.line, r.h - 2.0 * mt.line), 0.0, border, t.menu_pop_border);
    }
    ui.hit(r, Action::Swallow, "");

    let font = Font::new(14);
    // Text sits where it does at 100 %, moved by half of what the row lost.
    let dy = (row - os_ui::kit::menu::ROW) / 2.0;
    // The ▸ entry whose submenu is open stays lit, as in the app's popups.
    let open = s.menu_sub.filter(|_| s.playlist.popup.is_some());
    let mut tip_at: Option<(Rect, &'static str)> = None;
    let mut cx = r.x + border;
    let mut flat = 0usize;
    for (ci, (_, items)) in m.cols.iter().enumerate() {
        let cw = &col_ws[ci];
        let col = Rect::new(cx, r.y + border, *cw, body_h);
        if ci > 0 {
            ui.c.fill_rect(Rect::new(cx - 1.0, col.y, 1.0, body_h), t.menu_pop_head);
        }
        let mut y = col.y;
        if menu == PATTERNS && ci == 0 {
            for (n, name) in &pats {
                let rr = Rect::new(col.x, y, col.w, row);
                let hov = ui.hit(rr, Action::MenuItem(menu, PATTERN_PICK + *n as usize), "Select pattern");
                ui.menu_row(crate::app::MENU_DROPDOWN);
                let lit = hov || (*n == s.pattern && away);
                if lit && lemon {
                    os_ui::kit::row_highlight(ui.c, t, rr);
                } else if lit {
                    ui.c.fill_rect(rr, ui.t.s(0x03080c));
                }
                let col = if *n == s.pattern { t.glyph } else { t.menu_pop_text };
                let dx = if lit { 22.0 } else { 20.0 };
                ui.c.text_clip(font, rr.x + dx, rr.y + 2.0 + dy, rr.w - dx - 4.0, col, name);
                y += row;
            }
        }
        for (i, item) in items.iter().enumerate() {
            if recent_before(menu, items, i) {
                y = paint_recent(ui, &recent, Rect::new(col.x, y, col.w, 0.0), open);
            }
            if !in_menu(s, menu, item) {
                flat += 1;
                continue;
            }
            let h = row_h(&mt, item);
            let rr = Rect::new(col.x, y, col.w, h);
            match item.kind {
                Kind::Sep => ui.c.fill_rect(Rect::new(col.x, y + mt.sep_line, col.w, mt.line), t.menu_pop_head),
                Kind::Head => head_row(ui, rr, &label_now(s, menu, item)),
                Kind::Item => {
                    let ok = active(s, menu, item);
                    // Greyed-out entries never light up; they only say they are not available yet (EDIT's without a
                    // step to act on say nothing).
                    let about = tip(menu, item);
                    if ok {
                        let hov = ui.hit(rr, item_action(menu, flat, item), row_hint(menu, item));
                        ui.menu_row(crate::app::MENU_DROPDOWN);
                        if hov || open == Some(flat) {
                            light(ui, rr);
                        }
                    } else if !works(menu, item) {
                        ui.off(rr, item.label);
                    }
                    // The tip beside the dropdown (away from a submenu open on its right).
                    if !about.is_empty() && rr.contains(ui.mouse.0, ui.mouse.1) {
                        tip_at = Some((rr, about));
                    }
                    let mark = mark_of(s, menu, item);
                    let (mx, my) = (rr.x + 10.0, rr.y + row / 2.0);
                    match mark {
                        Mark::Check(true) => {
                            ui.c.line(mx - 4.0, my, mx - 1.0, my + 3.0, 1.5, t.menu_pop_text);
                            ui.c.line(mx - 1.0, my + 3.0, mx + 4.0, my - 3.0, 1.5, t.menu_pop_text);
                        }
                        Mark::Radio(on) => {
                            if on {
                                ui.c.fill_circle(mx, my, 3.0, t.menu_pop_text);
                            } else {
                                ui.c.stroke_circle(mx, my, 3.5, 1.0, t.menu_pop_dim);
                            }
                        }
                        _ => {}
                    }
                    let key = if item.shortcut.is_empty() { "" } else { shortcut_now(item) };
                    row_text(ui, rr, &label_now(s, menu, item), key, item.sub, ok);
                }
            }
            flat += 1;
            y += h;
        }
        cx += cw;
    }
    if let Some((rr, about)) = tip_at {
        super::menu_tip(ui, r, rr, about, open.is_some());
    }
}

/// A heading row: its band and small text.
fn head_row(ui: &mut Ui, rr: Rect, label: &str) {
    let t = ui.t;
    if super::lemon(ui) {
        ui.c.fill_rrect(Rect::new(rr.x + 3.0, rr.y + 1.0, rr.w - 6.0, rr.h - 2.0), 4.0f32.min(rr.h / 2.0 - 1.0).max(0.0), t.menu_pop_head);
    } else {
        ui.c.fill_rect(rr, t.menu_pop_head);
    }
    ui.c.text(Font::new(12), rr.x + 4.0, rr.y + 1.0 + (rr.h - os_ui::kit::menu::HEAD) / 2.0, t.menu_pop_head_text, label);
}

/// A row under the mouse, or the ▸ row whose submenu is open.
fn light(ui: &mut Ui, rr: Rect) {
    let t = ui.t;
    if super::lemon(ui) {
        os_ui::kit::row_highlight(ui.c, t, rr);
    } else {
        ui.c.fill_rect(rr, t.menu_pop_hi);
    }
}

/// A row's text: its label, its key (italic, at the right) and its ▸ (`sub`); dim when it cannot be chosen (`ok`).
fn row_text(ui: &mut Ui, rr: Rect, label: &str, key: &str, sub: bool, ok: bool) {
    let t = ui.t;
    let font = Font::new(14);
    // Text sits where it does at 100 %, moved by half of what the row lost.
    let (dy, my) = ((rr.h - os_ui::kit::menu::ROW) / 2.0, rr.cy());
    let color = if ok { t.menu_pop_text } else { t.menu_pop_dim };
    ui.c.text_clip(font, rr.x + 20.0, rr.y + 2.0 + dy, rr.w - 24.0, color, label);
    let right = rr.right() - if sub { 16.0 } else { 8.0 };
    if !key.is_empty() {
        let sc = if ok { t.menu_pop_shortcut } else { t.menu_pop_dim.mix(t.menu_pop, 0.35) };
        ui.c.text_right(font.italic(), right, rr.y + 3.0 + dy, sc, key);
    }
    if sub {
        let ax = rr.right() - 11.0;
        ui.c.line(ax, my - 3.5, ax + 3.5, my, 1.2, t.menu_pop_dim);
        ui.c.line(ax + 3.5, my, ax, my + 3.5, 1.2, t.menu_pop_dim);
    }
}

/// A Recent projects row's label, key and whether it opens a submenu.
fn recent_text(r: &Recent) -> (String, &'static str, bool) {
    match r {
        Recent::Head => (crate::recent::HEADING.into(), "", false),
        Recent::Project(n, p) => (crate::recent::label(p), crate::recent::KEYS[*n], false),
        Recent::More => (crate::recent::MORE.into(), "", true),
    }
}

/// Paints FILE's Recent projects section from the top of `at` (its x and width) down; `open`: the dropdown's open
/// submenu. Returns the y under it.
fn paint_recent(ui: &mut Ui, rows: &[Recent], at: Rect, open: Option<usize>) -> f32 {
    let mt = os_ui::kit::menu::metrics(ui.c.scale);
    let mut y = at.y;
    for r in rows {
        let (label, key, sub) = recent_text(r);
        let (act, hint) = match r {
            Recent::Head => {
                head_row(ui, Rect::new(at.x, y, at.w, mt.head), &label);
                y += mt.head;
                continue;
            }
            Recent::Project(n, p) => (Action::MenuItem(0, RECENT_PICK + n), p.to_string_lossy().into_owned()),
            Recent::More => (Action::MenuSub(0, RECENT_MORE), "Show older recent projects".to_string()),
        };
        let rr = Rect::new(at.x, y, at.w, mt.row);
        let hov = ui.hit(rr, act, hint);
        ui.menu_row(crate::app::MENU_DROPDOWN);
        if hov || (sub && open == Some(RECENT_MORE)) {
            light(ui, rr);
        }
        row_text(ui, rr, &label, key, sub, true);
        y += mt.row;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices() {
        let l = |i| item_at(0, i).map(|it| it.label);
        assert_eq!(l(FILE_NEW), Some("New"));
        assert_eq!(l(FILE_OPEN), Some("Open..."));
        assert_eq!(l(FILE_OPEN + 1), Some(OPEN_RECENT_LABEL));
        assert_eq!(l(FILE_SAVE), Some("Save"));
        assert_eq!(l(FILE_SAVE_AS), Some("Save as..."));
        assert_eq!(l(FILE_EXPORT), Some("Export audio..."));
        assert_eq!(l(FILE_EXPORT_MP3), Some("Export MP3..."));
        assert_eq!(l(FILE_EXPORT_MIDI), Some("Export MIDI..."));
        assert_eq!(l(FILE_SAVE_VERSION), Some("Save new version"));
        assert_eq!(item_at(OPTIONS_MENU, OPT_INFO).map(|it| it.label), Some("Project info"));
        assert_eq!(item_at(HELP_MENU, HELP_ABOUT).map(|it| it.label), Some("About..."));
        assert_eq!(MENUS[ADD_MENU].title, "ADD");
        assert_eq!(MENUS[TOOLS_MENU].title, "TOOLS");
        assert_eq!(l(FILE_EXIT), Some("Exit"));
        assert_eq!(MENUS[PATTERNS].title, "PATTERNS");
        assert_eq!(MENUS[VIEW].title, "VIEW");
        assert_eq!(MENUS[OPTIONS_MENU].title, "OPTIONS");
        assert_eq!(item_at(OPTIONS_MENU, OPT_THEME).map(|it| it.label), Some("Theme settings"));
    }

    /// The native menu bar (macOS) is the dropdowns: every entry in order, greyed out and ticked alike, choosing one
    /// doing what the dropdown's does, and the project's patterns in PATTERNS. Its ▸ entries stay greyed out (no native
    /// submenus yet).
    #[test]
    fn bar_model_follows_the_dropdowns() {
        let mut app = crate::app::App::new(None);
        let bar = bar_model(&app.state);
        assert_eq!(bar.iter().map(|m| m.title.as_str()).collect::<Vec<_>>(), ["File", "Edit", "Add", "Patterns", "View", "Options", "Tools", "Help"]);
        for (mi, m) in MENUS.iter().enumerate() {
            let items: Vec<&Item> = m.cols.iter().flat_map(|(_, items)| items.iter()).collect();
            let rows: Vec<&BarRow> = bar[mi].rows.iter().filter(|r| r.pick.is_none_or(|(_, i)| i < PATTERN_PICK)).collect();
            // The columns' separator rows aside, the rows are the items.
            let rows: Vec<&BarRow> = rows.into_iter().filter(|r| r.kind != Kind::Sep || items.iter().any(|it| it.kind == Kind::Sep)).collect();
            let named: Vec<(&str, bool)> = rows.iter().filter(|r| r.kind == Kind::Item).map(|r| (r.label.as_str(), r.enabled)).collect();
            let want: Vec<(String, bool)> = items
                .iter()
                .filter(|it| it.kind == Kind::Item && in_menu(&app.state, mi, it))
                .map(|it| (label_now(&app.state, mi, it).into_owned(), active(&app.state, mi, it) && !opens_sub(mi, it)))
                .collect();
            let want: Vec<(&str, bool)> = want.iter().map(|(l, w)| (l.as_str(), *w)).collect();
            assert_eq!(named, want, "{}", m.title);
        }
        let save = bar[0].rows.iter().find(|r| r.label == "Save").unwrap();
        assert_eq!((save.shortcut, save.pick), ("Ctrl+S", Some((0, FILE_SAVE))));
        // The Arranger, the Instrument rack and the Browser are always there: VIEW does not list them.
        for always in ["Arranger", "Instrument rack", "Browser"] {
            assert!(!bar[VIEW].rows.iter().any(|r| r.label == always && r.kind == Kind::Item), "{always}");
        }
        let piano = bar[VIEW].rows.iter().find(|r| r.label == "Piano roll").unwrap();
        assert_eq!(pick(VIEW, piano.pick.unwrap().1), Action::ToggleWin(Win::PianoRoll));
        assert_eq!(piano.mark, Mark::Check(app.state.shown(Win::PianoRoll)));
        // Patterns in use head PATTERNS, the current one marked.
        assert_eq!(bar[PATTERNS].rows[0].label, crate::typein::INPUT_LABEL, "a new project uses no pattern yet");
        app.state.project.patterns.iter_mut().find(|p| p.number == 1).expect("pattern 1").name = Some("Intro".into());
        let first = bar_model(&app.state)[PATTERNS].rows[0].clone();
        assert_eq!((first.label.as_str(), first.mark, first.pick), ("Intro", Mark::Radio(true), Some((PATTERNS, PATTERN_PICK + 1))));
        // Live state: showing the piano roll ticks it.
        let was = app.state.shown(Win::PianoRoll);
        if was {
            app.state.hide(Win::PianoRoll);
        } else {
            app.state.raise(Win::PianoRoll);
        }
        let piano = bar_model(&app.state)[VIEW].rows.iter().find(|r| r.label == "Piano roll").unwrap().clone();
        assert_eq!(piano.mark, Mark::Check(!was));
        let declick = bar[TOOLS_MENU].rows.iter().find(|r| r.label == DECLICK_LABEL).unwrap();
        assert_eq!((declick.enabled, declick.pick), (false, None), "no native submenus yet");
    }

    /// Every entry that works says what it does (`MenuCmd`), but for those dispatched by their place (FILE's first
    /// entries, About): none falls through to "not available yet", whatever its label.
    #[test]
    fn working_entries_have_their_command() {
        let by_place = [(0, FILE_NEW), (0, FILE_OPEN), (0, FILE_SAVE), (0, FILE_SAVE_AS), (0, FILE_SAVE_VERSION), (0, FILE_EXPORT), (0, FILE_EXPORT_MP3), (0, FILE_EXPORT_MIDI), (0, FILE_EXIT), (HELP_MENU, HELP_ABOUT)];
        for (mi, m) in MENUS.iter().enumerate() {
            for (i, it) in m.cols.iter().flat_map(|(_, items)| items.iter()).enumerate().filter(|(_, it)| it.kind == Kind::Item) {
                if works(mi, it) && !by_place.contains(&(mi, i)) {
                    assert_ne!(it.cmd, MenuCmd::None, "{} works but has no command", it.label);
                }
            }
        }
    }

    /// The ▸ entries with a built submenu work, and open it; the others stay greyed out (spec: ui/menus.md "Look").
    #[test]
    fn built_submenus_work_the_others_stay_greyed() {
        let app = crate::app::App::new(None);
        let mut built = Vec::new();
        for (mi, m) in MENUS.iter().enumerate() {
            for (i, it) in m.cols.iter().flat_map(|(_, items)| items.iter()).enumerate().filter(|(_, it)| it.sub) {
                let built_here = submenu(mi, it.label).is_some();
                assert_eq!(works(mi, it), built_here || matches!(it.cmd, MenuCmd::Params(_)), "{}", it.label);
                assert_eq!(item_action(mi, i, it) == Action::MenuSub(mi, i), built_here, "{}", it.label);
                if built_here {
                    built.push(it.label);
                }
            }
        }
        assert_eq!(built, ["New from template", OPEN_RECENT_LABEL, "Import", "Effect", "Toolbars", "Arrange windows", "Background", ONE_CLICK_LABEL, DUMP_LOG_LABEL, LOGGER_SETTINGS_LABEL, FIT_LABEL, MATCH_LABEL, CLIPS_ALL_LABEL, CLIPS_SEL_LABEL, EDITORS_LABEL, DECLICK_LABEL]);
        let labels = |menu, label| submenu(menu, label).unwrap()(&app.state).iter().map(|p| p.label.to_string()).collect::<Vec<_>>();
        let modes = ["Fade out only", "Transient", "Transient (tail continues)", "Standard (tail continues)", "Smooth (tail continues)", "Crossfade (tail continues)"];
        assert_eq!(labels(TOOLS_MENU, DECLICK_LABEL), modes, "the six declick modes in order (spec: audio/declick.md)");
        assert_eq!(labels(TOOLS_MENU, EDITORS_LABEL), ["Attached", "Detached"]);
        // ADD > Effect: the effect plugin menu as a submenu (spec: ui/plugin-menu.md §1-2).
        let fx = submenu(ADD_MENU, "Effect").unwrap()(&app.state);
        assert_eq!(fx, crate::plugin_menu::items(&app.state, crate::plugin_menu::Target::Fx(None), true));
        for label in ["Set keyboard focus of all plugins to"] {
            let (mi, it) = MENUS.iter().enumerate().find_map(|(mi, m)| m.cols.iter().flat_map(|(_, items)| items.iter()).find(|it| it.label == label).map(|it| (mi, it))).unwrap();
            assert!(!works(mi, it), "{label} stays greyed out");
        }
    }

    /// ADD's Categories / Simple / By vendor are the plugin menus' display mode: the dot follows it, a pick sets it as
    /// the plugin menus' own radios do (spec: ui/plugin-menu.md §2-3).
    #[test]
    fn add_radios_are_the_plugin_menus_display_mode() {
        use crate::plugin_db::MenuView;
        let mut app = crate::app::App::new(None);
        let index = |label: &str| MENUS[ADD_MENU].cols.iter().flat_map(|(_, items)| items.iter()).position(|it| it.label == label).unwrap();
        let radios = |app: &crate::app::App| {
            let add = &bar_model(&app.state)[ADD_MENU];
            ["Categories", "Simple", "By vendor"].map(|l| add.rows.iter().find(|r| r.label == l).map(|r| (r.enabled, r.mark)).unwrap())
        };
        assert_eq!(app.state.plugdb.prefs.menu_view, MenuView::Categories);
        assert_eq!(radios(&app), [(true, Mark::Radio(true)), (true, Mark::Radio(false)), (true, Mark::Radio(false))]);
        app.menu_item(ADD_MENU, index("By vendor"));
        assert_eq!(app.state.plugdb.prefs.menu_view, MenuView::Vendor);
        assert_eq!(radios(&app), [(true, Mark::Radio(false)), (true, Mark::Radio(false)), (true, Mark::Radio(true))]);
        // The plugin menus show the same choice; their own radio changes ADD's.
        let footer = crate::plugin_menu::items(&app.state, crate::plugin_menu::Target::All, false);
        assert_eq!(footer.iter().find(|i| i.label == "By vendor").map(|i| i.mark), Some(crate::playlist::Mark::Radio(true)));
        crate::plugin_menu::run(&mut app, crate::plugin_menu::PlugCmd::View(MenuView::Simple));
        assert_eq!(radios(&app)[1], (true, Mark::Radio(true)));
        app.menu_item(ADD_MENU, index("Categories"));
        assert_eq!(app.state.plugdb.prefs.menu_view, MenuView::Categories);
    }

    /// Every TOOLS entry has a tip, and so does every entry of the TOOLS submenus that are built.
    #[test]
    fn every_tools_entry_says_what_it_does() {
        let app = crate::app::App::new(None);
        for (_, items) in MENUS[TOOLS_MENU].cols {
            for it in items.iter().filter(|it| it.kind == Kind::Item) {
                assert!(!tip(TOOLS_MENU, it).is_empty(), "{} has no tip", it.label);
                let Some(fill) = submenu(TOOLS_MENU, it.label) else { continue };
                for p in fill(&app.state).iter().filter(|p| !p.head && !p.sep && !p.col && p.enabled) {
                    assert!(!p.tip.is_empty(), "{} ▸ {} has no tip", it.label, p.label);
                }
            }
        }
        assert_eq!(tip(EDIT_MENU, &EDIT[0]), "");
    }
}

/// A pattern's right-click menu in the playlist picker: the PATTERNS commands without the pattern list
/// (spec: ui/pattern-menu.md §3); commands not built yet are greyed out.
pub fn pattern_popup(x: f32, y: f32) -> crate::playlist::Popup {
    use crate::playlist::{Cmd, PItem, Popup};
    let items = PAT_CMDS
        .iter()
        // The list's row is not the selector's number box.
        .filter(|it| !matches!(it.cmd, MenuCmd::InputPattern))
        .map(|it| match it.kind {
            Kind::Sep => PItem::sep(),
            Kind::Head => PItem::head(it.label),
            Kind::Item => match it.cmd {
                MenuCmd::Pattern(c) if it.works => PItem::new(it.label, Cmd::Pattern(c)).key(it.shortcut),
                _ => PItem::not_yet(it.label).key(it.shortcut),
            },
        })
        .collect();
    Popup { x, y, items, sub: None, scroll: [0; 2] }
}

/// The Toolbars menu: the hint panel's and the bare toolbar's right-click menu (spec: ui/toolbar-menu.md §8).
pub fn hint_popup(s: &State, x: f32, y: f32) -> crate::playlist::Popup {
    crate::playlist::Popup { x, y, items: toolbar_items(s), sub: None, scroll: [0; 2] }
}

/// The Toolbars menu's entries, also VIEW > Toolbars ▸ (spec: ui/toolbar-menu.md §1, §8): Edit (the toolbar editor),
/// Separators, Flat buttons, Hint bar and Hide; the presets, the factory ones then the user's, the current layout's
/// checked. The MIDI chords stay greyed out.
pub fn toolbar_items(s: &State) -> Vec<crate::playlist::PItem> {
    use crate::playlist::{Cmd, Mark, PItem};
    use crate::views::toolbar::Switch;
    let o = s.toolbar;
    let switch = |label: &'static str, sw: Switch, on: bool| PItem::new(label, Cmd::Toolbar(sw)).mark(Mark::Check(on));
    let mut items = vec![
        PItem::head("Toolbars"),
        switch("Edit", Switch::Edit, s.bar.editing),
        switch("Separators", Switch::Separators, o.separators),
        switch("Flat buttons", Switch::Flat, o.flat),
        PItem::not_yet("Show detected MIDI chords near the status bar").mark(Mark::Check(false)),
        PItem::sep(),
        switch("Status bar", Switch::HintBar, o.hint_bar),
        // A command: always the dim mark (§1).
        switch("Hide", Switch::Hide, false).key("Ctrl+F11"),
        PItem::col(),
    ];
    items.extend(preset_items(s));
    items
}

/// The toolbar presets as menu entries (spec: ui/toolbar-menu.md §8): "Presets" with the factory ones, then "User
/// presets" with the user's when there are any; the first one with the current layout checked.
pub fn preset_items(s: &State) -> Vec<crate::playlist::PItem> {
    use crate::playlist::{Cmd, Mark, PItem};
    use crate::toolbar::{PresetId, PRESETS};
    let factory = s.bar.layout.factory();
    let user = if factory.is_none() { s.bar.user_current().map(|p| p.name.clone()) } else { None };
    let mut items = vec![PItem::head("Presets")];
    items.extend(PRESETS.iter().enumerate().map(|(i, p)| PItem::new(p.name, Cmd::ToolbarPreset(PresetId::Factory(i))).mark(Mark::Radio(factory == Some(i)))));
    if !s.bar.user.is_empty() {
        items.push(PItem::head("User presets"));
        items.extend(s.bar.user.iter().map(|p| {
            let on = user.as_deref() == Some(p.name.as_str());
            PItem::new(p.name.clone(), Cmd::ToolbarPreset(PresetId::User(p.path.clone()))).mark(Mark::Radio(on))
        }));
    }
    items
}

/// The toolbar editor's preset menu (spec: ui/toolbar-menu.md §8): Save preset as..., Delete preset (the current
/// layout's user preset only), then the presets.
pub fn editor_presets_popup(s: &State, x: f32, y: f32) -> crate::playlist::Popup {
    use crate::playlist::{Cmd, PItem};
    let mut items = vec![PItem::new("Save preset as...", Cmd::ToolbarSave)];
    let delete = PItem::new("Delete preset", Cmd::ToolbarDelete);
    items.push(if s.bar.layout.factory().is_none() && s.bar.user_current().is_some() { delete } else { delete.off() });
    items.push(PItem::sep());
    items.extend(preset_items(s));
    crate::playlist::Popup { x, y, items, sub: None, scroll: [0; 2] }
}

/// The time display's right-click menu: Mode and Middle unit, one dot each (spec: ui/time-display.md §1).
pub fn clock_popup(s: &State, x: f32, y: f32) -> crate::playlist::Popup {
    use crate::clock::{Mode, RATES};
    use crate::playlist::{Cmd, Mark, PItem, Popup};
    let c = s.clock;
    let mode = |m: Mode| PItem::new(m.label(), Cmd::ClockMode(m)).mark(Mark::Radio(c.mode == m));
    let mut items = vec![PItem::head("Mode"), mode(Mode::Bar), mode(Mode::Msc)];
    items.extend((0..RATES.len()).map(|i| mode(Mode::Smpte(i))));
    items.push(PItem::head("Middle unit"));
    items.push(PItem::new("Step", Cmd::ClockBeat(false)).mark(Mark::Radio(!c.beat)));
    items.push(PItem::new("Beat", Cmd::ClockBeat(true)).mark(Mark::Radio(c.beat)));
    Popup { x, y, items, sub: None, scroll: [0; 2] }
}
