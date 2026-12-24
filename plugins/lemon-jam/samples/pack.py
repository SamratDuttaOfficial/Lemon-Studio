#!/usr/bin/env python3
# Copyright (C) 2026 Samrat Dutta
# SPDX-License-Identifier: GPL-3.0-or-later
# This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

"""Packs Lemon Jam's recorded instruments.

Picks recordings from free sample libraries (on GitHub, GitLab, archive.org and Zenodo; CC0, public domain or CC BY
4.0: see CREDITS.md), downloads them, and
for each one: mixes it to mono, trims the silence before it, checks its pitch, makes a seamless loop (a held note
loops its steady middle; a ringing one loops its quiet end, which the player fades on), resamples it and writes it as
16-bit FLAC under plugins/lemon-jam/samples/. plugins/lemon-jam/src/dsp/recs.rs lists them for the sampler.

    python -I pack.py --cache DIR fetch   # download the recordings used, and the libraries' licences
    python -I pack.py --cache DIR pack    # write the FLAC files and recs.rs (in the checkout this file is in)

Needs numpy and soundfile. The cache folder holds only downloads; nothing in it is run.
"""

import argparse
import concurrent.futures as cf
import io
import json
import math
import os
import re
import struct
import sys
import time
import urllib.parse
import urllib.request
import zipfile

import numpy as np
import soundfile as sf

# The libraries: GitHub repository, name, makers, licence.
def carillon(name):
    """The carillon's files are numbered from its lowest bell, C0 (then D0: it has no C#0), and their names drop the
    sharps ('13-c1.flac' is C#1). Each bell sounds (its strike note, measured) about a key above its name, C0 near
    C#4, and in an old tuning, 25 to 60 cents flat of that: named here by that key, '074.flac' for '13-c1' (the
    second take of C0, '1a-C0', left out)."""
    m = re.fullmatch(r'(\d+)-[A-Ga-g]\d\.flac', name)
    if not m:
        return None
    n = int(m.group(1))
    return f'{61 + (0 if n == 1 else n):03d}.flac'


# The libraries: (where, title, maker, licence). Where: a GitHub repository ('owner/repo'), or
#   ('archive.org', item[, rename]): an archive.org item's files (`rename` gives a file's name here, None to leave it);
#   ('zip', url): the files in a zip archive;
#   ('sf2', url): the samples in a SoundFont, each written out as a WAV file named KEY-NAME.wav (KEY the sample's key in
#                 the SoundFont, three digits; a stereo pair is one file, named by its left sample).
LIBS = {
    'vcsl': ('sgossner/VCSL', 'Versilian Community Sample Library (VCSL)', 'Versilian Studios', 'CC0-1.0'),
    'vsco': ('sgossner/VSCO-2-CE', 'VSCO 2 Community Edition', 'Versilian Studios', 'CC0-1.0'),
    'vd': ('sfzinstruments/virtuosity_drums', 'Virtuosity Drums', 'Versilian Studios', 'CC0-1.0'),
    'sw': ('sfzinstruments/karoryfer.swirly-drums', 'Swirly Drums', 'Karoryfer Samples', 'CC0-1.0'),
    'erhu': ('sfzinstruments/aliexpress-erhu', 'AliExpress Erhu', 'the sfzinstruments project', 'CC0-1.0'),
    'vox': ('sfzinstruments/legato_vocal_tutorial', 'Legato vocal tutorial', 'Karoryfer Samples', 'CC0-1.0'),
    'pipes': ('sfzinstruments/karoryfer.squidpipes', 'Squidpipes', 'Karoryfer Samples', 'CC0-1.0'),
    'were': ('sfzinstruments/karoryfer.weresax', 'Weresax', 'Karoryfer Lecolds', 'CC0-1.0'),
    'bear': ('sfzinstruments/karoryfer.bear-sax', 'Bear Sax', 'Karoryfer Lecolds', 'CC0-1.0'),
    'cello': ('sfzinstruments/karoryfer-bigcat.cello', 'Karoryfer x bigcat cello', 'Karoryfer Lecolds and bigcat instruments', 'CC0-1.0'),
    'pan': ('sfzinstruments/jlearman.SteelDrum', 'jSteelDrum', 'jlearman', 'Unlicense'),
    'dsb': ('sfzinstruments/dsmolken.double-bass', 'Double bass', 'D. Smolken', 'CC0-1.0'),
    'emily': ('sfzinstruments/karoryfer.emilyguitar', 'Emilyguitar', 'D. Smolken (Karoryfer Samples)', 'CC0-1.0'),
    'bng': ('sfzinstruments/karoryfer.black-and-green-guitars', 'Black And Green Guitars', 'Karoryfer Lecolds, recorded by Brian Wood',
            'CC0-1.0'),
    'bab': ('sfzinstruments/karoryfer.black-and-blue-basses', 'Black And Blue Basses', 'Karoryfer Samples', 'CC0-1.0'),
    'ganjo': ('sfzinstruments/ganjo', 'Ganjo', 'itsclipping', 'CC0-1.0'),
    'rhodes': ('sfzinstruments/jlearman.jRhodes3c', 'jRhodes3c', 'Jeffrey Learman', 'CC-BY-4.0'),
    'gm': ('sfzinstruments/Discord-SFZ-GM-Bank', 'Discord SFZ GM Bank', 'Jeff Learman (the Martin HD28 guitar)', 'CC0-1.0'),
    'nylon': ('freepats/spanish-classical-guitar', 'Spanish Classical Guitar', 'FreePats', 'CC0-1.0'),
    'uke': ('freepats/ukulele1', 'Ukulele', 'Mateusz Dąbrowski (FreePats)', 'CC0-1.0'),
    'accordion': ('freepats/button-accordion-HN', 'Button Accordion HN', 'Jeff Stauffer and michael02022 (FreePats)', 'CC0-1.0'),
    'cosmo': ('sfzinstruments/karoryfer.caveman-cosmonaut', 'Caveman Cosmonaut', 'Karoryfer Lecolds', 'CC0-1.0'),
    # Its voices are CC0 (sung for SpectMorph); its bass clarinet is from the University of Iowa's Musical Instrument
    # Samples, in the public domain.
    'smorph': ('swesterfeld/spectmorph-instruments', 'SpectMorph instruments', 'Stefan Westerfeld (SpectMorph)', 'CC0-1.0'),
    'hang': ('freepats/hang-D-minor', 'Hang tuned in D minor', 'FreePats: played by Mar, recorded by Gonzalo and Roberto',
             'CC0-1.0'),
    'sonicpi': ('sonic-pi-net/sonic-pi', 'Sonic Pi samples', 'the Sonic Pi project (the tabla recorded by dio_333)', 'CC0-1.0'),
    'carillon': (('archive.org', 'PeabodyEssexMuseum-WesterkerkCarillonSampleLibrary', carillon),
                 'Westerkerk Carillon Sample Library', 'James Forrest, Peabody Essex Museum', 'CC0-1.0'),
    'celesta': (('sf2', 'https://gitlab.com/echoparallax/a-sampled-celesta/-/raw/main/Samples/'
                 'Celesta%20Tuned%20Denoised%20Mix.sf2'), 'A Sampled Celesta', 'Neil Bickford', 'CC0-1.0'),
    'dizi': (('zip', 'https://zenodo.org/api/records/6333932/files/dizi-repository.zip/content'),
             'Dizi Fingering Dataset', 'Hsien Han Ng, Yi Xian Tan, Teck Seng Ng and Chen Jer-Ming (SUTD)', 'CC-BY-4.0'),
}

NOTE = r'(?P<n>[A-Ga-g](?:#|b)?)(?P<o>-?\d)'


def part(lib, folder, rx, vel=None, prefer=None, lo=0, hi=127, base=None, sfz=None, at=None, key=None, cents=0.0):
    """Recordings of one instrument in a library folder. `rx` names the note (`n`, `o`, or `m` for a MIDI number),
    the velocity token (`v`) and the take (`r`). `vel`: the velocity layers wanted, softest first (every one needed);
    `prefer`: else one layer, the first of these a note has. `lo`/`hi`: the keys this part covers in a split.
    `base`: the octave numbering (1: C4 is middle C, 2: C3 is); by default found from the recordings' pitch.
    `sfz`: instead, the library's SFZ mapping (a path in it) says each recording's key and velocities, and `at` the
    velocities (1..127, softest first) whose recordings make the layers; `rx` then only filters the file names.
    `key`: instead, `rx` names one recording without a note in its name, which sounds at this key. `cents`: the tuning
    every recording takes when its own is not measured or not clear (the carillon's bells are 30 cents sharp)."""
    return dict(lib=lib, dir=folder, rx=re.compile(rx.replace('NOTE', NOTE)), vel=vel, prefer=prefer, lo=lo, hi=hi,
                base=1 if key is not None else base, sfz=sfz, at=at, key=key, cents=cents)


def inst(id, title, parts, kind, step=4, rate=32000, length=(2.0, 1.0), loop=0.6, xf=0.2, tune=True, floor=(2.0, 8.0),
         steady=7.0, start=(0.15, 0.7)):
    """A pitched instrument. `kind`: 'sus' (held notes loop their steady part), 'ring' (notes ring, their quiet end
    looping as it fades), 'once' (notes play through). `length`: seconds kept for ring/once, at key 36 and key 96.
    `loop`: seconds a loop lasts; `xf`: seconds it crossfades over. `tune`: correct each note's tuning from its
    measured pitch ('prime': a bell's, from its prime partial). `floor`: the least a ringing note fades by once it loops, dB/s at key 36 and key 96 (the fade
    measured from a recording's end can be thrown by strings beating). For held notes, `steady`: how far below its
    loudest a note's steady part can be, dB (more for one that starts with a burst); `start`: the earliest and latest a
    loop starts, seconds in."""
    return dict(id=id, title=title, parts=parts, kind=kind, step=step, rate=rate, length=length, loop=loop, xf=xf,
                tune=tune, floor=floor, steady=steady, start=start)


def hits(id, title, lib, folder, rx, vel=None, takes=None, layers=None, length=0.6, rate=32000, mix=None):
    """A drum piece: `vel` velocity tokens (softest first) times `takes` take tokens, or `layers` explicitly as lists
    of velocity tokens (each list a layer's takes). `mix`: other recordings in the folder, (name, dB), played with each
    one (a tabla's Dha is its Na and its Ge at once)."""
    return dict(id=id, title=title, lib=lib, dir=folder, rx=re.compile(rx), vel=vel, takes=takes, layers=layers,
                length=length, rate=rate, mix=mix or [])


def blend(id, title, layers):
    """An instrument layering others over key spans: (instrument id, lowest key, highest key, dB)."""
    return dict(id=id, title=title, blend=layers)


VCSL_Z = 'Chordophones/Zithers/'
VCSL_I = 'Idiophones/Struck Idiophones/'
VCSL_M = 'Membranophones/Struck Membranophones/'
VCSL_A = 'Aerophones/'

INSTRUMENTS = [
    # Keys.
    inst('piano', 'Grand piano (Kawai), two velocities', [
        part('vcsl', VCSL_Z + 'Grand Piano, Kawai/Sustains/', r'GPiano_sus_NOTE_v(?P<v>\d)_rr1_Player\.wav', vel=['2', '4'])],
        'ring', step=4, length=(3.0, 1.6), loop=0.5, xf=0.2, floor=(2.0, 8.0)),
    inst('upright', 'Upright piano (Yamaha)', [
        part('vcsl', VCSL_Z + 'Upright Piano, Yamaha/Sustains/', r'Upright1_Sus_NOTE_vl(?P<v>\d)_rr1\.wav', vel=['2'])],
        'ring', step=3, length=(2.6, 1.4), loop=0.5, xf=0.2, floor=(2.5, 8.0)),
    inst('harpsichord', 'Harpsichord (French)', [
        part('vcsl', VCSL_Z + 'Harpsichord, French/Sustains/', r'Harpsi2_Normal_NOTE_rr1_Main\.wav')],
        'ring', step=4, length=(2.0, 1.1), loop=0.4, xf=0.15, floor=(3.0, 10.0)),
    inst('rhodes', 'Rhodes Mark I Stage 73 electric piano, two velocities', [
        part('rhodes', 'jRhodes3c-looped-flac-sfz/', r'.*-mono\.flac', sfz='jRhodes3c-looped-flac-sfz/_jRhodes-mono-looped.sfz',
             at=[60, 104], base=1)],
        'ring', step=4, length=(3.4, 1.8), loop=0.5, xf=0.2, floor=(1.5, 5.0)),
    inst('fm_piano', 'FM electric piano (Yamaha TX81Z), two velocities', [
        part('vcsl', 'Electrophones/TX81Z/FM Piano/', r'FMPiano_NOTE_vl(?P<v>\d)\.wav', vel=['2', '3'], lo=24, hi=100)],
        'ring', step=8, length=(3.0, 1.6), loop=0.5, xf=0.2, floor=(1.5, 5.0)),
    inst('organ', 'Pipe organ, full: its pedal pipes for the low notes, the manual above them', [
        part('vcsl', VCSL_A + 'Edge-blown Aerophones/Pipe Organ/Loud Pedal/', r'Rode_Pedal_NOTE\.wav', hi=50),
        part('vcsl', VCSL_A + 'Edge-blown Aerophones/Pipe Organ/Loud/', r'Rode_Man3Open_NOTE\.wav', lo=51)],
        'sus', step=4, loop=1.6, xf=0.5),
    inst('combo_organ', 'Transistor combo organ (Unitra B-11), its violin voice', [part('cosmo', 'Samples/', r'violin_NOTE\.wav')],
         'sus', step=4, loop=1.0, xf=0.3),
    # Guitars.
    inst('acoustic', 'Steel-string acoustic guitar (Martin HD28)', [
        part('gm', 'Discord GM/Melodic/026-Acoustic Guitar (steel)/', r'MartinGM2_\d{3}_+NOTE_1\.wav')],
        'ring', step=3, length=(3.4, 2.0), loop=0.4, xf=0.15, floor=(1.5, 4.0)),
    inst('nylon', 'Nylon-string classical guitar (Spanish)', [part('nylon', 'samples/', r'NOTE\.flac', lo=40)],
         'ring', step=3, length=(3.4, 2.0), loop=0.4, xf=0.15, floor=(1.5, 4.0)),
    inst('ukulele', 'Tenor ukulele (Flight Fireball)', [part('uke', 'samples/', r'NOTE\.flac')],
         'ring', step=2, length=(2.4, 1.4), loop=0.3, xf=0.12, floor=(2.0, 6.0)),
    inst('guitar', 'Solid-body electric guitar (Epiphone), two velocities', [
        part('emily', 'notes/', r'NOTE_(?P<v>p|mp|mf|f)_rr1\.wav', vel=['mp', 'f'])],
        'ring', step=3, length=(3.4, 2.0), loop=0.4, xf=0.15, floor=(1.5, 4.0)),
    inst('guitar_hollow', 'Hollow-body electric guitar (Gretsch Anniversary), two velocities', [
        part('bng', 'Samples/green/ord/', r'twang_NOTE_(?P<v>p|mf|f)_rr1\.wav', vel=['mf', 'f'])],
        'ring', step=3, length=(3.4, 2.0), loop=0.4, xf=0.15, floor=(1.5, 4.0)),
    inst('banjo', 'Six-string banjo', [part('ganjo', 'Common/', r'Banjo_Common - NOTE\.wav')],
         'ring', step=3, length=(1.8, 1.0), loop=0.3, xf=0.1, floor=(4.0, 10.0)),
    inst('bass', 'Electric bass played with the fingers (Washburn AB-95), two velocities', [
        part('bab', 'Samples/darkblack/reg/', r'darkblack_NOTE_(?P<v>p|mp|mf|f)_rr1\.wav', vel=['mp', 'f'])],
        'ring', step=3, rate=24000, length=(3.0, 2.0), loop=0.4, xf=0.15, floor=(2.0, 5.0)),
    inst('bass_pick', 'Electric bass played with a pick, two velocities', [
        part('bab', 'Samples/babyblue/reg/', r'babyblue_NOTE_(?P<v>f|ff)_rr1\.wav', vel=['f', 'ff'])],
        'ring', step=3, rate=24000, length=(3.0, 2.0), loop=0.4, xf=0.15, floor=(2.0, 5.0)),
    # Strings.
    inst('violin', 'Solo violin, with vibrato', [
        part('vsco', 'Strings/Solo Violin/Arco Vib/', r'LLVln_ArcoVib_NOTE_(?P<v>[a-z]+)\.wav', vel=['f'])],
        'sus', step=4, loop=0.9, xf=0.3),
    inst('cello', 'Solo cello', [
        part('cello', 'Samples/sus/', r'NOTE_(?P<v>f|mf|mp|p)_d\.wav', vel=['mf'])],
        'sus', step=4, loop=0.8, xf=0.28),
    inst('contrabass', 'Solo double bass, bowed', [
        part('vsco', 'Strings/Solo Contrabass/SusNV/', r'BKCtbss_SusNV_NOTE_v(?P<v>\d)_rr1\.wav', vel=['3'])],
        'sus', step=4, rate=24000, loop=0.6, xf=0.2),
    inst('bass_pizz', 'Double bass, plucked: two velocities', [
        part('dsb', 'pizz/', r'pizz_NOTE_(?P<v>[fmp])(?P<r>[a-d])\.wav', vel=['m', 'f'])],
        'ring', step=3, rate=24000, length=(2.0, 1.4), loop=0.4, xf=0.15, floor=(4.0, 10.0)),
    inst('strings', 'String section: cellos, violas and violins', [
        part('vsco', 'Strings/Cello Section/susvib/', r'susvib_NOTE_v(?P<v>\d)_1\.wav', vel=['3'], hi=55),
        part('vsco', 'Strings/Viola Section/susvib/', r'ViolaEns_susvib_NOTE_v(?P<v>\d)_1\.wav', vel=['2'], lo=56, hi=64),
        part('vsco', 'Strings/Violin Section/susVib/', r'VlnEns_susVib_NOTE_v(?P<v>\d)\.wav', vel=['2'], lo=65)],
        'sus', step=4, loop=1.0, xf=0.32),
    inst('strings_short', 'String section, spiccato', [
        part('vsco', 'Strings/Cello Section/spic/', r'spic_NOTE_v(?P<v>\d)_RR1\.wav', vel=['2'], hi=55),
        part('vsco', 'Strings/Viola Section/spic/', r'Violas_spic_NOTE_v(?P<v>\d)_rr1\.wav', vel=['2'], lo=56, hi=64),
        part('vsco', 'Strings/Violin Section/Spic/', r'VlnEns_Spic_NOTE_v(?P<v>\d)_rr1\.wav', vel=['2'], lo=65)],
        'once', step=4, length=(0.6, 0.45)),
    inst('strings_pizz', 'String section, pizzicato', [
        part('vsco', 'Strings/Cello Section/pizzT/', r'pizzT_NOTE_v(?P<v>\d)_RR1\.wav', vel=['2'], hi=55),
        part('vsco', 'Strings/Viola Section/pizz/', r'ViolaEns_pizz_NOTE_v(?P<v>\d)_rr1\.wav', vel=['2'], lo=56, hi=64),
        part('vsco', 'Strings/Violin Section/Pizz/', r'VlnEns_Pizz_NOTE_v(?P<v>\d)_rr1\.wav', vel=['2'], lo=65)],
        'once', step=4, length=(0.9, 0.6)),
    inst('strings_trem', 'String section, tremolo', [
        part('vsco', 'Strings/Cello Section/trem/', r'trem_NOTE_v(?P<v>\d)_1\.wav', prefer=['2', '1'], hi=55),
        part('vsco', 'Strings/Viola Section/trem/', r'Violas_trem_NOTE_v(?P<v>\d)_rr1\.wav', prefer=['2', '1'], lo=56, hi=64),
        part('vsco', 'Strings/Violin Section/Trem/', r'VlnEns_Trem_NOTE_v(?P<v>\d)\.wav', prefer=['2', '1'], lo=65)],
        'sus', step=4, loop=0.8, xf=0.3),
    inst('folk_harp', 'Folk harp', [
        part('vcsl', 'Chordophones/Composite Chordophones/Folk Harp/', r'EWHarp_Normal_NOTE_v(?P<v>\d)_RR1\.wav', vel=['3'])],
        'ring', step=4, length=(2.6, 1.4), loop=0.4, xf=0.15, floor=(2.0, 8.0)),
    inst('harp', 'Concert harp', [
        part('vcsl', 'Chordophones/Composite Chordophones/Concert Harp/', r'KSHarp_NOTE_(?P<v>[a-z]+)\d\.wav',
             prefer=['mf', 'f', 'mp', 'p'])],
        'ring', step=3, length=(2.4, 1.2), loop=0.4, xf=0.15, floor=(2.0, 8.0)),
    # Winds.
    inst('flute', 'Flute, without vibrato', [
        part('vsco', 'Woodwinds/Flute/susNV/', r'LDFlute_susNV_NOTE_v(?P<v>\d)_1\.wav', vel=['3'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('piccolo', 'Piccolo', [part('vsco', 'Woodwinds/Piccolo/Sus/', r'piccolo_NOTE_sustain1\.wav')],
         'sus', step=3, loop=0.6, xf=0.2),
    inst('clarinet', 'Clarinet', [
        part('vsco', 'Woodwinds/Clarinet/susLong/', r'DCClar_susLong_NOTE_v(?P<v>\d)_rr1_sum\.wav', vel=['2'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('oboe', 'Oboe, without vibrato', [
        part('vsco', 'Woodwinds/Oboe/Sus/', r'Oboe_Sus_NOTE_v(?P<v>\d)_Main\.wav', vel=['3'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('bassoon', 'Bassoon', [
        part('vsco', 'Woodwinds/Bassoon/sus/', r'PSBassoon_NOTE_v(?P<v>\d)_1\.wav', vel=['2'])],
        'sus', step=4, rate=24000, loop=0.6, xf=0.2),
    inst('recorder', 'Alto recorder (baroque)', [
        part('vcsl', VCSL_A + 'Edge-blown Aerophones/Baroque Alto Recorder/Sustain/', r'AltRecorder_Sus_NOTE_rr1_Main\.wav')],
        'sus', step=3, loop=0.6, xf=0.2),
    inst('ocarina', 'Ocarina', [
        part('vcsl', VCSL_A + 'Edge-blown Aerophones/Ocarina, Typical/Sustains/Sus/', r'StdOcarina_Sus_NOTE\.wav')],
        'sus', step=3, loop=0.6, xf=0.2),
    inst('harmonica', 'Diatonic harmonica in C (Hohner Special 20)', [
        part('vcsl', VCSL_A + 'Free Aerophones/Harmonica-Hohner-Special20-C/Sustains/Normal/', r'Hohner-Special20_Normal_NOTE\.wav')],
        'sus', step=2, loop=0.5, xf=0.18),
    inst('accordion', 'Button accordion (Hohner), its reeds held', [part('accordion', '', r'Button Accordion HN NOTE\.flac')],
         'sus', step=1, loop=0.6, xf=0.2),
    inst('sax_alto', 'Alto saxophone', [
        part('were', 'Samples/alto/', r'NOTE_(?P<v>f|p)_rr1_cnd\.wav', vel=['f'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('sax_tenor', 'Tenor saxophone, without vibrato', [
        part('vcsl', VCSL_A + 'Reed Aerophones/Tenor Saxophone/Non-Vibrato/', r'BrettTenor_NV_Main_NOTE_vl(?P<v>\d)_rr1\.wav', vel=['2'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('sax_bari', 'Baritone saxophone', [
        part('bear', 'Samples/', r'NOTE_looped_(?P<v>f|p)\.wav', vel=['f'])],
        'sus', step=4, rate=24000, loop=0.6, xf=0.2),
    # Brass.
    inst('trumpet', 'Trumpet', [
        part('vsco', 'Brass/Trumpet/sus/', r'Sum_SHTrumpet_sus_NOTE_v(?P<v>\d)_rr1\.wav', vel=['3'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('trumpet_mute', 'Trumpet with a harmon mute', [
        part('vsco', 'Brass/Trumpet/harmonM-sus/', r'Sum_SHTrumpet_harmonM-sus_NOTE_v(?P<v>\d)_rr1\.wav', vel=['3'])],
        'sus', step=4, loop=0.6, xf=0.2),
    inst('trombone', 'Tenor trombone', [
        part('vsco', 'Brass/Tenor Trombone/sus/', r'tenortbn_sus_NOTE_v(?P<v>\d)_1\.wav', prefer=['2', '1', '3'])],
        'sus', step=4, rate=24000, loop=0.6, xf=0.2),
    inst('horn', 'French horn', [
        part('vsco', 'Brass/F Horn/sus/', r'MOHorn_sus_NOTE_v(?P<v>\d)_1\.wav', prefer=['2', '1', '3'])],
        'sus', step=4, rate=24000, loop=0.6, xf=0.2),
    inst('tuba', 'Tuba', [
        part('vsco', 'Brass/Tuba/sus/', r'Tuba3_sus_NOTE_v(?P<v>\d)_rr1_Mid\.wav', vel=['2'])],
        'sus', step=4, rate=24000, loop=0.6, xf=0.2),
    # Mallets.
    inst('marimba', 'Marimba', [
        part('vcsl', VCSL_I + 'Marimba/', r'Marimba_hit_Outrigger_NOTE_(?P<v>loud|med|soft)_01\.wav', vel=['med'])],
        'ring', step=3, length=(1.6, 0.6), loop=0.2, xf=0.06, floor=(6.0, 20.0)),
    inst('xylophone', 'Xylophone, hard mallets', [
        part('vcsl', VCSL_I + 'Xylophone/Hard Mallets/', r'Xylo_Hard_NOTE_(?P<v>ff|pp)_01_far\.wav', vel=['ff'])],
        'once', step=3, length=(0.9, 0.6)),
    inst('vibraphone', 'Vibraphone, hard mallets', [
        part('vcsl', VCSL_I + 'Vibraphone/Hard Mallets/', r'Vibes_hard_NOTE_v(?P<v>\d)_rr1_Main\.wav', vel=['2'])],
        'ring', step=3, length=(2.4, 1.6), loop=0.5, xf=0.2, floor=(2.0, 5.0)),
    inst('glockenspiel', 'Glockenspiel', [
        part('vcsl', VCSL_I + 'Glockenspiel/', r'glock_(?P<v>loud|medium|soft)_NOTE_01\.wav', vel=['medium'])],
        'ring', step=3, length=(1.6, 1.2), loop=0.3, xf=0.1, floor=(3.0, 6.0)),
    inst('chimes', 'Tubular bells', [
        part('vcsl', VCSL_I + 'Tubular Bells 1/', r'chimes_NOTE_(?P<v>ff|f|mf|p|pp)_rr\d\.wav',
             prefer=['f', 'ff', 'mf', 'p', 'pp'], base=2)],
        'ring', step=2, length=(3.0, 2.4), loop=0.5, xf=0.2, tune=False, floor=(1.5, 3.0)),
    inst('kalimba', 'Kalimba (Tanzania)', [
        part('vcsl', 'Idiophones/Plucked Idiophones/Kalimba, Tanzania/', r'MBira3_pluck_Main_NOTE_k\d+_50_100_rr\d\.wav')],
        'ring', step=3, length=(1.4, 0.8), loop=0.3, xf=0.1, floor=(4.0, 12.0)),
    inst('steelpan', 'Steel pan (tenor)', [
        part('pan', 'flac/', r'SteelDrum_(?P<m>\d{3})_+[A-G][b#]?\d_(?P<v>\d)\.flac', prefer=['4', '3', '5', '2'])],
        'ring', step=3, length=(1.6, 1.0), loop=0.3, xf=0.1, floor=(6.0, 15.0)),
    inst('hand_chimes', 'Hand chimes', [part('vcsl', VCSL_I + 'Hand Chimes/', r'sus_NOTE_r01_main\.wav')],
         'ring', step=4, length=(3.0, 2.4), loop=0.5, xf=0.2, floor=(1.5, 3.0)),
    inst('balafon', 'Balafon (West African xylophone), traditional mallets', [
        part('vcsl', VCSL_I + 'Balafon/Traditional Mallet/', r'EthnicXylo_tradM_NOTE_vl(?P<v>\d)_rr1_Mid\.wav', vel=['2'])],
        'once', step=3, length=(1.0, 0.7)),
    # World.
    inst('erhu', 'Erhu', [part('erhu', 'Samples/sus/', r'erhu_NOTE_sus_rr1\.wav')],
         'sus', step=4, loop=0.8, xf=0.28),
    inst('dan_tranh', 'Dan tranh (Vietnamese zither)', [
        part('vcsl', VCSL_Z + 'Dan Tranh/Normal/', r'NOTE_(?P<v>mf|f|ff)_1\.wav', vel=['f'])],
        'ring', step=2, length=(2.6, 1.6), loop=0.4, xf=0.15, floor=(2.0, 6.0)),
    inst('didgeridoo', 'Didgeridoo, a held drone (C#2)', [
        part('vcsl', VCSL_A + 'Lip Aerophones/Didgeridoo/', r'Didgeridoo1_Sus2_Main\.wav', key=37)],
        'sus', step=1, loop=2.0, xf=0.3, tune=False, steady=14.0, start=(1.0, 2.0)),
    inst('pipes', 'Bagpipes (Squidpipes chanter)', [part('pipes', 'Samples/long_clean/', r'NOTE_long_clean\.wav')],
         'sus', step=3, loop=0.5, xf=0.18),
    # Film sounds.
    inst('bowed_cymbal', 'A cymbal played with a bow (its strongest tone F#5)', [
        part('vcsl', VCSL_I + 'Suspended Cymbal 1/', r'susCymb1_bow_17\.wav', key=78)],
        'ring', step=1, length=(6.0, 6.0), loop=0.6, xf=0.25, tune=False, floor=(1.0, 1.0)),
    # Voices.
    inst('voice', 'A man singing "ah"', [part('vox', 'Samples/vowel_sustain/a/', r'vowel_a_NOTE\.wav')],
         'sus', step=3, loop=0.9, xf=0.3),
    # SpectMorph's singers: a soprano (Claudia), a tenor (Mirko) and a baritone (Sven), each on two vowels. Their notes
    # last about a second, so the loops are short.
    inst('soprano', 'A soprano (Claudia) singing "ah"', [part('smorph', 'claudia-ah/', r'claudia-ah-\d-(?P<m>\d+)\.flac')],
         'sus', step=2, loop=0.3, xf=0.1, start=(0.1, 0.4), steady=4.5),
    inst('soprano_oh', 'A soprano (Claudia) singing "oh"', [part('smorph', 'claudia-oh/', r'claudia-oh-\d-(?P<m>\d+)\.flac')],
         'sus', step=2, loop=0.3, xf=0.1, start=(0.1, 0.4), steady=4.5),
    inst('tenor', 'A tenor (Mirko) singing "ah"', [part('smorph', 'mirko-ah/', r'mirko-ah-(?P<m>\d+)\.flac')],
         'sus', step=2, loop=0.6, xf=0.2, start=(0.15, 0.45)),
    inst('tenor_oh', 'A tenor (Mirko) singing "oh"', [part('smorph', 'mirko-oh/', r'mirko-oh-(?P<m>\d+)\.flac')],
         'sus', step=2, loop=0.6, xf=0.2, start=(0.15, 0.45)),
    inst('baritone', 'A baritone (Sven) singing "ah"', [part('smorph', 'sven-ah/', r'Sven-a-(?P<m>\d+)\.flac')],
         'sus', step=2, loop=0.8, xf=0.25, start=(0.2, 0.5)),
    inst('baritone_oh', 'A baritone (Sven) singing "oh"', [part('smorph', 'sven-oh/', r'Sven-o-(?P<m>\d+)\.flac')],
         'sus', step=2, loop=0.8, xf=0.25, start=(0.2, 0.5)),
    inst('clarinet_bass', 'Bass clarinet (University of Iowa)', [
        part('smorph', 'bass-clarinet/', r'BCl_ff-(?P<m>\d+)-\w+\.flac')], 'sus', step=3, loop=0.6, xf=0.2),
    # Mallets and bells.
    inst('celesta', 'Celesta (a Mustel)', [part('celesta', '', r'(?P<m>\d{3})-[A-G]#?\d_rr1L\.wav')],
         'ring', step=3, length=(3.0, 1.6), loop=0.3, xf=0.1, floor=(3.0, 8.0)),
    inst('hang', 'Hang (a handpan) tuned in D minor', [part('hang', 'samples/', r'NOTE_01\.flac')],
         'ring', step=1, length=(1.8, 1.5), loop=0.4, xf=0.15, floor=(2.0, 4.0)),
    inst('carillon', 'The Westerkerk carillon, Amsterdam (bells by the Hemony brothers)', [
        part('carillon', '', r'(?P<m>\d{3})\.flac', base=1, cents=-30.0)],
        'ring', step=3, tune='prime', length=(6.0, 3.0), loop=0.8, xf=0.3, floor=(1.0, 3.0)),
    # World.
    inst('dizi', 'Dizi (a bamboo flute in G), its membrane buzzing', [
        part('dizi', 'dizi-repository/', r'[A-G]#?\d/(?:standard/)?NOTE_with_membrane\.wav', hi=101)],
        'sus', step=2, loop=0.6, xf=0.2),
]

BLENDS = [
    blend('brass_section', 'Trumpet, horn and trombone together',
          [('trumpet', 55, 127, 0.0), ('horn', 40, 74, -2.0), ('trombone', 0, 66, -2.0)]),
    blend('low_brass', 'Trombone, tuba and horn together',
          [('trombone', 33, 127, 0.0), ('tuba', 0, 52, -1.0), ('horn', 36, 64, -3.0)]),
    # A choir: the baritone low, the tenor in the middle and the soprano high, two of them singing each note where
    # their ranges meet.
    blend('choir', 'A choir singing "ah": baritone, tenor and soprano together',
          [('baritone', 0, 59, 0.0), ('tenor', 45, 76, -1.0), ('soprano', 57, 127, 0.0)]),
    blend('choir_oh', 'A choir singing "oh": baritone, tenor and soprano together',
          [('baritone_oh', 0, 59, 0.0), ('tenor_oh', 45, 76, -1.0), ('soprano_oh', 57, 127, 0.0)]),
]

VD = 'Samples/mid/'
SW = 'Samples/'
HITS = [
    # Virtuosity Drums, the mid microphones: an acoustic kit.
    hits('vd_kick', 'Kick', 'vd', VD + 'kick/', r'mid_kick_snoff_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['2', '3', '4'], takes=['1', '2'], length=0.7),
    hits('vd_snare', 'Snare', 'vd', VD + 'snare/', r'mid_snare_center_vl(?P<v>\d+)\.flac',
         layers=[['11', '12'], ['21', '22'], ['29', '30'], ['35', '36']], length=0.8),
    hits('vd_rim', 'Snare rim shot', 'vd', VD + 'snare/', r'mid_snare_rimshot_vl(?P<v>\d+)\.flac',
         layers=[['7', '8'], ['11', '12']], length=0.9),
    hits('vd_stick', 'Side stick', 'vd', VD + 'snare/', r'mid_snare_crossstick_vl(?P<v>\d+)\.flac',
         layers=[['7', '8'], ['15', '16']], length=0.35),
    hits('vd_hat', 'Closed hi-hat', 'vd', VD + 'hh/', r'mid_hh_closed_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['2', '4'], takes=['1', '2'], length=0.45),
    hits('vd_hat_open', 'Open hi-hat', 'vd', VD + 'hh/', r'mid_hh_open_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['2', '3'], takes=['1'], length=1.4),
    hits('vd_hat_pedal', 'Pedal hi-hat', 'vd', VD + 'hh/', r'mid_hh_pedal_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['2', '3'], takes=['1'], length=0.45),
    hits('vd_tom_hi', 'High tom', 'vd', VD + 'htom/', r'mid_htom_center_vl(?P<v>\d+)\.flac',
         layers=[['9', '10'], ['15', '16']], length=1.0),
    hits('vd_tom_lo', 'Low tom', 'vd', VD + 'ltom/', r'mid_ltom_center_vl(?P<v>\d+)\.flac',
         layers=[['9', '10'], ['15', '16']], length=1.3),
    hits('vd_crash', 'Crash', 'vd', VD + 'crash/', r'mid_crash_crash_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['2', '3'], takes=['1'], length=3.0),
    hits('vd_ride', 'Ride', 'vd', VD + 'ride/', r'mid_ride_ride_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['2', '3'], takes=['1'], length=2.4),
    hits('vd_bell', 'Ride bell', 'vd', VD + 'ride/', r'mid_ride_bell_vl(?P<v>\d+)_rr(?P<r>\d+)\.flac',
         vel=['3'], takes=['1'], length=2.0),
    # Swirly Drums: a kit played with brushes.
    hits('sw_kick', 'Kick', 'sw', SW + 'marching_kick/', r'marching_kick_vl(?P<v>\d+)_rr(?P<r>\d+)_beater\.wav',
         vel=['5', '9'], takes=['1', '2'], length=0.8),
    hits('sw_snare', 'Brush snare', 'sw', SW + 'snare_main/', r'snare_hit_vl(?P<v>\d+)_rr(?P<r>\d+)_top\.wav',
         vel=['4', '8', '12'], takes=['1', '2'], length=0.7),
    hits('sw_swish', 'Brush swish', 'sw', SW + 'snare_stir/', r'stir_dl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['2'], takes=['1', '2'], length=1.4),
    hits('sw_hat', 'Closed hi-hat', 'sw', SW + 'hat_closed/', r'hh_closed_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['6', '12'], takes=['1', '2'], length=0.45),
    hits('sw_hat_open', 'Open hi-hat', 'sw', SW + 'hat_open/', r'hh_open_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['7', '14'], takes=['1'], length=1.4),
    hits('sw_hat_pedal', 'Pedal hi-hat', 'sw', SW + 'hat_foot/', r'hh_foot_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['9'], takes=['1', '2'], length=0.45),
    hits('sw_tom_floor', 'Floor tom', 'sw', SW + 'tom_floor/', r'tom_floor_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['6', '12'], takes=['1'], length=1.0),
    hits('sw_tom_lo', 'Low tom', 'sw', SW + 'tom_mlow/', r'tom_mlow_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['6', '12'], takes=['1'], length=0.9),
    hits('sw_tom_hi', 'High tom', 'sw', SW + 'tom_mhi/', r'tom_mhi_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['5', '10'], takes=['1'], length=0.8),
    hits('sw_ride', 'Ride', 'sw', SW + 'ride/', r'ride_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['8', '15'], takes=['1'], length=2.2),
    hits('sw_crash', 'Crash', 'sw', SW + 'crash/', r'crash_vl(?P<v>\d+)_rr(?P<r>\d+)\.wav',
         vel=['12'], takes=['1'], length=2.6),
    # VCSL percussion.
    hits('pc_tamb', 'Tambourine', 'vcsl', VCSL_I + 'Tambourine 1/', r'Tamb1_Hit_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['1', '2'], length=0.5),
    hits('pc_cowbell', 'Cowbell', 'vcsl', VCSL_I + 'Cowbells/', r'Cowbell1_Hit_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['2', '4'], length=0.5),
    hits('pc_bongo_hi', 'High bongo', 'vcsl', VCSL_M + 'Bongos/', r'BongoH_Hit1_v(?P<v>\d)_rr(?P<r>\d)_Mid\.wav',
         vel=['2', '3'], takes=['1', '2'], length=0.4),
    hits('pc_bongo_lo', 'Low bongo', 'vcsl', VCSL_M + 'Bongos/', r'BongoL_Hit1_v(?P<v>\d)_rr(?P<r>\d)_Mid\.wav',
         vel=['2', '3'], takes=['1', '2'], length=0.45),
    hits('pc_conga', 'Open conga', 'vcsl', VCSL_M + 'Conga/', r'Conga_HitN_v(?P<v>\d)_rr(?P<r>\d)_Sum\.wav',
         vel=['1', '2'], takes=['1'], length=0.6),
    hits('pc_conga_mute', 'Muted conga', 'vcsl', VCSL_M + 'Conga/', r'Conga_HitFM_v(?P<v>\d)_rr(?P<r>\d)_Sum\.wav',
         vel=['2'], takes=['1', '2'], length=0.3),
    hits('pc_claves', 'Claves', 'vcsl', VCSL_I + 'Claves/', r'Claves1_Hit_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['2', '3'], length=0.3),
    hits('pc_agogo_hi', 'High agogo', 'vcsl', VCSL_I + 'Agogo Bells/', r'Agogo_High_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['2', '3'], length=0.6),
    hits('pc_agogo_lo', 'Low agogo', 'vcsl', VCSL_I + 'Agogo Bells/', r'Agogo_Low_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['1', '2'], length=0.7),
    hits('pc_shaker', 'Shaker', 'vcsl', VCSL_I + 'Shaker, Small/', r'Mid_ShakerDouble_Down_rr(?P<r>\d)\.wav',
         takes=['1', '2'], length=0.3),
    hits('pc_cabasa', 'Cabasa', 'vcsl', VCSL_I + 'Cabasa/', r'Cabasa1_Hit_rr(?P<r>\d)_Mid\.wav',
         takes=['1', '2'], length=0.3),
    hits('pc_wood', 'Wood block', 'vcsl', VCSL_I + 'Woodblock/', r'wood_click_f_rr(?P<r>\d)\.wav',
         takes=['1', '2'], length=0.3),
    hits('pc_triangle', 'Open triangle', 'vcsl', VCSL_I + 'Triangles/', r'Triangle1_Hit_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['2'], length=2.4),
    hits('pc_triangle_mute', 'Muted triangle', 'vcsl', VCSL_I + 'Triangles/', r'Triangle1_HitM_v1_rr(?P<r>\d)_Mid\.wav',
         takes=['2', '4'], length=0.3),
    hits('pc_clap', 'Hand claps', 'vcsl', VCSL_I + 'Claps/', r'Clap_rr(?P<r>\d)\.wav',
         takes=['1', '2', '3'], length=0.4),
    hits('pc_cajon_a', 'Cajon, first stroke', 'vcsl', VCSL_I + 'Cajon/', r'Cajon_hit1_(?P<v>mp|f|fff)_rr(?P<r>\d)\.wav',
         vel=['mp', 'f'], takes=['1', '2'], length=0.5),
    hits('pc_cajon_b', 'Cajon, second stroke', 'vcsl', VCSL_I + 'Cajon/', r'Cajon_hit2_(?P<v>mp|f|fff)_rr(?P<r>\d)\.wav',
         vel=['mp', 'f'], takes=['1', '2'], length=0.5),
    hits('pc_timpani', 'Timpani', 'vcsl', VCSL_M + 'Timpani 1/Hit/', r'Timpani1_Hit_v(?P<v>\d)_rr(?P<r>\d)_Sum\.wav',
         vel=['2', '4'], takes=['1'], length=2.6),
    hits('pc_bass_drum', 'Concert bass drum', 'vcsl', VCSL_M + 'Bass Drum 1/', r'BDrumNew_hit_v(?P<v>\d)_rr(?P<r>\d)_Sum\.wav',
         vel=['5', '7'], takes=['1'], length=2.4),
    hits('pc_gong', 'Gong', 'vcsl', VCSL_I + 'Gong 1/', r'gong_(?P<v>mf|f)\.wav', vel=['f'], length=4.0),
    hits('pc_anvil', 'Anvil', 'vcsl', VCSL_I + 'Anvil/', r'Anvil_Hit1_v(?P<v>\d)_rr1_Mid\.wav',
         vel=['2', '3'], length=1.0),
    # The tabla's strokes (Sonic Pi's): the right drum (its head rings at 313 Hz) and the left one (its bass Ge settles at
    # 91 Hz after a slide down; its long ones ring 3 s; two bend up), and the two at once (Dha is Na with Ge, Dhin is Tin
    # with Ge).
    hits('tb_na', 'Tabla: Na', 'sonicpi', 'etc/samples/', r'tabla_na\.flac', length=0.6),
    hits('tb_tin', 'Tabla: Tin (Na left ringing)', 'sonicpi', 'etc/samples/', r'tabla_na_o\.flac', length=1.2),
    hits('tb_ta', 'Tabla: Ta', 'sonicpi', 'etc/samples/', r'tabla_tas(?P<r>\d)\.flac', takes=['1', '2', '3'], length=1.0),
    hits('tb_tun', 'Tabla: Tun', 'sonicpi', 'etc/samples/', r'tabla_tun(?P<r>\d)\.flac', takes=['1', '2', '3'],
         length=1.6),
    hits('tb_te', 'Tabla: Te', 'sonicpi', 'etc/samples/', r'tabla_te(?P<r>\d)\.flac', takes=['1', '2'], length=0.35),
    hits('tb_tit', 'Tabla: Tit', 'sonicpi', 'etc/samples/', r'tabla_te_ne\.flac', length=0.3),
    hits('tb_ke', 'Tabla: Ke', 'sonicpi', 'etc/samples/', r'tabla_ke(?P<r>\d)\.flac', takes=['1', '2', '3'], length=0.25),
    hits('tb_ge', 'Tabla: Ge', 'sonicpi', 'etc/samples/', r'tabla_ghe(?P<r>\d)\.flac', takes=['2', '3', '7'], length=2.2),
    hits('tb_ge_long', 'Tabla: Ge, ringing', 'sonicpi', 'etc/samples/', r'tabla_ghe(?P<r>\d)\.flac', takes=['5', '6'],
         length=3.0),
    hits('tb_ge_bent', 'Tabla: Ge, bent up', 'sonicpi', 'etc/samples/', r'tabla_ghe(?P<r>\d)\.flac', takes=['4', '8'],
         length=0.9),
    hits('tb_dha', 'Tabla: Dha', 'sonicpi', 'etc/samples/', r'tabla_na\.flac', mix=[('tabla_ghe2.flac', -2.0)], length=2.0),
    hits('tb_dhin', 'Tabla: Dhin', 'sonicpi', 'etc/samples/', r'tabla_na_o\.flac', mix=[('tabla_ghe3.flac', -2.0)],
         length=2.0),
]


# --- Fetching ---------------------------------------------------------------------------------------------------------

def where(lib):
    """Where a library's files come from: ('github', 'owner/repo'), or one of the other sources LIBS lists."""
    src = LIBS[lib][0]
    return ('github', src) if isinstance(src, str) else src


def get(url, timeout=120, headers=None):
    """The bytes at an address (four tries)."""
    for attempt in range(4):
        try:
            req = urllib.request.Request(url, headers={'User-Agent': 'lemon-jam-pack', **(headers or {})})
            with urllib.request.urlopen(req, timeout=timeout) as r:
                return r.read()
        except Exception as e:
            if attempt == 3:
                raise RuntimeError(f'{url}: {e}')
            time.sleep(2 + attempt * 3)


def save(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tmp = path + '.part'
    with open(tmp, 'wb') as f:
        f.write(data)
    os.replace(tmp, path)


def whole(cache, lib):
    """A zip or SoundFont library's one file, downloaded into the cache the first time."""
    kind, url = where(lib)[:2]
    path = os.path.join(cache, 'archives', f'{lib}.{kind}')
    if not os.path.exists(path):
        print(f'downloading {url}', flush=True)
        save(path, get(url, timeout=1800))
    return path


SF2 = {}


def sf2_of(path):
    """A SoundFont's samples ([{name, start, end, rate, key, link, type, file}]), and where its 16-bit sample data
    starts in the file and how many samples long it is."""
    if path in SF2:
        return SF2[path]
    with open(path, 'rb') as f:
        data = f.read()
    if data[:4] != b'RIFF' or data[8:12] != b'sfbk':
        raise ValueError(f'{path}: not a SoundFont')

    def chunks(off, end):
        while off + 8 <= end:
            size = struct.unpack_from('<I', data, off + 4)[0]
            yield data[off:off + 4], off + 8, size
            off += 8 + size + (size & 1)

    smpl = shdr = None
    for cid, off, size in chunks(12, len(data)):
        if cid == b'LIST':
            for sub, soff, ssize in chunks(off + 4, off + size):
                if data[off:off + 4] == b'sdta' and sub == b'smpl':
                    smpl = (soff, ssize // 2)
                elif data[off:off + 4] == b'pdta' and sub == b'shdr':
                    shdr = (soff, ssize)
    samples, seen = [], set()
    for i in range(shdr[1] // 46 - 1):  # the last record only ends the list
        r = data[shdr[0] + 46 * i:shdr[0] + 46 * (i + 1)]
        start, end, _loop_start, _loop_end, rate = struct.unpack_from('<5I', r, 20)
        link, kind = struct.unpack_from('<HH', r, 42)
        name = r[:20].split(b'\0')[0].decode('latin-1').strip()
        file = f"{r[40]:03d}-{re.sub(r'[^A-Za-z0-9#._-]+', '_', name)}.wav"
        if file in seen:
            file = f'{file[:-4]}_{i}.wav'
        seen.add(file)
        samples.append(dict(name=name, start=start, end=end, rate=rate, key=r[40], link=link, type=kind, file=file))
    SF2[path] = (samples, smpl)
    return SF2[path]


def sf2_wav(path, file):
    """One of a SoundFont's samples as a WAV file (a left sample with the right one of its pair)."""
    samples, (off, n) = sf2_of(path)
    s = next(s for s in samples if s['file'] == file)
    pcm = np.memmap(path, dtype='<i2', mode='r', offset=off, shape=(n,))
    x = np.array(pcm[s['start']:s['end']])
    if s['type'] & 4 and s['link'] < len(samples):
        r = samples[s['link']]
        y = np.array(pcm[r['start']:r['end']])
        k = min(len(x), len(y))
        x = np.stack([x[:k], y[:k]], axis=1)
    buf = io.BytesIO()
    sf.write(buf, x, s['rate'], format='WAV', subtype='PCM_16')
    return buf.getvalue()


NAMES = {}  # (library, a file's name here) -> its own name, for a library whose files are renamed


def tree(cache, lib):
    """The library's files: {path: size} (its listing kept in the cache)."""
    src = where(lib)
    if src[0] == 'github':
        repo = src[1]
        path = os.path.join(cache, 'trees', repo.replace('/', '__') + '.json')
        if not os.path.exists(path):
            save(path, get(f'https://api.github.com/repos/{repo}/git/trees/HEAD?recursive=1', timeout=60,
                           headers={'Accept': 'application/vnd.github+json'}))
        t = json.load(open(path, encoding='utf-8'))
        if t.get('truncated'):
            print(f'warning: the tree of {repo} is truncated', file=sys.stderr)
        return {e['path']: e.get('size', 0) for e in t['tree'] if e['type'] == 'blob'}
    if src[0] == 'archive.org':
        path = os.path.join(cache, 'trees', f'archive.org__{src[1]}.json')
        if not os.path.exists(path):
            save(path, get(f'https://archive.org/metadata/{src[1]}', timeout=60))
        out = {}
        for f in json.load(open(path, encoding='utf-8'))['files']:
            name = src[2](f['name']) if len(src) > 2 else f['name']
            if name:
                NAMES[(lib, name)] = f['name']
                out[name] = int(f.get('size', 0))
        return out
    if src[0] == 'zip':
        with zipfile.ZipFile(whole(cache, lib)) as z:
            return {i.filename: i.file_size for i in z.infolist() if not i.is_dir()}
    if src[0] == 'sf2':
        samples, _ = sf2_of(whole(cache, lib))
        # Not the right samples of stereo pairs (their left ones bring them), nor ones in a synth's ROM.
        return {s['file']: 2 * (s['end'] - s['start']) for s in samples if not s['type'] & 0x8002}
    raise ValueError(f'{lib}: no such source as {src[0]!r}')


def local(cache, lib, path):
    parts = path.split('/')
    if any(p in ('', '.', '..') or ':' in p or '\\' in p for p in parts):
        raise ValueError(f'{lib}: a path not kept in the cache: {path!r}')
    return os.path.join(cache, 'files', lib, *parts)


def download(cache, lib, path):
    dest = local(cache, lib, path)
    if os.path.exists(dest):
        return dest
    src = where(lib)
    if src[0] == 'github':
        data = get(f'https://raw.githubusercontent.com/{src[1]}/HEAD/' + urllib.parse.quote(path))
    elif src[0] == 'archive.org':
        data = get(f'https://archive.org/download/{src[1]}/' + urllib.parse.quote(NAMES.get((lib, path), path)),
                   timeout=300)
    elif src[0] == 'zip':
        with zipfile.ZipFile(whole(cache, lib)) as z:
            data = z.read(path)
    else:
        data = sf2_wav(whole(cache, lib), path)
    save(dest, data)
    return dest


# --- Choosing ---------------------------------------------------------------------------------------------------------

PC = {'c': 0, 'd': 2, 'e': 4, 'f': 5, 'g': 7, 'a': 9, 'b': 11}


def name_key(m, base=1):
    """The key a file's name gives, numbering octaves from `base` (1: C4 = 60)."""
    if m.groupdict().get('m'):
        return int(m.group('m'))
    n = m.group('n').lower()
    k = PC[n[0]] + (1 if n[1:] == '#' else -1 if n[1:] == 'b' else 0)
    return 12 * (int(m.group('o')) + base) + k


def matches(files, folder, rx):
    """The files in `folder` whose names `rx` matches (in its subfolders too if `rx` has a '/')."""
    out = []
    for path in files:
        if not path.startswith(folder):
            continue
        rest = path[len(folder):]
        if '/' in rest and '/' not in rx.pattern:
            continue
        m = rx.fullmatch(rest)
        if m:
            out.append((path, m))
    return out


def take_of(m):
    r = m.groupdict().get('r')
    return int(r) if r and r.isdigit() else 0


def sfz_regions(path):
    """An SFZ mapping's regions, each a dict of its opcodes over those of its <control> and <group> (enough for the
    plain mappings read here: no #include or #define)."""
    text = re.sub(r'//[^\n]*', '', open(path, encoding='utf-8', errors='replace').read())
    regions, control, group, cur = [], {}, {}, None
    for chunk in re.split(r'(<\w+>)', text):
        if chunk.startswith('<'):
            head = chunk[1:-1]
            if head == 'control':
                control = cur = {}
            elif head in ('global', 'master', 'group'):
                group = cur = {}
            elif head == 'region':
                cur = {}
                regions.append((dict(control), dict(group), cur))
            else:
                cur = None
            continue
        if cur is not None:
            for line in chunk.splitlines():
                for k, v in re.findall(r'(\w+)=(.*?)(?=\s+\w+=|\s*$)', line.strip()):
                    cur[k] = v.strip()
    return [{**c, **g, **r} for c, g, r in regions]


def sfz_key(v):
    """An SFZ key: a MIDI number or a note name (c4 = 60)."""
    if re.fullmatch(r'-?\d+', v):
        return int(v)
    m = re.fullmatch(NOTE, v)
    return name_key(m)


def choose_sfz(files, p, cache):
    """{key: [path per layer]} from an SFZ mapping: at each key, the recordings `p['at']`'s velocities play (notes
    where two of them play the same recording are left out)."""
    sfz = download(cache, p['lib'], p['sfz'])
    home = p['sfz'].rsplit('/', 1)[0] + '/' if '/' in p['sfz'] else ''
    regions = {}
    for r in sfz_regions(sfz):
        if 'sample' not in r:
            continue
        path = home + (r.get('default_path', '') + r['sample']).replace('\\', '/')
        if path not in files or not path.startswith(p['dir']) or not p['rx'].fullmatch(path.rsplit('/', 1)[-1]):
            continue
        key = sfz_key(r.get('pitch_keycenter', r.get('key', '60')))
        regions.setdefault(key, []).append((int(r.get('lovel', 1)), int(r.get('hivel', 127)), path))
    out = {}
    for key, regs in regions.items():
        layer = [next((path for lo, hi, path in regs if lo <= v <= hi), None) for v in p['at']]
        if None not in layer and len(set(layer)) == len(layer):
            out[key] = layer
    return out


def choose_part(files, p, cache):
    """{name key: [path per layer]} for the notes that have every layer wanted."""
    if p['sfz']:
        return choose_sfz(files, p, cache)
    if p['key'] is not None:
        found = sorted(path for path, _ in matches(files, p['dir'], p['rx']))
        return {p['key']: found[:1]} if found else {}
    notes = {}
    for path, m in matches(files, p['dir'], p['rx']):
        notes.setdefault(name_key(m), []).append((path, m))
    out = {}
    for key, entries in notes.items():
        entries.sort(key=lambda e: (take_of(e[1]), e[0]))
        v = lambda e: e[1].groupdict().get('v')
        if p['vel']:
            layer = []
            for token in p['vel']:
                found = [e for e in entries if v(e) == token]
                if not found:
                    break
                layer.append(found[0][0])
            if len(layer) == len(p['vel']):
                out[key] = layer
        elif p['prefer']:
            for token in p['prefer']:
                found = [e for e in entries if v(e) == token]
                if found:
                    out[key] = [found[0][0]]
                    break
        else:
            out[key] = [entries[0][0]]
    return out


def spaced(keys, step):
    """Keys at least `step` apart, from the lowest, keeping the highest too."""
    keys = sorted(keys)
    out = []
    for k in keys:
        if not out or k - out[-1] >= step:
            out.append(k)
    if keys and out[-1] != keys[-1]:
        if keys[-1] - out[-1] >= max(2, step // 2):
            out.append(keys[-1])
        else:
            out[-1] = keys[-1]
    return out


def choose_hits(files, h):
    """[[path per take] per layer]."""
    found = matches(files, h['dir'], h['rx'])
    def get(v, r):
        for path, m in found:
            if (v is None or m.groupdict().get('v') == v) and (r is None or m.groupdict().get('r') == r):
                return path
        raise LookupError(f"{h['id']}: no file for velocity {v}, take {r}")
    if h['layers']:
        return [[get(v, None) for v in layer] for layer in h['layers']]
    vels = h['vel'] or [None]
    takes = h['takes'] or [None]
    return [[get(v, r) for r in takes] for v in vels]


def plan(cache):
    """What each instrument and piece uses (before the pitches are known: split parts keep all their notes)."""
    out = {'inst': {}, 'hits': {}}
    for spec in INSTRUMENTS:
        parts = []
        for p in spec['parts']:
            files = tree(cache, p['lib'])
            notes = choose_part(files, p, cache)
            if not notes:
                raise SystemExit(f"{spec['id']}: nothing matches in {p['lib']}:{p['dir']}")
            split = len(spec['parts']) > 1
            keys = sorted(notes) if split else spaced(notes, spec['step'])
            parts.append({k: notes[k] for k in keys})
        out['inst'][spec['id']] = parts
    for h in HITS:
        out['hits'][h['id']] = choose_hits(tree(cache, h['lib']), h)
    return out


def show(files, folder, n=14):
    """Some files in `folder`, or, when it has none, the folders beside it."""
    inside = sorted({p[len(folder):] for p in files if p.startswith(folder) and '/' not in p[len(folder):]})
    if inside:
        for name in inside[:n]:
            print('      ' + name)
        if len(inside) > n:
            print(f'      ... {len(inside)} files')
        return
    parent = folder.rstrip('/').rsplit('/', 1)[0] + '/' if '/' in folder.rstrip('/') else ''
    dirs = sorted({p[len(parent):].split('/')[0] for p in files if p.startswith(parent) and '/' in p[len(parent):]})
    print(f'      no files; folders in {parent!r}: {dirs[:40]}')


def check(cache):
    """Which parts and pieces find their recordings."""
    bad = 0
    for spec in INSTRUMENTS:
        for p in spec['parts']:
            files = tree(cache, p['lib'])
            notes = choose_part(files, p, cache)
            keys = sorted(notes)
            print(f"{spec['id']:14} {len(notes):3d} notes {keys[:1]}..{keys[-1:]}  {p['lib']}:{p['dir']}")
            if not notes:
                bad += 1
                show(files, p['dir'])
    for h in HITS:
        files = tree(cache, h['lib'])
        try:
            layers = choose_hits(files, h)
            print(f"{h['id']:14} {[len(l) for l in layers]}  {h['lib']}:{h['dir']}")
        except LookupError as e:
            bad += 1
            print(f"{h['id']:14} {e}")
            show(files, h['dir'])
    print(f'{bad} not found')


def fetch(cache):
    p = plan(cache)
    jobs = []
    for spec in INSTRUMENTS:
        for part_spec, notes in zip(spec['parts'], p['inst'][spec['id']]):
            for paths in notes.values():
                jobs += [(part_spec['lib'], path) for path in paths]
    for h in HITS:
        for layer in p['hits'][h['id']]:
            jobs += [(h['lib'], path) for path in layer]
        jobs += [(h['lib'], h['dir'] + other) for other, _ in h['mix']]
    for lib, (repo, *_rest) in LIBS.items():
        files = tree(cache, lib)
        for name in ('LICENSE', 'LICENSE.md', 'LICENSE.txt', 'license', 'license.txt', 'README.md', 'readme.txt', 'README.txt'):
            if name in files:
                jobs.append((lib, name))
    jobs = sorted(set(jobs))
    size = sum(tree(cache, lib).get(path, 0) for lib, path in jobs)
    print(f'{len(jobs)} files, {size / 1e6:.0f} MB')
    done = 0
    with cf.ThreadPoolExecutor(8) as pool:
        futs = [pool.submit(download, cache, lib, path) for lib, path in jobs]
        for f in cf.as_completed(futs):
            f.result()
            done += 1
            if done % 50 == 0:
                print(f'  {done}/{len(jobs)}', flush=True)
    print('fetched')


# --- Sound ------------------------------------------------------------------------------------------------------------

def read(path):
    x, sr = sf.read(path, dtype='float64', always_2d=True)
    return x.mean(axis=1), sr


def hz_of(key):
    return 440.0 * 2.0 ** ((key - 69) / 12)


def onset(x, sr, db=-40.0):
    """Where the sound starts: the first sample within `db` of the loudest, unless that is only a room's hiss or a
    breath more than 0.2 s before the note (some recordings lead in with a second of it, which would play as a late
    note): then 10 ms before the first 10 ms within 30 dB of the loudest 10 ms."""
    a = np.abs(x)
    peak = a.max() if len(a) else 0.0
    if peak <= 0:
        return 0
    i = int(np.argmax(a > peak * 10 ** (db / 20)))
    w = max(1, int(0.01 * sr))
    n = len(x) // w
    if n >= 2:
        ms = np.mean(x[:n * w].reshape(n, w) ** 2, axis=1)
        j = int(np.argmax(ms > ms.max() * 10 ** (-30 / 10))) * w
        if j - i > int(0.2 * sr):
            i = j - w
    return max(0, i - int(0.002 * sr))


def resample(x, sr, to):
    if sr == to:
        return x.copy()
    n = len(x)
    pad = 1024
    N = 1 << int(math.ceil(math.log2(n + 2 * pad)))
    buf = np.zeros(N)
    buf[pad:pad + n] = x
    X = np.fft.rfft(buf)
    M = int(round(N * to / sr))
    K = min(len(X), M // 2 + 1)
    Y = np.zeros(M // 2 + 1, dtype=complex)
    Y[:K] = X[:K]
    t = max(1, int(K * 0.04))
    Y[K - t:K] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, t))
    y = np.fft.irfft(Y, n=M) * (M / N)
    p = int(round(pad * to / sr))
    return y[p:p + int(round(n * to / sr))]


def env_db(x, sr, win=0.03, hop=0.01):
    w, h = max(1, int(win * sr)), max(1, int(hop * sr))
    if len(x) <= w:
        return np.array([10 * math.log10(np.mean(x * x) + 1e-12)]), np.array([len(x) // 2])
    n = (len(x) - w) // h + 1
    idx = np.arange(n) * h
    c = np.concatenate([[0.0], np.cumsum(x * x)])
    e = (c[idx + w] - c[idx]) / w
    return 10 * np.log10(e + 1e-12), idx + w // 2


def biquad_gain(b, a, w):
    z = np.exp(-1j * w)
    return np.abs((b[0] + b[1] * z + b[2] * z * z) / (a[0] + a[1] * z + a[2] * z * z))


def heard(y, sr):
    """`y` weighted roughly as ears weigh loudness, as Lemon Jam's loudness test does (much as LUFS does): less of the
    deep bass (a 60 Hz high-pass), more of the presence range (+4 dB from 1.5 kHz)."""
    n = len(y)
    w = 2 * np.pi * np.fft.rfftfreq(n, 1.0 / sr) / sr
    w0, q = 2 * np.pi * 60.0 / sr, 0.7
    al, cw = math.sin(w0) / (2 * q), math.cos(w0)
    g = biquad_gain([(1 + cw) / 2, -(1 + cw), (1 + cw) / 2], [1 + al, -2 * cw, 1 - al], w)
    A = 10 ** (4.0 / 40)
    w0 = 2 * np.pi * 1500.0 / sr
    al, cw = math.sin(w0) / 2 * math.sqrt(2), math.cos(w0)
    sa = 2 * math.sqrt(A) * al
    g = g * biquad_gain([A * ((A + 1) + (A - 1) * cw + sa), -2 * A * ((A - 1) + (A + 1) * cw), A * ((A + 1) + (A - 1) * cw - sa)],
                        [(A + 1) - (A - 1) * cw + sa, 2 * ((A - 1) - (A + 1) * cw), (A + 1) - (A - 1) * cw - sa], w)
    return np.fft.irfft(np.fft.rfft(y) * g, n)


def heard_db(y, sr, lp):
    """How loud a note sounds, dB: a held note's loop (`lp`: its start, end and fade), else its loudest 300 ms (three
    100 ms windows) in its first 1.2 s, as weighted by `heard`."""
    if lp and lp[2] == 0.0:
        seg = heard(y[:lp[1] + int(0.1 * sr)], sr)[lp[0]:lp[1]]
        return 10 * math.log10(float(np.mean(seg * seg)) + 1e-18)
    seg = heard(y[:int(1.2 * sr)], sr)
    win = int(0.1 * sr)
    p = sorted((float(np.mean(seg[k:k + win] ** 2)) for k in range(0, max(1, len(seg) - win), win // 2)), reverse=True)
    return 10 * math.log10(float(np.mean(p[:3])) + 1e-18)


def cmnd(frame, tmax):
    """YIN's cumulative mean normalised difference of `frame` for lags 0..tmax."""
    W = len(frame) - tmax
    x0 = frame[:W]
    c = np.concatenate([[0.0], np.cumsum(frame * frame)])
    lags = np.arange(tmax + 1)
    et = c[lags + W] - c[lags]
    cross = np.correlate(frame[:W + tmax], x0, mode='valid')
    d = np.dot(x0, x0) + et - 2 * cross
    d[0] = 0
    out = np.ones(tmax + 1)
    cs = np.cumsum(d[1:])
    out[1:] = d[1:] * lags[1:] / np.maximum(cs, 1e-12)
    return out


def pitch(x, sr, key):
    """How far the recording sounds from `key`: (octaves, cents, clarity: lower is clearer). Measured on slices of its
    steady part (each slice's octave the highest that is a true period); the octave most slices find, the median of
    their tuning in it."""
    lowest = hz_of(key - 12.5)
    tmax = int(sr / lowest) + 2
    need = 4096 + tmax
    if len(x) < need:
        return 0, 0.0, 1.0
    e, centres = env_db(x, sr)
    first = min(max(int(0.08 * sr), int(centres[int(np.argmax(e))])), len(x) - need)
    last = min(len(x) - need, first + int(1.2 * sr))
    found = []
    for start in np.linspace(first, last, 9).astype(int):
        frame = x[start:start + need]
        if 10 * math.log10(float(np.mean(frame * frame)) + 1e-18) < e.max() - 35:
            continue
        cm = cmnd(frame, tmax)
        best = []
        for off in (24, 12, 0, -12):
            f = hz_of(key + off)
            tau = sr / f
            if tau < 3 or tau > tmax - 2:
                continue
            lo, hi = max(2, int(tau / 1.06)), min(tmax - 1, int(tau * 1.06) + 1)
            j = lo + int(np.argmin(cm[lo:hi + 1]))
            if j in (lo, hi):
                # Its dip lies further off (a recording sung, or resampled, a tone from its name): look 2.5 keys
                # either way, and give this octave up if it is still not there.
                lo, hi = max(2, int(tau / 1.16)), min(tmax - 1, int(tau * 1.16) + 1)
                j = lo + int(np.argmin(cm[lo:hi + 1]))
                if j in (lo, hi):
                    continue
            a, b, c3 = cm[j - 1], cm[j], cm[j + 1]
            den = a - 2 * b + c3
            shift = 0.5 * (a - c3) / den if abs(den) > 1e-12 else 0.0
            t = j + max(-1.0, min(1.0, shift))
            best.append((off // 12, 1200 * math.log2((sr / t) / f), float(cm[j])))
        if best:
            clear = [c for c in best if c[2] < 0.15]
            found.append(clear[0] if clear else min(best, key=lambda c: c[2]))
    if not found:
        return 0, 0.0, 1.0
    octs = [f[0] for f in found if f[2] < 0.3] or [f[0] for f in found]
    o = max(set(octs), key=octs.count)
    same = [f for f in found if f[0] == o]
    return o, float(np.median([f[1] for f in same])), float(np.median([f[2] for f in same]))


def prime(x, sr, key, span=70.0):
    """How far a bell's strike note sounds from `key`, in cents: its prime partial, the strongest peak within `span`
    cents of `key` in its first second (a pitch finder hears the hum an octave down, or the tierce a minor third up).
    None if no peak there stands 15 dB above its surroundings."""
    seg = x[int(0.05 * sr):int(1.05 * sr)]
    if len(seg) < 2048:
        return None
    n = 1 << int(np.ceil(np.log2(len(seg) * 4)))
    mag = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n))
    freqs = np.fft.rfftfreq(n, 1.0 / sr)
    f0 = hz_of(key)
    band = np.nonzero((freqs > f0 * 2 ** (-span / 1200)) & (freqs < f0 * 2 ** (span / 1200)))[0]
    near = np.nonzero((freqs > f0 * 2 ** (-2 / 12)) & (freqs < f0 * 2 ** (2 / 12)))[0]
    if len(band) < 3:
        return None
    i = int(band[int(np.argmax(mag[band]))])
    if i in (band[0], band[-1]) or 20 * math.log10(mag[i] / (float(np.median(mag[near])) + 1e-12)) < 15:
        return None
    a, b, c = np.log(mag[i - 1:i + 2] + 1e-12)
    den = a - 2 * b + c
    p = 0.5 * (a - c) / den if abs(den) > 1e-12 else 0.0
    return 1200 * math.log2((i + max(-1.0, min(1.0, p))) * sr / n / f0)


def xcorr(seg, ref):
    """np.correlate(seg, ref, 'valid'), by FFT."""
    N = 1 << int(math.ceil(math.log2(len(seg) + len(ref))))
    c = np.fft.irfft(np.fft.rfft(seg, N) * np.conj(np.fft.rfft(ref, N)), N)
    return c[:len(seg) - len(ref) + 1]


def ncc_best(y, s, e_lo, e_hi, W):
    """The frame in e_lo..e_hi whose surroundings best match those of frame s, and how well (-1..1)."""
    ref = y[s - W:s + W]
    seg = y[e_lo - W:e_hi + W]
    num = xcorr(seg, ref)
    sq = np.concatenate([[0.0], np.cumsum(seg * seg)])
    win = sq[2 * W:] - sq[:-2 * W]
    den = np.sqrt(np.maximum(win[:len(num)], 1e-18) * max(np.dot(ref, ref), 1e-18))
    score = num / den
    k = int(np.argmax(score))
    return e_lo + k, float(score[k])


def crossfade(a, b):
    """Mixes `a` into `b` keeping the level steady for signals as alike as these are."""
    n = len(a)
    c = float(np.dot(a, b) / math.sqrt(max(np.dot(a, a) * np.dot(b, b), 1e-18)))
    c = max(0.0, min(1.0, c))
    t = (np.arange(n) + 0.5) / n
    w2 = 0.5 - 0.5 * np.cos(np.pi * t)
    w1 = -c * w2 + np.sqrt(np.maximum(0.0, c * c * w2 * w2 - w2 * w2 + 1.0))
    return a * w1 + b * w2


def fade_out(y, secs, sr):
    n = min(len(y), max(1, int(secs * sr)))
    y[len(y) - n:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, n))
    return y


def fade_in(y, sr):
    n = min(len(y), max(1, int(0.0005 * sr)))
    y[:n] *= np.linspace(0, 1, n)
    return y


def once(y, sr, length):
    """A note or hit played through: kept for `length` seconds at most, its silent end cut, its last part faded."""
    n = min(len(y), int(length * sr))
    y = y[:n].copy()
    e, centres = env_db(y, sr)
    alive = np.where(e > e.max() - 60)[0]
    if len(alive):
        end = min(n, int(centres[alive[-1]]) + int(0.03 * sr))
        y = y[:max(end, int(0.02 * sr))]
    return fade_out(fade_in(y, sr), min(0.3 * len(y) / sr, 0.8), sr), None


def dip(y, s, end, X):
    """How far the loop s..end, its end crossfaded into the part before s as it will play, falls below its usual level
    somewhere (its quietest twelfth against the median one), dB."""
    X = min(X, int(0.45 * (end - s)), s - 8)
    seg = y[s:end].copy()
    seg[len(seg) - X:] = crossfade(seg[len(seg) - X:], y[s - X:s])
    edges = np.linspace(0, len(seg), 13).astype(int)
    lv = [10 * math.log10(float(np.mean(seg[a:b] ** 2)) + 1e-18) for a, b in zip(edges[:-1], edges[1:])]
    return float(np.median(lv) - min(lv))


def sus(y, sr, hz, loop, xf, steady=7.0, start=(0.15, 0.7)):
    """Loops the steady part of a held note (the part at most `steady` dB below its loudest): (samples up to the loop's
    end, (start, end, 0 dB/s, match)), or None when its steady part is too short. Tries loops from 0.75 to 1.35 times
    `loop` long, starting `start` seconds in (later in a note that swells slowly), and takes the one whose ends match
    best, less for each dB past 3 that it dips somewhere (a falter in the playing, or a crossfade whose two sides a
    vibrato has put out of step), which would sound each time round."""
    n = len(y)
    e, centres = env_db(y, sr)
    above = np.where(e >= e.max() - steady)[0]
    a_end, r_start = int(centres[above[0]]), int(centres[above[-1]])
    P = sr / hz
    W = int(max(2 * P, 0.03 * sr))
    X = int(xf * sr)
    s_lo = max(int(start[0] * sr), a_end + int(0.06 * sr), X + W + 8)
    room = r_start - int(1.5 * P) - W - 8
    L0 = int(loop * sr)
    best = None
    for L in np.linspace(0.75 * L0, 1.35 * L0, 13).astype(int):
        # (A note that swells slowly starts its loop later.)
        s_hi = min(max(int(start[1] * sr), s_lo + int(0.3 * sr)), room - L)
        if s_hi < s_lo:
            continue
        for s in np.linspace(s_lo, s_hi, 5).astype(int):
            end, score = ncc_best(y, s, s + L - int(1.5 * P), s + L + int(1.5 * P), W)
            value = score - 0.04 * max(0.0, dip(y, s, end, X) - 3.0)
            if best is None or value > best[3]:
                best = (int(s), end, score, value)
    if best is None:
        L = min(room - s_lo, int(1.35 * L0))
        if L < int(0.15 * sr):
            return None
        end, score = ncc_best(y, s_lo, s_lo + L - int(1.5 * P), s_lo + L + int(1.5 * P), W)
        best = (s_lo, end, score, score)
    s, end, score, _ = best
    X = min(X, int(0.45 * (end - s)), s - 8)
    out = y[:end].copy()
    # A loop whose level drifts (a note that swells or fades as it is held) would pump each time round: its level is
    # ramped against the drift, the slope of a line through its level (so a reed's beating or a voice's vibrato,
    # which come and go, do not count), by 6 dB across the loop at most.
    hop = max(int(0.02 * sr), int(2 * P))
    at = np.arange(s, end - hop, hop)
    if len(at) >= 4:
        db = np.array([10 * math.log10(float(np.mean(y[i:i + hop] ** 2)) + 1e-18) for i in at])
        db = np.maximum(db, db.max() - 30.0)
        rise = max(-6.0, min(6.0, float(np.polyfit((at - s) / (end - s), db, 1)[0])))
        if abs(rise) > 1.0:
            out[s:end] *= 10 ** (-rise / 20 * np.arange(end - s) / (end - s))
    out[end - X:end] = crossfade(out[end - X:end], y[s - X:s])
    return fade_in(out, sr), (s, end, 0.0, score)


def ring(y, sr, hz, length, loop, xf, least):
    """A ringing note kept for `length` seconds, its last part looping evened out, to be faded on by the player at the
    rate it was fading: (samples, (start, end, dB/s, match)). A note that has died away by then plays through."""
    n = min(len(y), int(length * sr))
    y = y[:n]
    e, centres = env_db(y, sr)
    tail = e[centres > n - 0.12 * sr]
    if len(tail) == 0 or tail.mean() < e.max() - 52 or n < int(0.4 * sr):
        return once(y, sr, length)
    sel = centres > n * 0.4
    slope = np.polyfit(centres[sel] / sr, e[sel], 1)[0] if sel.sum() >= 4 else -6.0
    fade = float(min(60.0, max(least, -slope)))
    P = sr / hz
    W = int(max(2 * P, 0.02 * sr))
    X0 = int(xf * sr)
    L0 = int(loop * sr)
    flat = y * 10 ** (fade * (np.arange(n) / sr - n / sr) / 20)
    best = None
    for L in np.linspace(0.8 * L0, 1.3 * L0, 11).astype(int):
        s = n - L - int(1.5 * P) - W - 2
        if s - X0 - W < int(0.1 * sr):
            continue
        end, score = ncc_best(flat, s, s + L - int(1.5 * P), s + L + int(1.5 * P), W)
        if best is None or score > best[2]:
            best = (int(s), end, score)
    if best is None:
        return once(y, sr, length)
    s, end, score = best
    flat = flat * 10 ** (-fade * (s / sr - n / sr) / 20)   # at the level the recording has where the loop starts
    X = min(X0, int(0.45 * (end - s)), s - 8)
    out = y[:end].copy()
    out[s:end] = flat[s:end]
    out[end - X:end] = crossfade(flat[end - X:end], flat[s - X:s])
    return fade_in(out, sr), (s, end, fade, score)


def by_key(pair, key):
    """`pair` (the value at key 36, at key 96) at `key`."""
    a, b = pair
    t = min(1.0, max(0.0, (key - 36) / 60))
    return a + (b - a) * t


def lengths(spec, key):
    return by_key(spec['length'], key)


# --- Packing ----------------------------------------------------------------------------------------------------------

def vel_ranges(n):
    return {1: [(0, 127)], 2: [(0, 72), (73, 127)], 3: [(0, 48), (49, 88), (89, 127)],
            4: [(0, 40), (41, 72), (73, 100), (101, 127)]}[n]


def zones_for(roots):
    """(root, lo, hi) for each root: the keys nearer it than its neighbours."""
    out = []
    for i, r in enumerate(roots):
        lo = 0 if i == 0 else (roots[i - 1] + r) // 2 + 1
        hi = 127 if i == len(roots) - 1 else (r + roots[i + 1]) // 2
        out.append((r, lo, hi))
    return out


def write_flac(path, y, sr):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    data = np.clip(np.round(y * 32767.0), -32768, 32767).astype(np.int16)
    sf.write(path, data, sr, format='FLAC', subtype='PCM_16', compression_level=1.0)


def pack(cache, repo):
    p = plan(cache)
    out_dir = os.path.join(repo, 'plugins', 'lemon-jam', 'samples')
    # The recordings written last time go first (they are all FLAC files one folder down).
    if os.path.isdir(out_dir):
        for d in os.listdir(out_dir):
            sub = os.path.join(out_dir, d)
            if os.path.isdir(sub):
                for f in os.listdir(sub):
                    if f.endswith('.flac'):
                        os.remove(os.path.join(sub, f))
                if not os.listdir(sub):
                    os.rmdir(sub)
    recs = []      # (relative path, key, start, end, fade)
    insts = {}     # id -> (title, [(rec, lo, hi, vlo, vhi, gain)])
    report = []
    for spec in INSTRUMENTS:
        sid = spec['id']
        # Every note of every part: its true key (the octave numbering found from the pitch), tuning and files.
        notes = []
        for pi, (part_spec, chosen) in enumerate(zip(spec['parts'], p['inst'][sid])):
            # The name's key in the numbering given (or C4 = 60), then the octaves the recordings sound away from it:
            # the folder's numbering when it was not given (most notes agree), else 0.
            named = 12 * ((part_spec['base'] or 1) - 1)
            loaded = {}
            votes = []
            for key, paths in chosen.items():
                audio = [read(local(cache, part_spec['lib'], path)) for path in paths]
                loaded[key] = (paths, audio)
                x, sr = audio[-1]
                x = x[onset(x, sr):]
                votes.append(pitch(x, sr, key + named))
            octs = [v[0] for v in votes if v[2] < 0.3]
            off = 0 if part_spec['base'] is not None else (max(set(octs), key=octs.count) if octs else 0)
            for (key, (paths, audio)), v in zip(loaded.items(), votes):
                true = key + named + 12 * off
                if spec['tune'] == 'prime':
                    x, sr = audio[-1]
                    c = prime(x[onset(x, sr):], sr, true + part_spec['cents'] / 100)
                    clear = c is not None
                    cents = part_spec['cents'] + (c if clear else 0.0)
                    v = (off, cents, 0.0 if clear else 1.0)
                else:
                    clear = v[2] < 0.3 and v[0] == off
                    cents = v[1] if spec['tune'] and clear else part_spec['cents']
                # A note half a key or more from its name (played out of tune, or named wrong) goes under the key it
                # is nearest to.
                moved = round(cents / 100)
                if moved:
                    true += moved
                    cents -= 100 * moved
                    report.append(f"  ~ {sid}: {os.path.basename(paths[0])} sounds {v[1]:+.0f} cents from its name; "
                                  f"it is key {true}")
                if v[0] != off and v[2] < 0.15:
                    report.append(f"  ! {sid}: {os.path.basename(paths[0])} sounds {12 * (v[0] - off):+d} keys off")
                if part_spec['lo'] <= true <= part_spec['hi']:
                    notes.append((true, cents, paths, audio, pi))
            report.append(f"  {sid}: {part_spec['dir']} names are {named + 12 * off:+d} keys from C4 = 60")
        # Two recordings of one key (one moved there): the one in better tune.
        notes.sort(key=lambda n: (n[0], abs(n[1])))
        notes = [n for i, n in enumerate(notes) if i == 0 or n[0] != notes[i - 1][0]]
        if len(spec['parts']) > 1:
            keep = set(spaced([n[0] for n in notes], spec['step']))
            notes = [n for n in notes if n[0] in keep]
        # Each recording made ready: trimmed, resampled, looped (a note whose layers do not all loop is left out).
        made = []
        rate = spec['rate']
        for true, cents, paths, audio, pi in notes:
            row = []
            for layer, (x, sr) in enumerate(audio):
                x = x[onset(x, sr):]
                kind = spec['kind']
                hz = hz_of(true + cents / 100)
                keep_s = {'sus': 6.0, 'ring': lengths(spec, true) + 0.3, 'once': lengths(spec, true) + 0.1}[kind]
                y = resample(x[:int(keep_s * sr)], sr, rate)
                if kind == 'sus':
                    res = sus(y, rate, hz, spec['loop'], spec['xf'], spec['steady'], spec['start'])
                elif kind == 'ring':
                    res = ring(y, rate, hz, lengths(spec, true), spec['loop'], spec['xf'], by_key(spec['floor'], true))
                else:
                    res = once(y, rate, lengths(spec, true))
                if res is None:
                    break
                row.append(dict(key=true, cents=cents, layer=layer, layers=len(audio), y=res[0], lp=res[1],
                                src=paths[layer], part=pi, gain=0.0))
            if len(row) == len(audio):
                made += row
            else:
                report.append(f"  ! {sid}: {os.path.basename(paths[0])}: its steady part is too short to loop; left out")
        if not made:
            print('\n'.join(report))
            raise SystemExit(f'{sid}: none of its notes could be made')
        # Each one's loudness as ears hear it: a held note's loop, else its loudest 300 ms.
        for m in made:
            m['db'] = heard_db(m['y'], rate, m['lp'])
        # A split's parts brought to one level; then each note brought to within 1.5 dB of the line its velocity's
        # notes make across the keys (so the instrument plays evenly, a register louder than another as it was).
        top = [m for m in made if m['layer'] == m['layers'] - 1]
        if len(spec['parts']) > 1:
            overall = float(np.median([m['db'] for m in top]))
            for pi in range(len(spec['parts'])):
                mine = [m['db'] for m in top if m['part'] == pi]
                if mine:
                    for m in made:
                        if m['part'] == pi:
                            m['gain'] += overall - float(np.median(mine))
        # Velocity layers 6 dB apart (as recorded they can be 20 apart: the player's velocity curve adds the rest, the
        # layers' tone the difference in touch).
        count = max(m['layers'] for m in made)
        if count > 1:
            loud = float(np.median([m['db'] + m['gain'] for m in top]))
            for layer in range(count - 1):
                mine = [m['db'] + m['gain'] for m in made if m['layer'] == layer]
                adj = loud - 6.0 * (count - 1 - layer) - float(np.median(mine))
                for m in made:
                    if m['layer'] == layer:
                        m['gain'] += adj
        # The line a layer's notes make (level against key) is fitted so that a note far off it does not pull it (the
        # median of the slopes between pairs of notes: Theil-Sen), and it tilts by 1.4 dB an octave at most (a flute's
        # low notes, recorded 30 dB below its high ones, made playable).
        for layer in sorted({m['layer'] for m in made}):
            row = [m for m in made if m['layer'] == layer]
            if len(row) < 3:
                continue
            keys = np.array([m['key'] for m in row], dtype=float)
            lv = np.array([m['db'] + m['gain'] for m in row])
            slopes = [(lv[j] - lv[i]) / (keys[j] - keys[i])
                      for i in range(len(row)) for j in range(i + 1, len(row)) if keys[j] != keys[i]]
            slope = max(-0.12, min(0.12, float(np.median(slopes)))) if slopes else 0.0
            icpt = float(np.median(lv - slope * keys))
            for m, k, level in zip(row, keys, lv):
                over = level - (icpt + slope * k)
                if abs(over) > 1.5:
                    m['gain'] -= over - math.copysign(1.5, over)
        for m in made:
            m['y'] = m['y'] * 10 ** (m['gain'] / 20)
        peak = max(np.max(np.abs(m['y'])) for m in made)
        scale = 0.89 / max(peak, 1e-9)
        zones = []
        roots = sorted({m['key'] for m in made})
        spans = {r: (lo, hi) for r, lo, hi in zones_for(roots)}
        for m in made:
            true, layer, y, lp = m['key'], m['layer'], m['y'], m['lp']
            name = f'{sid}/{true:03d}-{layer + 1}.flac'
            write_flac(os.path.join(out_dir, *name.split('/')), y * scale, rate)
            start, end, fade, score = lp if lp else (0, 0, 0.0, 1.0)
            recs.append((name, true + m['cents'] / 100, start, end, fade))
            vlo, vhi = vel_ranges(m['layers'])[layer]
            lo, hi = spans[true]
            zones.append((len(recs) - 1, lo, hi, vlo, vhi, 0.0))
            loop = f'loop {(end - start) / rate:.2f}s match {score:.2f}' if lp else 'once'
            report.append(f'  {name}: key {true} {m["cents"]:+.0f}c {len(y) / rate:.2f}s {loop}'
                          + (f' fade {fade:.1f}dB/s' if fade else '')
                          + f' level {m["db"] + m["gain"] + 20 * math.log10(scale):.1f}dB'
                          + (f' (evened {m["gain"]:+.1f})' if abs(m['gain']) > 0.05 else '')
                          + f'  <- {os.path.basename(m["src"])}')
        insts[sid] = (spec['title'], zones)
    for b in BLENDS:
        zones = []
        for sid, lo, hi, gain in b['blend']:
            for rec, zlo, zhi, vlo, vhi, g in insts[sid][1]:
                a, z = max(lo, zlo), min(hi, zhi)
                if a <= z:
                    zones.append((rec, a, z, vlo, vhi, g + gain))
        insts[b['id']] = (b['title'], zones)
    hit_consts = []
    for h in HITS:
        layers = p['hits'][h['id']]
        made = []
        for layer in layers:
            row = []
            for path in layer:
                x, sr = read(local(cache, h['lib'], path))
                x = x[onset(x, sr, -35):]
                for other, db in h['mix']:
                    o, osr = read(local(cache, h['lib'], h['dir'] + other))
                    o = resample(o[onset(o, osr, -35):], osr, sr)
                    n = max(len(x), len(o))
                    x = np.pad(x, (0, n - len(x))) + 10 ** (db / 20) * np.pad(o, (0, n - len(o)))
                x = x[:int((h['length'] + 0.1) * sr)]
                y = resample(x, sr, h['rate'])
                y, _ = once(y, h['rate'], h['length'])
                row.append((y, path))
            made.append(row)
        # The loudest layer's attack at one loudness (the kits set each piece's level), its peaks below full scale.
        def attack_rms(y):
            # The loudest 50 ms: short hits and long ones alike.
            e, _ = env_db(y, h['rate'], win=0.05, hop=0.005)
            return 10 ** (float(e.max()) / 20)
        loud = max(attack_rms(y) for y, _ in made[-1])
        peak = max(np.max(np.abs(y)) for row in made for y, _ in row)
        scale = min(10 ** (-14 / 20) / loud, 0.97 / peak)
        first = len(recs)
        for li, row in enumerate(made):
            for ti, (y, path) in enumerate(row):
                name = f"{h['id']}/{li + 1}-{ti + 1}.flac"
                write_flac(os.path.join(out_dir, *name.split('/')), y * scale, h['rate'])
                recs.append((name, 60.0, 0, 0, 0.0))
                report.append(f"  {name}: {len(y) / h['rate']:.2f}s  <- {os.path.basename(path)}")
        hit_consts.append((h['id'], h['title'], first, len(made), len(made[0])))
    write_rs(repo, recs, insts, hit_consts)
    total = sum(os.path.getsize(os.path.join(out_dir, *r[0].split('/'))) for r in recs)
    print('\n'.join(report))
    print(f'{len(recs)} recordings, {total / 1e6:.2f} MB')
    sizes = {}
    for r in recs:
        sizes[r[0].split('/')[0]] = sizes.get(r[0].split('/')[0], 0) + os.path.getsize(os.path.join(out_dir, *r[0].split('/')))
    for k, v in sorted(sizes.items(), key=lambda kv: -kv[1]):
        print(f'  {k}: {v / 1e3:.0f} kB')


def write_rs(repo, recs, insts, hit_consts):
    lines = [
        '// Copyright (C) 2026 Samrat Dutta',
        '// SPDX-License-Identifier: GPL-3.0-or-later',
        '// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio',
        '',
        '//! The recordings the sampler plays and the instruments made of them. Written by `samples/pack.py` (do not edit',
        '//! by hand); where each recording comes from is in `samples/CREDITS.md`.',
        '',
        'use super::sampler::{Hits, Inst, Rec, Zone};',
        '',
        f'pub const COUNT: usize = {len(recs)};',
        '',
        'pub static RECS: [Rec; COUNT] = [',
    ]
    for name, key, start, end, fade in recs:
        lines.append(f'    Rec {{ flac: include_bytes!("../../samples/{name}"), key: {key:.2f}, start: {start}, end: {end}, '
                     f'fade: {fade:.2f} }},')
    lines.append('];')
    for sid, (title, zones) in insts.items():
        lines += ['', f'/// {title}.', f'pub static {sid.upper()}: Inst = Inst {{', f'    id: "{sid}",', '    zones: &[']
        for rec, lo, hi, vlo, vhi, gain in zones:
            lines.append(f'        Zone {{ rec: {rec}, lo: {lo}, hi: {hi}, vlo: {vlo}, vhi: {vhi}, gain: {gain:.1f} }},')
        lines += ['    ],', '};']
    lines += ['', '/// Every recorded instrument.', 'pub static INSTS: &[&Inst] = &[']
    lines += [f'    &{sid.upper()},' for sid in insts]
    lines.append('];')
    for hid, title, first, layers, takes in hit_consts:
        lines += ['', f'/// {title}: {layers} velocities, {takes} takes of each.',
                  f'pub const {hid.upper()}: Hits = Hits {{ first: {first}, layers: {layers}, takes: {takes}, tune: 0.0, gain: 0.0 }};']
    path = os.path.join(repo, 'plugins', 'lemon-jam', 'src', 'dsp', 'recs.rs')
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(lines) + '\n')


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--cache', required=True, help='a folder for the downloads')
    ap.add_argument('--repo', default=os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'),
                    help='the Lemon Studio checkout')
    ap.add_argument('step', choices=['check', 'plan', 'fetch', 'pack'])
    a = ap.parse_args()
    if a.step == 'check':
        check(a.cache)
    elif a.step == 'plan':
        p = plan(a.cache)
        for sid, parts in p['inst'].items():
            print(sid, [sorted(n) for n in parts])
        for hid, layers in p['hits'].items():
            print(hid, [[os.path.basename(x) for x in l] for l in layers])
    elif a.step == 'fetch':
        fetch(a.cache)
    else:
        pack(a.cache, os.path.abspath(a.repo))


if __name__ == '__main__':
    main()
