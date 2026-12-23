// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The recordings the sampler plays and the instruments made of them. Written by `samples/pack.py` (do not edit
//! by hand); where each recording comes from is in `samples/CREDITS.md`.

use super::sampler::{Hits, Inst, Rec, Zone};

pub const COUNT: usize = 504;

pub static RECS: [Rec; COUNT] = [
    Rec { flac: include_bytes!("../../samples/piano/022-1.flac"), key: 22.00, start: 75355, end: 93779, fade: 2.96 },
    Rec { flac: include_bytes!("../../samples/piano/022-2.flac"), key: 22.00, start: 79355, end: 93376, fade: 3.17 },
    Rec { flac: include_bytes!("../../samples/piano/027-1.flac"), key: 27.06, start: 80330, end: 92281, fade: 3.79 },
    Rec { flac: include_bytes!("../../samples/piano/027-2.flac"), key: 27.06, start: 77930, end: 93772, fade: 3.60 },
    Rec { flac: include_bytes!("../../samples/piano/033-1.flac"), key: 32.98, start: 81161, end: 93425, fade: 3.26 },
    Rec { flac: include_bytes!("../../samples/piano/033-2.flac"), key: 32.98, start: 81161, end: 94012, fade: 3.30 },
    Rec { flac: include_bytes!("../../samples/piano/039-1.flac"), key: 38.97, start: 71516, end: 92350, fade: 2.52 },
    Rec { flac: include_bytes!("../../samples/piano/039-2.flac"), key: 38.97, start: 78716, end: 92363, fade: 5.32 },
    Rec { flac: include_bytes!("../../samples/piano/045-1.flac"), key: 45.04, start: 67403, end: 88478, fade: 7.91 },
    Rec { flac: include_bytes!("../../samples/piano/045-2.flac"), key: 45.04, start: 70603, end: 88473, fade: 5.02 },
    Rec { flac: include_bytes!("../../samples/piano/050-1.flac"), key: 50.02, start: 71778, end: 84674, fade: 3.40 },
    Rec { flac: include_bytes!("../../samples/piano/050-2.flac"), key: 50.02, start: 71778, end: 84455, fade: 3.40 },
    Rec { flac: include_bytes!("../../samples/piano/054-1.flac"), key: 54.06, start: 68860, end: 81509, fade: 7.51 },
    Rec { flac: include_bytes!("../../samples/piano/054-2.flac"), key: 54.06, start: 60860, end: 81883, fade: 8.92 },
    Rec { flac: include_bytes!("../../samples/piano/058-1.flac"), key: 58.04, start: 65926, end: 78533, fade: 4.52 },
    Rec { flac: include_bytes!("../../samples/piano/058-2.flac"), key: 58.04, start: 61126, end: 78924, fade: 4.20 },
    Rec { flac: include_bytes!("../../samples/piano/062-1.flac"), key: 62.00, start: 62181, end: 75655, fade: 6.53 },
    Rec { flac: include_bytes!("../../samples/piano/062-2.flac"), key: 62.00, start: 54981, end: 75903, fade: 6.82 },
    Rec { flac: include_bytes!("../../samples/piano/066-1.flac"), key: 65.97, start: 52029, end: 72784, fade: 12.30 },
    Rec { flac: include_bytes!("../../samples/piano/066-2.flac"), key: 65.97, start: 60029, end: 72700, fade: 7.86 },
    Rec { flac: include_bytes!("../../samples/piano/070-1.flac"), key: 70.02, start: 57069, end: 69953, fade: 5.40 },
    Rec { flac: include_bytes!("../../samples/piano/070-2.flac"), key: 70.02, start: 49069, end: 69912, fade: 5.40 },
    Rec { flac: include_bytes!("../../samples/piano/074-1.flac"), key: 74.03, start: 54103, end: 66907, fade: 5.80 },
    Rec { flac: include_bytes!("../../samples/piano/074-2.flac"), key: 74.03, start: 51703, end: 66905, fade: 5.80 },
    Rec { flac: include_bytes!("../../samples/piano/078-1.flac"), key: 78.03, start: 43134, end: 63903, fade: 6.20 },
    Rec { flac: include_bytes!("../../samples/piano/078-2.flac"), key: 78.03, start: 46334, end: 63996, fade: 6.20 },
    Rec { flac: include_bytes!("../../samples/piano/084-1.flac"), key: 83.98, start: 46673, end: 59455, fade: 6.80 },
    Rec { flac: include_bytes!("../../samples/piano/084-2.flac"), key: 83.98, start: 38673, end: 59469, fade: 14.44 },
    Rec { flac: include_bytes!("../../samples/piano/090-1.flac"), key: 90.00, start: 35006, end: 54994, fade: 12.68 },
    Rec { flac: include_bytes!("../../samples/piano/090-2.flac"), key: 90.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piano/096-1.flac"), key: 96.02, start: 30536, end: 50535, fade: 26.97 },
    Rec { flac: include_bytes!("../../samples/piano/096-2.flac"), key: 96.02, start: 36136, end: 50553, fade: 10.51 },
    Rec { flac: include_bytes!("../../samples/piano/105-1.flac"), key: 105.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piano/105-2.flac"), key: 105.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piano/108-1.flac"), key: 107.98, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piano/108-2.flac"), key: 107.98, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/upright/024-1.flac"), key: 24.00, start: 63775, end: 79839, fade: 6.09 },
    Rec { flac: include_bytes!("../../samples/upright/031-1.flac"), key: 31.07, start: 67322, end: 81886, fade: 6.17 },
    Rec { flac: include_bytes!("../../samples/upright/036-1.flac"), key: 36.01, start: 60688, end: 81365, fade: 2.91 },
    Rec { flac: include_bytes!("../../samples/upright/043-1.flac"), key: 43.06, start: 64780, end: 77887, fade: 3.14 },
    Rec { flac: include_bytes!("../../samples/upright/048-1.flac"), key: 48.01, start: 56912, end: 74692, fade: 10.34 },
    Rec { flac: include_bytes!("../../samples/upright/055-1.flac"), key: 55.05, start: 51754, end: 70241, fade: 4.58 },
    Rec { flac: include_bytes!("../../samples/upright/060-1.flac"), key: 60.00, start: 53415, end: 67195, fade: 5.98 },
    Rec { flac: include_bytes!("../../samples/upright/067-1.flac"), key: 67.07, start: 49797, end: 62718, fade: 6.74 },
    Rec { flac: include_bytes!("../../samples/upright/072-1.flac"), key: 72.04, start: 46627, end: 59372, fade: 5.80 },
    Rec { flac: include_bytes!("../../samples/upright/079-1.flac"), key: 79.00, start: 38977, end: 54916, fade: 7.20 },
    Rec { flac: include_bytes!("../../samples/upright/084-1.flac"), key: 84.01, start: 34993, end: 51788, fade: 24.18 },
    Rec { flac: include_bytes!("../../samples/upright/091-1.flac"), key: 91.03, start: 28928, end: 47317, fade: 21.01 },
    Rec { flac: include_bytes!("../../samples/upright/096-1.flac"), key: 96.05, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harpsichord/026-1.flac"), key: 26.00, start: 50068, end: 59674, fade: 4.14 },
    Rec { flac: include_bytes!("../../samples/harpsichord/032-1.flac"), key: 32.00, start: 48402, end: 62623, fade: 5.53 },
    Rec { flac: include_bytes!("../../samples/harpsichord/036-1.flac"), key: 36.01, start: 52048, end: 61844, fade: 5.26 },
    Rec { flac: include_bytes!("../../samples/harpsichord/040-1.flac"), key: 40.00, start: 50480, end: 60208, fade: 4.33 },
    Rec { flac: include_bytes!("../../samples/harpsichord/044-1.flac"), key: 44.03, start: 48817, end: 59322, fade: 5.82 },
    Rec { flac: include_bytes!("../../samples/harpsichord/048-1.flac"), key: 48.02, start: 46992, end: 57531, fade: 7.83 },
    Rec { flac: include_bytes!("../../samples/harpsichord/052-1.flac"), key: 52.03, start: 44508, end: 55203, fade: 12.46 },
    Rec { flac: include_bytes!("../../samples/harpsichord/056-1.flac"), key: 56.03, start: 42648, end: 53304, fade: 8.65 },
    Rec { flac: include_bytes!("../../samples/harpsichord/060-1.flac"), key: 60.01, start: 41415, end: 51581, fade: 7.52 },
    Rec { flac: include_bytes!("../../samples/harpsichord/064-1.flac"), key: 64.03, start: 39533, end: 49648, fade: 21.54 },
    Rec { flac: include_bytes!("../../samples/harpsichord/068-1.flac"), key: 68.00, start: 37643, end: 47827, fade: 13.18 },
    Rec { flac: include_bytes!("../../samples/harpsichord/072-1.flac"), key: 72.01, start: 35747, end: 45915, fade: 12.52 },
    Rec { flac: include_bytes!("../../samples/harpsichord/076-1.flac"), key: 75.99, start: 30646, end: 44031, fade: 11.54 },
    Rec { flac: include_bytes!("../../samples/harpsichord/080-1.flac"), key: 80.00, start: 29381, end: 42237, fade: 15.64 },
    Rec { flac: include_bytes!("../../samples/harpsichord/084-1.flac"), key: 84.01, start: 27473, end: 40286, fade: 13.03 },
    Rec { flac: include_bytes!("../../samples/violin/055-1.flac"), key: 55.00, start: 16484, end: 38239, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/060-1.flac"), key: 60.05, start: 13526, end: 35071, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/064-1.flac"), key: 63.98, start: 10568, end: 43682, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/069-1.flac"), key: 69.11, start: 19442, end: 43905, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/076-1.flac"), key: 76.13, start: 13526, end: 40858, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/081-1.flac"), key: 81.02, start: 19442, end: 48237, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/088-1.flac"), key: 88.11, start: 16484, end: 39492, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/093-1.flac"), key: 92.96, start: 22400, end: 51221, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/096-1.flac"), key: 96.18, start: 19442, end: 43941, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/036-1.flac"), key: 36.07, start: 13056, end: 48159, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/042-1.flac"), key: 41.94, start: 22400, end: 43226, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/048-1.flac"), key: 47.99, start: 22400, end: 41756, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/054-1.flac"), key: 54.01, start: 22400, end: 41755, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/060-1.flac"), key: 59.98, start: 22400, end: 49355, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/066-1.flac"), key: 66.00, start: 22400, end: 44289, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/072-1.flac"), key: 71.99, start: 16164, end: 36674, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/078-1.flac"), key: 78.04, start: 9928, end: 41892, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/cello/084-1.flac"), key: 84.06, start: 23040, end: 43534, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/028-1.flac"), key: 27.99, start: 14093, end: 24579, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/034-1.flac"), key: 34.00, start: 16800, end: 27509, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/038-1.flac"), key: 37.96, start: 16800, end: 27264, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/042-1.flac"), key: 42.00, start: 9690, end: 22411, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/049-1.flac"), key: 49.00, start: 8346, end: 19777, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/056-1.flac"), key: 56.01, start: 11164, end: 22042, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/contrabass/059-1.flac"), key: 59.01, start: 17640, end: 35627, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/024-1.flac"), key: 23.95, start: 35822, end: 46510, fade: 5.18 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/024-2.flac"), key: 23.95, start: 37742, end: 44742, fade: 8.84 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/027-1.flac"), key: 26.81, start: 38134, end: 45598, fade: 17.71 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/027-2.flac"), key: 26.81, start: 38134, end: 45003, fade: 13.86 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/031-1.flac"), key: 31.04, start: 38608, end: 45985, fade: 6.33 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/031-2.flac"), key: 31.04, start: 38608, end: 45982, fade: 8.22 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/034-1.flac"), key: 33.87, start: 38387, end: 46309, fade: 14.58 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/034-2.flac"), key: 33.87, start: 38387, end: 46279, fade: 17.94 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/038-1.flac"), key: 38.02, start: 38697, end: 45914, fade: 4.20 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/038-2.flac"), key: 38.02, start: 38697, end: 45919, fade: 4.20 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/041-1.flac"), key: 41.03, start: 38159, end: 46127, fade: 18.28 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/041-2.flac"), key: 41.03, start: 34799, end: 45524, fade: 15.94 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/045-1.flac"), key: 44.98, start: 37351, end: 44793, fade: 11.08 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/045-2.flac"), key: 44.98, start: 34471, end: 45229, fade: 13.35 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/048-1.flac"), key: 48.01, start: 36684, end: 44211, fade: 17.41 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/048-2.flac"), key: 48.01, start: 36204, end: 44095, fade: 17.26 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/052-1.flac"), key: 51.97, start: 34820, end: 43268, fade: 19.60 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/052-2.flac"), key: 51.97, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/055-1.flac"), key: 55.03, start: 35095, end: 42805, fade: 13.90 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/055-2.flac"), key: 55.03, start: 32695, end: 42851, fade: 20.57 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/057-1.flac"), key: 57.07, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bass_pizz/057-2.flac"), key: 57.07, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/036-1.flac"), key: 36.00, start: 11226, end: 47751, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/040-1.flac"), key: 39.94, start: 11208, end: 52573, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/047-1.flac"), key: 47.00, start: 19602, end: 51636, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/053-1.flac"), key: 52.99, start: 22400, end: 46125, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/059-1.flac"), key: 58.99, start: 22400, end: 65748, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/066-1.flac"), key: 66.00, start: 24640, end: 64539, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/072-1.flac"), key: 71.96, start: 11208, end: 35137, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/076-1.flac"), key: 76.00, start: 11208, end: 54354, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/083-1.flac"), key: 83.01, start: 98080, end: 130073, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings/086-1.flac"), key: 86.00, start: 18080, end: 42056, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/036-1.flac"), key: 36.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/040-1.flac"), key: 40.06, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/047-1.flac"), key: 46.99, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/053-1.flac"), key: 53.03, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/059-1.flac"), key: 59.01, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/066-1.flac"), key: 66.02, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/072-1.flac"), key: 72.01, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/076-1.flac"), key: 75.99, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/083-1.flac"), key: 82.99, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_short/086-1.flac"), key: 86.03, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/036-1.flac"), key: 36.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/040-1.flac"), key: 40.02, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/047-1.flac"), key: 47.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/053-1.flac"), key: 53.02, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/059-1.flac"), key: 58.86, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/066-1.flac"), key: 66.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/072-1.flac"), key: 72.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/076-1.flac"), key: 75.97, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/083-1.flac"), key: 83.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_pizz/086-1.flac"), key: 85.90, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/040-1.flac"), key: 39.94, start: 19442, end: 47358, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/047-1.flac"), key: 47.15, start: 19442, end: 47396, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/053-1.flac"), key: 52.96, start: 10568, end: 37607, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/066-1.flac"), key: 66.01, start: 10568, end: 36075, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/072-1.flac"), key: 72.00, start: 19442, end: 46382, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/076-1.flac"), key: 76.00, start: 10568, end: 38762, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/083-1.flac"), key: 83.01, start: 22400, end: 48027, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/086-1.flac"), key: 86.00, start: 16484, end: 51020, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harp/028-1.flac"), key: 27.79, start: 63167, end: 75014, fade: 2.60 },
    Rec { flac: include_bytes!("../../samples/harp/031-1.flac"), key: 30.80, start: 64246, end: 73514, fade: 2.00 },
    Rec { flac: include_bytes!("../../samples/harp/035-1.flac"), key: 34.85, start: 64729, end: 75198, fade: 2.82 },
    Rec { flac: include_bytes!("../../samples/harp/038-1.flac"), key: 37.94, start: 63109, end: 73502, fade: 7.13 },
    Rec { flac: include_bytes!("../../samples/harp/041-1.flac"), key: 40.92, start: 60790, end: 71832, fade: 2.50 },
    Rec { flac: include_bytes!("../../samples/harp/045-1.flac"), key: 44.96, start: 59720, end: 70225, fade: 3.72 },
    Rec { flac: include_bytes!("../../samples/harp/048-1.flac"), key: 47.97, start: 56591, end: 68364, fade: 11.22 },
    Rec { flac: include_bytes!("../../samples/harp/052-1.flac"), key: 51.96, start: 55387, end: 65520, fade: 3.60 },
    Rec { flac: include_bytes!("../../samples/harp/055-1.flac"), key: 54.92, start: 48392, end: 63886, fade: 21.42 },
    Rec { flac: include_bytes!("../../samples/harp/059-1.flac"), key: 58.86, start: 47163, end: 61094, fade: 15.15 },
    Rec { flac: include_bytes!("../../samples/harp/062-1.flac"), key: 61.88, start: 43994, end: 59254, fade: 10.01 },
    Rec { flac: include_bytes!("../../samples/harp/065-1.flac"), key: 64.99, start: 43380, end: 57408, fade: 16.00 },
    Rec { flac: include_bytes!("../../samples/harp/069-1.flac"), key: 68.90, start: 38928, end: 54848, fade: 12.93 },
    Rec { flac: include_bytes!("../../samples/harp/072-1.flac"), key: 71.90, start: 40226, end: 52974, fade: 17.22 },
    Rec { flac: include_bytes!("../../samples/harp/076-1.flac"), key: 75.89, start: 35765, end: 50483, fade: 6.00 },
    Rec { flac: include_bytes!("../../samples/harp/079-1.flac"), key: 78.94, start: 33857, end: 48517, fade: 6.30 },
    Rec { flac: include_bytes!("../../samples/harp/083-1.flac"), key: 82.92, start: 33230, end: 46032, fade: 24.34 },
    Rec { flac: include_bytes!("../../samples/harp/086-1.flac"), key: 85.93, start: 33237, end: 44127, fade: 12.96 },
    Rec { flac: include_bytes!("../../samples/harp/089-1.flac"), key: 88.95, start: 27484, end: 42221, fade: 30.84 },
    Rec { flac: include_bytes!("../../samples/harp/093-1.flac"), key: 92.84, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harp/098-1.flac"), key: 97.93, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harp/101-1.flac"), key: 100.73, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/flute/060-1.flac"), key: 59.99, start: 19080, end: 33543, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/flute/064-1.flac"), key: 64.00, start: 22400, end: 40748, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/flute/069-1.flac"), key: 69.00, start: 18642, end: 33915, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/flute/076-1.flac"), key: 76.00, start: 14884, end: 35949, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/flute/081-1.flac"), key: 81.00, start: 14884, end: 30229, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/flute/093-1.flac"), key: 93.01, start: 18642, end: 43624, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/079-1.flac"), key: 79.02, start: 18642, end: 35923, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/084-1.flac"), key: 84.07, start: 11126, end: 32270, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/091-1.flac"), key: 90.99, start: 14884, end: 33142, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/096-1.flac"), key: 95.95, start: 11126, end: 32252, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/103-1.flac"), key: 103.01, start: 18642, end: 37840, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/050-1.flac"), key: 49.98, start: 23040, end: 37617, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/058-1.flac"), key: 58.01, start: 14884, end: 29431, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/062-1.flac"), key: 61.99, start: 18642, end: 33007, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/070-1.flac"), key: 70.01, start: 11126, end: 25518, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/074-1.flac"), key: 74.01, start: 7368, end: 21777, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/082-1.flac"), key: 82.03, start: 7368, end: 23662, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/086-1.flac"), key: 86.05, start: 18642, end: 34957, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/090-1.flac"), key: 90.00, start: 11126, end: 27469, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/058-1.flac"), key: 58.02, start: 22400, end: 37747, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/062-1.flac"), key: 62.03, start: 22400, end: 42635, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/070-1.flac"), key: 70.02, start: 18642, end: 34959, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/074-1.flac"), key: 74.00, start: 22400, end: 36820, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/082-1.flac"), key: 82.00, start: 18642, end: 34926, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/086-1.flac"), key: 86.01, start: 18642, end: 34923, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/oboe/089-1.flac"), key: 89.00, start: 22400, end: 36788, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/034-1.flac"), key: 34.00, start: 14007, end: 26776, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/041-1.flac"), key: 41.00, start: 16800, end: 30819, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/045-1.flac"), key: 45.00, start: 13982, end: 25109, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/055-1.flac"), key: 55.01, start: 11164, end: 28546, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/060-1.flac"), key: 60.00, start: 11164, end: 24740, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/068-1.flac"), key: 68.00, start: 11164, end: 23473, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/072-1.flac"), key: 72.01, start: 16800, end: 28310, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bassoon/075-1.flac"), key: 75.00, start: 16800, end: 31917, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/065-1.flac"), key: 64.95, start: 7368, end: 28373, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/068-1.flac"), key: 67.97, start: 11126, end: 28489, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/072-1.flac"), key: 72.02, start: 11126, end: 29421, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/076-1.flac"), key: 75.99, start: 14884, end: 33125, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/080-1.flac"), key: 80.05, start: 14884, end: 36926, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/084-1.flac"), key: 84.04, start: 18642, end: 40715, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/088-1.flac"), key: 88.04, start: 22400, end: 42551, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/069-1.flac"), key: 69.01, start: 22400, end: 45388, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/073-1.flac"), key: 72.98, start: 7368, end: 26632, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/076-1.flac"), key: 75.99, start: 22400, end: 44469, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/080-1.flac"), key: 80.10, start: 22400, end: 36754, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/085-1.flac"), key: 85.00, start: 18642, end: 39798, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/060-1.flac"), key: 60.01, start: 10646, end: 28242, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/064-1.flac"), key: 64.00, start: 14564, end: 28833, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/072-1.flac"), key: 72.00, start: 14564, end: 26605, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/076-1.flac"), key: 75.99, start: 22400, end: 35169, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/079-1.flac"), key: 79.00, start: 18482, end: 32857, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/084-1.flac"), key: 84.02, start: 22400, end: 35964, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/088-1.flac"), key: 87.99, start: 22400, end: 38367, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/091-1.flac"), key: 91.05, start: 22400, end: 36775, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/096-1.flac"), key: 96.03, start: 19000, end: 31009, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/049-1.flac"), key: 49.00, start: 18642, end: 32725, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/053-1.flac"), key: 53.00, start: 22400, end: 45674, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/057-1.flac"), key: 57.00, start: 7368, end: 21769, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/061-1.flac"), key: 61.00, start: 22400, end: 48375, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/065-1.flac"), key: 65.00, start: 11126, end: 26422, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/069-1.flac"), key: 69.00, start: 18642, end: 35953, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/073-1.flac"), key: 73.00, start: 14884, end: 29316, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/077-1.flac"), key: 77.00, start: 18642, end: 32986, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_alto/080-1.flac"), key: 80.00, start: 22400, end: 39662, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/044-1.flac"), key: 44.00, start: 18642, end: 34049, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/048-1.flac"), key: 48.00, start: 22400, end: 47350, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/052-1.flac"), key: 52.00, start: 22400, end: 37935, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/056-1.flac"), key: 56.00, start: 18642, end: 32819, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/060-1.flac"), key: 60.00, start: 11126, end: 25437, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/064-1.flac"), key: 64.00, start: 11126, end: 29375, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/068-1.flac"), key: 68.00, start: 18642, end: 33896, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/072-1.flac"), key: 72.00, start: 7368, end: 21679, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/076-1.flac"), key: 76.00, start: 22400, end: 39678, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/080-1.flac"), key: 80.00, start: 14884, end: 30255, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/084-1.flac"), key: 84.01, start: 22400, end: 43528, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_tenor/088-1.flac"), key: 88.00, start: 7368, end: 23699, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/037-1.flac"), key: 37.00, start: 16800, end: 30306, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/041-1.flac"), key: 41.00, start: 11164, end: 25182, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/045-1.flac"), key: 45.00, start: 13982, end: 24891, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/049-1.flac"), key: 49.00, start: 16800, end: 32727, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/053-1.flac"), key: 53.00, start: 11164, end: 22703, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/057-1.flac"), key: 57.00, start: 8346, end: 25042, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/061-1.flac"), key: 61.01, start: 5528, end: 21460, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/065-1.flac"), key: 65.00, start: 16800, end: 29036, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sax_bari/068-1.flac"), key: 67.98, start: 16800, end: 29001, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/053-1.flac"), key: 52.95, start: 14884, end: 30500, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/057-1.flac"), key: 57.02, start: 18642, end: 35987, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/063-1.flac"), key: 63.01, start: 18642, end: 33875, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/067-1.flac"), key: 67.04, start: 18642, end: 38748, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/074-1.flac"), key: 74.00, start: 22400, end: 40618, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/081-1.flac"), key: 81.02, start: 22400, end: 40651, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet/084-1.flac"), key: 83.97, start: 22400, end: 37764, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet_mute/058-1.flac"), key: 57.97, start: 22400, end: 48243, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet_mute/063-1.flac"), key: 63.00, start: 18642, end: 39745, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet_mute/068-1.flac"), key: 68.00, start: 9120, end: 23457, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet_mute/074-1.flac"), key: 74.03, start: 11126, end: 27407, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trumpet_mute/081-1.flac"), key: 81.00, start: 22400, end: 42610, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trombone/034-1.flac"), key: 34.00, start: 14007, end: 28836, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trombone/039-1.flac"), key: 39.00, start: 16800, end: 33463, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trombone/046-1.flac"), key: 46.00, start: 11164, end: 25992, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trombone/050-1.flac"), key: 50.00, start: 16800, end: 27425, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trombone/060-1.flac"), key: 60.00, start: 16800, end: 27716, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/trombone/065-1.flac"), key: 65.00, start: 16800, end: 28277, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/033-1.flac"), key: 33.07, start: 8457, end: 27301, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/039-1.flac"), key: 39.02, start: 16800, end: 28535, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/043-1.flac"), key: 43.03, start: 13982, end: 29853, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/050-1.flac"), key: 50.00, start: 16800, end: 35469, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/057-1.flac"), key: 57.00, start: 16800, end: 35453, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/074-1.flac"), key: 74.00, start: 11164, end: 21957, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/horn/077-1.flac"), key: 77.01, start: 13982, end: 30568, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tuba/034-1.flac"), key: 34.00, start: 14007, end: 27619, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tuba/039-1.flac"), key: 39.00, start: 16800, end: 30066, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tuba/046-1.flac"), key: 46.00, start: 11164, end: 21855, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tuba/050-1.flac"), key: 49.96, start: 11164, end: 24935, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tuba/058-1.flac"), key: 58.04, start: 5528, end: 21509, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/marimba/041-1.flac"), key: 41.01, start: 40850, end: 47072, fade: 14.20 },
    Rec { flac: include_bytes!("../../samples/marimba/048-1.flac"), key: 48.02, start: 38672, end: 43558, fade: 8.80 },
    Rec { flac: include_bytes!("../../samples/marimba/055-1.flac"), key: 55.00, start: 32500, end: 40337, fade: 11.16 },
    Rec { flac: include_bytes!("../../samples/marimba/059-1.flac"), key: 59.03, start: 31057, end: 38043, fade: 13.55 },
    Rec { flac: include_bytes!("../../samples/marimba/065-1.flac"), key: 65.00, start: 29834, end: 34874, fade: 17.02 },
    Rec { flac: include_bytes!("../../samples/marimba/072-1.flac"), key: 72.05, start: 22947, end: 31181, fade: 27.74 },
    Rec { flac: include_bytes!("../../samples/marimba/079-1.flac"), key: 78.98, start: 22443, end: 27552, fade: 49.38 },
    Rec { flac: include_bytes!("../../samples/marimba/083-1.flac"), key: 83.02, start: 19043, end: 25490, fade: 27.91 },
    Rec { flac: include_bytes!("../../samples/marimba/089-1.flac"), key: 89.08, start: 17137, end: 22291, fade: 22.40 },
    Rec { flac: include_bytes!("../../samples/marimba/096-1.flac"), key: 96.00, start: 12136, end: 18519, fade: 23.07 },
    Rec { flac: include_bytes!("../../samples/xylophone/067-1.flac"), key: 67.12, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/072-1.flac"), key: 72.12, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/079-1.flac"), key: 79.16, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/084-1.flac"), key: 84.14, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/091-1.flac"), key: 90.92, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/096-1.flac"), key: 95.94, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/103-1.flac"), key: 103.21, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/108-1.flac"), key: 108.19, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vibraphone/053-1.flac"), key: 52.93, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vibraphone/057-1.flac"), key: 56.99, start: 53380, end: 67062, fade: 6.84 },
    Rec { flac: include_bytes!("../../samples/vibraphone/060-1.flac"), key: 59.99, start: 52935, end: 65787, fade: 6.08 },
    Rec { flac: include_bytes!("../../samples/vibraphone/064-1.flac"), key: 64.00, start: 51266, end: 64080, fade: 3.67 },
    Rec { flac: include_bytes!("../../samples/vibraphone/067-1.flac"), key: 67.00, start: 46809, end: 62728, fade: 3.55 },
    Rec { flac: include_bytes!("../../samples/vibraphone/071-1.flac"), key: 71.00, start: 45127, end: 61194, fade: 4.04 },
    Rec { flac: include_bytes!("../../samples/vibraphone/074-1.flac"), key: 74.00, start: 43063, end: 59844, fade: 4.43 },
    Rec { flac: include_bytes!("../../samples/vibraphone/077-1.flac"), key: 77.00, start: 40996, end: 58589, fade: 6.06 },
    Rec { flac: include_bytes!("../../samples/vibraphone/081-1.flac"), key: 81.00, start: 36904, end: 56940, fade: 5.86 },
    Rec { flac: include_bytes!("../../samples/vibraphone/084-1.flac"), key: 84.01, start: 34833, end: 55656, fade: 12.09 },
    Rec { flac: include_bytes!("../../samples/vibraphone/088-1.flac"), key: 88.00, start: 40335, end: 53926, fade: 10.20 },
    Rec { flac: include_bytes!("../../samples/glockenspiel/079-1.flac"), key: 79.03, start: 32683, end: 41295, fade: 5.66 },
    Rec { flac: include_bytes!("../../samples/glockenspiel/084-1.flac"), key: 84.11, start: 28753, end: 40232, fade: 11.60 },
    Rec { flac: include_bytes!("../../samples/glockenspiel/091-1.flac"), key: 91.12, start: 31114, end: 38816, fade: 10.54 },
    Rec { flac: include_bytes!("../../samples/glockenspiel/096-1.flac"), key: 96.17, start: 27176, end: 37753, fade: 7.32 },
    Rec { flac: include_bytes!("../../samples/glockenspiel/103-1.flac"), key: 103.20, start: 29103, end: 37758, fade: 19.37 },
    Rec { flac: include_bytes!("../../samples/glockenspiel/108-1.flac"), key: 108.30, start: 26227, end: 37745, fade: 22.83 },
    Rec { flac: include_bytes!("../../samples/chimes/060-1.flac"), key: 60.00, start: 73095, end: 87621, fade: 3.57 },
    Rec { flac: include_bytes!("../../samples/chimes/062-1.flac"), key: 62.00, start: 74074, end: 86972, fade: 3.08 },
    Rec { flac: include_bytes!("../../samples/chimes/064-1.flac"), key: 64.00, start: 71852, end: 86133, fade: 6.26 },
    Rec { flac: include_bytes!("../../samples/chimes/066-1.flac"), key: 66.00, start: 67229, end: 85744, fade: 4.51 },
    Rec { flac: include_bytes!("../../samples/chimes/068-1.flac"), key: 68.00, start: 72202, end: 85063, fade: 4.56 },
    Rec { flac: include_bytes!("../../samples/chimes/070-1.flac"), key: 70.00, start: 71576, end: 84393, fade: 4.56 },
    Rec { flac: include_bytes!("../../samples/chimes/072-1.flac"), key: 72.00, start: 70147, end: 83736, fade: 4.04 },
    Rec { flac: include_bytes!("../../samples/chimes/074-1.flac"), key: 74.00, start: 70317, end: 83097, fade: 5.52 },
    Rec { flac: include_bytes!("../../samples/chimes/076-1.flac"), key: 76.00, start: 67286, end: 82477, fade: 3.79 },
    Rec { flac: include_bytes!("../../samples/kalimba/043-1.flac"), key: 43.00, start: 30375, end: 41080, fade: 10.76 },
    Rec { flac: include_bytes!("../../samples/kalimba/047-1.flac"), key: 47.00, start: 30170, end: 40620, fade: 10.53 },
    Rec { flac: include_bytes!("../../samples/kalimba/051-1.flac"), key: 51.35, start: 30416, end: 39287, fade: 16.74 },
    Rec { flac: include_bytes!("../../samples/kalimba/055-1.flac"), key: 55.00, start: 30154, end: 37596, fade: 10.43 },
    Rec { flac: include_bytes!("../../samples/kalimba/058-1.flac"), key: 58.00, start: 29233, end: 36916, fade: 8.40 },
    Rec { flac: include_bytes!("../../samples/kalimba/061-1.flac"), key: 60.57, start: 24461, end: 36065, fade: 28.69 },
    Rec { flac: include_bytes!("../../samples/kalimba/065-1.flac"), key: 65.40, start: 23223, end: 34680, fade: 20.40 },
    Rec { flac: include_bytes!("../../samples/kalimba/070-1.flac"), key: 70.41, start: 21658, end: 33115, fade: 31.23 },
    Rec { flac: include_bytes!("../../samples/kalimba/073-1.flac"), key: 73.00, start: 23112, end: 32231, fade: 24.53 },
    Rec { flac: include_bytes!("../../samples/kalimba/077-1.flac"), key: 77.21, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/kalimba/082-1.flac"), key: 82.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/kalimba/085-1.flac"), key: 85.00, start: 16915, end: 28448, fade: 22.89 },
    Rec { flac: include_bytes!("../../samples/kalimba/088-1.flac"), key: 88.00, start: 15962, end: 27500, fade: 19.22 },
    Rec { flac: include_bytes!("../../samples/kalimba/092-1.flac"), key: 92.12, start: 16130, end: 26182, fade: 22.60 },
    Rec { flac: include_bytes!("../../samples/kalimba/097-1.flac"), key: 97.00, start: 17257, end: 24921, fade: 21.30 },
    Rec { flac: include_bytes!("../../samples/steelpan/060-1.flac"), key: 60.10, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/063-1.flac"), key: 63.19, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/066-1.flac"), key: 66.16, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/069-1.flac"), key: 69.12, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/072-1.flac"), key: 72.03, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/075-1.flac"), key: 74.96, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/078-1.flac"), key: 78.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/081-1.flac"), key: 80.79, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/steelpan/083-1.flac"), key: 83.01, start: 27790, end: 35512, fade: 30.17 },
    Rec { flac: include_bytes!("../../samples/erhu/062-1.flac"), key: 61.84, start: 19282, end: 40905, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/066-1.flac"), key: 65.91, start: 16164, end: 50800, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/070-1.flac"), key: 70.03, start: 22400, end: 49191, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/074-1.flac"), key: 74.22, start: 9928, end: 30328, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/078-1.flac"), key: 78.09, start: 16164, end: 37961, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/081-1.flac"), key: 81.23, start: 16164, end: 36681, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/055-1.flac"), key: 55.02, start: 10646, end: 23654, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/058-1.flac"), key: 58.00, start: 14564, end: 36217, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/061-1.flac"), key: 60.72, start: 22400, end: 40878, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/064-1.flac"), key: 64.14, start: 22400, end: 34275, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/067-1.flac"), key: 66.95, start: 18482, end: 31401, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/070-1.flac"), key: 70.10, start: 18482, end: 31194, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/073-1.flac"), key: 73.11, start: 14564, end: 36220, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/076-1.flac"), key: 75.94, start: 15840, end: 37382, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/079-1.flac"), key: 78.96, start: 18482, end: 32839, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/082-1.flac"), key: 82.03, start: 22400, end: 36807, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/085-1.flac"), key: 85.21, start: 22400, end: 35989, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/088-1.flac"), key: 88.17, start: 6728, end: 26711, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/091-1.flac"), key: 91.00, start: 22400, end: 35212, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/094-1.flac"), key: 94.46, start: 14564, end: 28979, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/096-1.flac"), key: 96.00, start: 10646, end: 31427, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/036-1.flac"), key: 36.00, start: 10586, end: 35928, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/039-1.flac"), key: 39.07, start: 22400, end: 47053, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/042-1.flac"), key: 41.94, start: 22400, end: 45313, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/045-1.flac"), key: 44.69, start: 22400, end: 55080, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/048-1.flac"), key: 47.80, start: 13526, end: 34811, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/051-1.flac"), key: 50.58, start: 22400, end: 43869, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/054-1.flac"), key: 54.00, start: 22400, end: 45338, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/058-1.flac"), key: 57.53, start: 16484, end: 49699, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_kick/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_kick/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_kick/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_kick/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_kick/3-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_kick/3-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/3-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/3-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/4-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_snare/4-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_rim/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_rim/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_rim/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_rim/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_stick/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_stick/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_stick/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_stick/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat_open/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat_open/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat_pedal/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_hat_pedal/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_hi/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_hi/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_hi/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_hi/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_lo/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_lo/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_lo/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_tom_lo/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_crash/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_crash/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_ride/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_ride/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vd_bell/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_kick/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_kick/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_kick/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_kick/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_snare/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_snare/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_snare/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_snare/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_snare/3-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_snare/3-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_swish/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_swish/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat_open/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat_open/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat_pedal/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_hat_pedal/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_tom_floor/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_tom_floor/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_tom_lo/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_tom_lo/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_tom_hi/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_tom_hi/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_ride/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_ride/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/sw_crash/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_tamb/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_tamb/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cowbell/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cowbell/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_hi/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_hi/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_hi/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_hi/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_lo/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_lo/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_lo/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bongo_lo/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_conga/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_conga/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_conga_mute/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_conga_mute/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_claves/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_claves/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_agogo_hi/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_agogo_hi/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_agogo_lo/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_agogo_lo/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_shaker/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_shaker/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cabasa/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cabasa/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_wood/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_wood/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_triangle/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_triangle_mute/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_triangle_mute/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_clap/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_clap/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_clap/1-3.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_a/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_a/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_a/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_a/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_b/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_b/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_b/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_cajon_b/2-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_timpani/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_timpani/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bass_drum/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_bass_drum/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_gong/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_anvil/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pc_anvil/2-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
];

/// Grand piano (Kawai), two velocities.
pub static PIANO: Inst = Inst {
    id: "piano",
    zones: &[
        Zone { rec: 0, lo: 0, hi: 24, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 1, lo: 0, hi: 24, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 2, lo: 25, hi: 30, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 3, lo: 25, hi: 30, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 4, lo: 31, hi: 36, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 5, lo: 31, hi: 36, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 6, lo: 37, hi: 42, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 7, lo: 37, hi: 42, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 8, lo: 43, hi: 47, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 9, lo: 43, hi: 47, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 10, lo: 48, hi: 52, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 11, lo: 48, hi: 52, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 12, lo: 53, hi: 56, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 13, lo: 53, hi: 56, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 14, lo: 57, hi: 60, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 15, lo: 57, hi: 60, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 16, lo: 61, hi: 64, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 17, lo: 61, hi: 64, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 18, lo: 65, hi: 68, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 19, lo: 65, hi: 68, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 20, lo: 69, hi: 72, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 21, lo: 69, hi: 72, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 22, lo: 73, hi: 76, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 23, lo: 73, hi: 76, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 24, lo: 77, hi: 81, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 25, lo: 77, hi: 81, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 26, lo: 82, hi: 87, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 27, lo: 82, hi: 87, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 28, lo: 88, hi: 93, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 29, lo: 88, hi: 93, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 30, lo: 94, hi: 100, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 31, lo: 94, hi: 100, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 32, lo: 101, hi: 106, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 33, lo: 101, hi: 106, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 34, lo: 107, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 35, lo: 107, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// Upright piano (Yamaha).
pub static UPRIGHT: Inst = Inst {
    id: "upright",
    zones: &[
        Zone { rec: 36, lo: 0, hi: 27, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 37, lo: 28, hi: 33, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 38, lo: 34, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 39, lo: 40, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 40, lo: 46, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 41, lo: 52, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 42, lo: 58, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 43, lo: 64, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 44, lo: 70, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 45, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 46, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 47, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 48, lo: 94, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Harpsichord (French).
pub static HARPSICHORD: Inst = Inst {
    id: "harpsichord",
    zones: &[
        Zone { rec: 49, lo: 0, hi: 29, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 50, lo: 30, hi: 34, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 51, lo: 35, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 52, lo: 39, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 53, lo: 43, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 54, lo: 47, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 55, lo: 51, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 56, lo: 55, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 57, lo: 59, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 58, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 59, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 60, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 61, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 62, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 63, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Solo violin, with vibrato.
pub static VIOLIN: Inst = Inst {
    id: "violin",
    zones: &[
        Zone { rec: 64, lo: 0, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 65, lo: 58, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 66, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 67, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 68, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 69, lo: 79, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 70, lo: 85, hi: 90, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 71, lo: 91, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 72, lo: 95, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Solo cello.
pub static CELLO: Inst = Inst {
    id: "cello",
    zones: &[
        Zone { rec: 73, lo: 0, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 74, lo: 40, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 75, lo: 46, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 76, lo: 52, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 77, lo: 58, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 78, lo: 64, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 79, lo: 70, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 80, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 81, lo: 82, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Solo double bass, bowed.
pub static CONTRABASS: Inst = Inst {
    id: "contrabass",
    zones: &[
        Zone { rec: 82, lo: 0, hi: 31, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 83, lo: 32, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 84, lo: 37, hi: 40, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 85, lo: 41, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 86, lo: 46, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 87, lo: 53, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 88, lo: 58, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Double bass, plucked: two velocities.
pub static BASS_PIZZ: Inst = Inst {
    id: "bass_pizz",
    zones: &[
        Zone { rec: 89, lo: 0, hi: 25, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 90, lo: 0, hi: 25, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 91, lo: 26, hi: 29, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 92, lo: 26, hi: 29, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 93, lo: 30, hi: 32, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 94, lo: 30, hi: 32, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 95, lo: 33, hi: 36, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 96, lo: 33, hi: 36, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 97, lo: 37, hi: 39, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 98, lo: 37, hi: 39, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 99, lo: 40, hi: 43, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 100, lo: 40, hi: 43, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 101, lo: 44, hi: 46, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 102, lo: 44, hi: 46, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 103, lo: 47, hi: 50, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 104, lo: 47, hi: 50, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 105, lo: 51, hi: 53, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 106, lo: 51, hi: 53, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 107, lo: 54, hi: 56, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 108, lo: 54, hi: 56, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 109, lo: 57, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 110, lo: 57, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// String section: cellos, violas and violins.
pub static STRINGS: Inst = Inst {
    id: "strings",
    zones: &[
        Zone { rec: 111, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 112, lo: 39, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 113, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 114, lo: 51, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 115, lo: 57, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 116, lo: 63, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 117, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 118, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 119, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 120, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// String section, spiccato.
pub static STRINGS_SHORT: Inst = Inst {
    id: "strings_short",
    zones: &[
        Zone { rec: 121, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 122, lo: 39, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 123, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 124, lo: 51, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 125, lo: 57, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 126, lo: 63, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 127, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 128, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 129, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 130, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// String section, pizzicato.
pub static STRINGS_PIZZ: Inst = Inst {
    id: "strings_pizz",
    zones: &[
        Zone { rec: 131, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 132, lo: 39, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 133, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 134, lo: 51, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 135, lo: 57, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 136, lo: 63, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 137, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 138, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 139, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 140, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// String section, tremolo.
pub static STRINGS_TREM: Inst = Inst {
    id: "strings_trem",
    zones: &[
        Zone { rec: 141, lo: 0, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 142, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 143, lo: 51, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 144, lo: 60, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 145, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 146, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 147, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 148, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Concert harp.
pub static HARP: Inst = Inst {
    id: "harp",
    zones: &[
        Zone { rec: 149, lo: 0, hi: 29, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 150, lo: 30, hi: 33, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 151, lo: 34, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 152, lo: 37, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 153, lo: 40, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 154, lo: 44, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 155, lo: 47, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 156, lo: 51, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 157, lo: 54, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 158, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 159, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 160, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 161, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 162, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 163, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 164, lo: 78, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 165, lo: 82, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 166, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 167, lo: 88, hi: 91, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 168, lo: 92, hi: 95, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 169, lo: 96, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 170, lo: 100, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Flute, without vibrato.
pub static FLUTE: Inst = Inst {
    id: "flute",
    zones: &[
        Zone { rec: 171, lo: 0, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 172, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 173, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 174, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 175, lo: 79, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 176, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Piccolo.
pub static PICCOLO: Inst = Inst {
    id: "piccolo",
    zones: &[
        Zone { rec: 177, lo: 0, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 178, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 179, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 180, lo: 94, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 181, lo: 100, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Clarinet.
pub static CLARINET: Inst = Inst {
    id: "clarinet",
    zones: &[
        Zone { rec: 182, lo: 0, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 183, lo: 55, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 184, lo: 61, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 185, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 186, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 187, lo: 79, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 188, lo: 85, hi: 88, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 189, lo: 89, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Oboe, without vibrato.
pub static OBOE: Inst = Inst {
    id: "oboe",
    zones: &[
        Zone { rec: 190, lo: 0, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 191, lo: 61, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 192, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 193, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 194, lo: 79, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 195, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 196, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Bassoon.
pub static BASSOON: Inst = Inst {
    id: "bassoon",
    zones: &[
        Zone { rec: 197, lo: 0, hi: 37, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 198, lo: 38, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 199, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 200, lo: 51, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 201, lo: 58, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 202, lo: 65, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 203, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 204, lo: 74, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Alto recorder (baroque).
pub static RECORDER: Inst = Inst {
    id: "recorder",
    zones: &[
        Zone { rec: 205, lo: 0, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 206, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 207, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 208, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 209, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 210, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 211, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Ocarina.
pub static OCARINA: Inst = Inst {
    id: "ocarina",
    zones: &[
        Zone { rec: 212, lo: 0, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 213, lo: 72, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 214, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 215, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 216, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Diatonic harmonica in C (Hohner Special 20).
pub static HARMONICA: Inst = Inst {
    id: "harmonica",
    zones: &[
        Zone { rec: 217, lo: 0, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 218, lo: 63, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 219, lo: 69, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 220, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 221, lo: 78, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 222, lo: 82, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 223, lo: 87, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 224, lo: 90, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 225, lo: 94, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Alto saxophone.
pub static SAX_ALTO: Inst = Inst {
    id: "sax_alto",
    zones: &[
        Zone { rec: 226, lo: 0, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 227, lo: 52, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 228, lo: 56, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 229, lo: 60, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 230, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 231, lo: 68, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 232, lo: 72, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 233, lo: 76, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 234, lo: 79, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tenor saxophone, without vibrato.
pub static SAX_TENOR: Inst = Inst {
    id: "sax_tenor",
    zones: &[
        Zone { rec: 235, lo: 0, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 236, lo: 47, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 237, lo: 51, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 238, lo: 55, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 239, lo: 59, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 240, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 241, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 242, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 243, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 244, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 245, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 246, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Baritone saxophone.
pub static SAX_BARI: Inst = Inst {
    id: "sax_bari",
    zones: &[
        Zone { rec: 247, lo: 0, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 248, lo: 40, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 249, lo: 44, hi: 47, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 250, lo: 48, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 251, lo: 52, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 252, lo: 56, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 253, lo: 60, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 254, lo: 64, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 255, lo: 67, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Trumpet.
pub static TRUMPET: Inst = Inst {
    id: "trumpet",
    zones: &[
        Zone { rec: 256, lo: 0, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 257, lo: 56, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 258, lo: 61, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 259, lo: 66, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 260, lo: 71, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 261, lo: 78, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 262, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Trumpet with a harmon mute.
pub static TRUMPET_MUTE: Inst = Inst {
    id: "trumpet_mute",
    zones: &[
        Zone { rec: 263, lo: 0, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 264, lo: 61, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 265, lo: 66, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 266, lo: 72, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 267, lo: 78, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tenor trombone.
pub static TROMBONE: Inst = Inst {
    id: "trombone",
    zones: &[
        Zone { rec: 268, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 269, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 270, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 271, lo: 49, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 272, lo: 56, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 273, lo: 63, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// French horn.
pub static HORN: Inst = Inst {
    id: "horn",
    zones: &[
        Zone { rec: 274, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 275, lo: 37, hi: 41, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 276, lo: 42, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 277, lo: 47, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 278, lo: 54, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 279, lo: 66, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 280, lo: 76, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tuba.
pub static TUBA: Inst = Inst {
    id: "tuba",
    zones: &[
        Zone { rec: 281, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 282, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 283, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 284, lo: 49, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 285, lo: 55, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Marimba.
pub static MARIMBA: Inst = Inst {
    id: "marimba",
    zones: &[
        Zone { rec: 286, lo: 0, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 287, lo: 45, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 288, lo: 52, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 289, lo: 58, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 290, lo: 63, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 291, lo: 69, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 292, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 293, lo: 82, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 294, lo: 87, hi: 92, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 295, lo: 93, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Xylophone, hard mallets.
pub static XYLOPHONE: Inst = Inst {
    id: "xylophone",
    zones: &[
        Zone { rec: 296, lo: 0, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 297, lo: 70, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 298, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 299, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 300, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 301, lo: 94, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 302, lo: 100, hi: 105, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 303, lo: 106, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Vibraphone, hard mallets.
pub static VIBRAPHONE: Inst = Inst {
    id: "vibraphone",
    zones: &[
        Zone { rec: 304, lo: 0, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 305, lo: 56, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 306, lo: 59, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 307, lo: 63, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 308, lo: 66, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 309, lo: 70, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 310, lo: 73, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 311, lo: 76, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 312, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 313, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 314, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Glockenspiel.
pub static GLOCKENSPIEL: Inst = Inst {
    id: "glockenspiel",
    zones: &[
        Zone { rec: 315, lo: 0, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 316, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 317, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 318, lo: 94, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 319, lo: 100, hi: 105, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 320, lo: 106, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tubular bells.
pub static CHIMES: Inst = Inst {
    id: "chimes",
    zones: &[
        Zone { rec: 321, lo: 0, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 322, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 323, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 324, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 325, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 326, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 327, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 328, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 329, lo: 76, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Kalimba (Tanzania).
pub static KALIMBA: Inst = Inst {
    id: "kalimba",
    zones: &[
        Zone { rec: 330, lo: 0, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 331, lo: 46, hi: 49, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 332, lo: 50, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 333, lo: 54, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 334, lo: 57, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 335, lo: 60, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 336, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 337, lo: 68, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 338, lo: 72, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 339, lo: 76, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 340, lo: 80, hi: 83, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 341, lo: 84, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 342, lo: 87, hi: 90, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 343, lo: 91, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 344, lo: 95, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Steel pan (tenor).
pub static STEELPAN: Inst = Inst {
    id: "steelpan",
    zones: &[
        Zone { rec: 345, lo: 0, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 346, lo: 62, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 347, lo: 65, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 348, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 349, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 350, lo: 74, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 351, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 352, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 353, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Erhu.
pub static ERHU: Inst = Inst {
    id: "erhu",
    zones: &[
        Zone { rec: 354, lo: 0, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 355, lo: 65, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 356, lo: 69, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 357, lo: 73, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 358, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 359, lo: 80, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Bagpipes (Squidpipes chanter).
pub static PIPES: Inst = Inst {
    id: "pipes",
    zones: &[
        Zone { rec: 360, lo: 0, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 361, lo: 57, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 362, lo: 60, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 363, lo: 63, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 364, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 365, lo: 69, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 366, lo: 72, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 367, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 368, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 369, lo: 81, hi: 83, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 370, lo: 84, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 371, lo: 87, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 372, lo: 90, hi: 92, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 373, lo: 93, hi: 95, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 374, lo: 96, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A man singing "ah".
pub static VOICE: Inst = Inst {
    id: "voice",
    zones: &[
        Zone { rec: 375, lo: 0, hi: 37, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 376, lo: 38, hi: 40, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 377, lo: 41, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 378, lo: 44, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 379, lo: 47, hi: 49, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 380, lo: 50, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 381, lo: 53, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 382, lo: 57, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Trumpet, horn and trombone together.
pub static BRASS_SECTION: Inst = Inst {
    id: "brass_section",
    zones: &[
        Zone { rec: 256, lo: 55, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 257, lo: 56, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 258, lo: 61, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 259, lo: 66, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 260, lo: 71, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 261, lo: 78, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 262, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 275, lo: 40, hi: 41, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 276, lo: 42, hi: 46, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 277, lo: 47, hi: 53, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 278, lo: 54, hi: 65, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 279, lo: 66, hi: 74, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 268, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 269, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 270, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 271, lo: 49, hi: 55, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 272, lo: 56, hi: 62, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 273, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: -2.0 },
    ],
};

/// Trombone, tuba and horn together.
pub static LOW_BRASS: Inst = Inst {
    id: "low_brass",
    zones: &[
        Zone { rec: 268, lo: 33, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 269, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 270, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 271, lo: 49, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 272, lo: 56, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 273, lo: 63, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 281, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 282, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 283, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 284, lo: 49, hi: 52, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 274, lo: 36, hi: 36, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 275, lo: 37, hi: 41, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 276, lo: 42, hi: 46, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 277, lo: 47, hi: 53, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 278, lo: 54, hi: 64, vlo: 0, vhi: 127, gain: -3.0 },
    ],
};

/// Every recorded instrument.
pub static INSTS: &[&Inst] = &[
    &PIANO,
    &UPRIGHT,
    &HARPSICHORD,
    &VIOLIN,
    &CELLO,
    &CONTRABASS,
    &BASS_PIZZ,
    &STRINGS,
    &STRINGS_SHORT,
    &STRINGS_PIZZ,
    &STRINGS_TREM,
    &HARP,
    &FLUTE,
    &PICCOLO,
    &CLARINET,
    &OBOE,
    &BASSOON,
    &RECORDER,
    &OCARINA,
    &HARMONICA,
    &SAX_ALTO,
    &SAX_TENOR,
    &SAX_BARI,
    &TRUMPET,
    &TRUMPET_MUTE,
    &TROMBONE,
    &HORN,
    &TUBA,
    &MARIMBA,
    &XYLOPHONE,
    &VIBRAPHONE,
    &GLOCKENSPIEL,
    &CHIMES,
    &KALIMBA,
    &STEELPAN,
    &ERHU,
    &PIPES,
    &VOICE,
    &BRASS_SECTION,
    &LOW_BRASS,
];

/// Kick: 3 velocities, 2 takes of each.
pub const VD_KICK: Hits = Hits { first: 383, layers: 3, takes: 2, tune: 0.0, gain: 0.0 };

/// Snare: 4 velocities, 2 takes of each.
pub const VD_SNARE: Hits = Hits { first: 389, layers: 4, takes: 2, tune: 0.0, gain: 0.0 };

/// Snare rim shot: 2 velocities, 2 takes of each.
pub const VD_RIM: Hits = Hits { first: 397, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Side stick: 2 velocities, 2 takes of each.
pub const VD_STICK: Hits = Hits { first: 401, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Closed hi-hat: 2 velocities, 2 takes of each.
pub const VD_HAT: Hits = Hits { first: 405, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Open hi-hat: 2 velocities, 1 takes of each.
pub const VD_HAT_OPEN: Hits = Hits { first: 409, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Pedal hi-hat: 2 velocities, 1 takes of each.
pub const VD_HAT_PEDAL: Hits = Hits { first: 411, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High tom: 2 velocities, 2 takes of each.
pub const VD_TOM_HI: Hits = Hits { first: 413, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Low tom: 2 velocities, 2 takes of each.
pub const VD_TOM_LO: Hits = Hits { first: 417, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Crash: 2 velocities, 1 takes of each.
pub const VD_CRASH: Hits = Hits { first: 421, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Ride: 2 velocities, 1 takes of each.
pub const VD_RIDE: Hits = Hits { first: 423, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Ride bell: 1 velocities, 1 takes of each.
pub const VD_BELL: Hits = Hits { first: 425, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Kick: 2 velocities, 2 takes of each.
pub const SW_KICK: Hits = Hits { first: 426, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Brush snare: 3 velocities, 2 takes of each.
pub const SW_SNARE: Hits = Hits { first: 430, layers: 3, takes: 2, tune: 0.0, gain: 0.0 };

/// Brush swish: 1 velocities, 2 takes of each.
pub const SW_SWISH: Hits = Hits { first: 436, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Closed hi-hat: 2 velocities, 2 takes of each.
pub const SW_HAT: Hits = Hits { first: 438, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Open hi-hat: 2 velocities, 1 takes of each.
pub const SW_HAT_OPEN: Hits = Hits { first: 442, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Pedal hi-hat: 1 velocities, 2 takes of each.
pub const SW_HAT_PEDAL: Hits = Hits { first: 444, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Floor tom: 2 velocities, 1 takes of each.
pub const SW_TOM_FLOOR: Hits = Hits { first: 446, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Low tom: 2 velocities, 1 takes of each.
pub const SW_TOM_LO: Hits = Hits { first: 448, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High tom: 2 velocities, 1 takes of each.
pub const SW_TOM_HI: Hits = Hits { first: 450, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Ride: 2 velocities, 1 takes of each.
pub const SW_RIDE: Hits = Hits { first: 452, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Crash: 1 velocities, 1 takes of each.
pub const SW_CRASH: Hits = Hits { first: 454, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Tambourine: 2 velocities, 1 takes of each.
pub const PC_TAMB: Hits = Hits { first: 455, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Cowbell: 2 velocities, 1 takes of each.
pub const PC_COWBELL: Hits = Hits { first: 457, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High bongo: 2 velocities, 2 takes of each.
pub const PC_BONGO_HI: Hits = Hits { first: 459, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Low bongo: 2 velocities, 2 takes of each.
pub const PC_BONGO_LO: Hits = Hits { first: 463, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Open conga: 2 velocities, 1 takes of each.
pub const PC_CONGA: Hits = Hits { first: 467, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Muted conga: 1 velocities, 2 takes of each.
pub const PC_CONGA_MUTE: Hits = Hits { first: 469, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Claves: 2 velocities, 1 takes of each.
pub const PC_CLAVES: Hits = Hits { first: 471, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High agogo: 2 velocities, 1 takes of each.
pub const PC_AGOGO_HI: Hits = Hits { first: 473, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Low agogo: 2 velocities, 1 takes of each.
pub const PC_AGOGO_LO: Hits = Hits { first: 475, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Shaker: 1 velocities, 2 takes of each.
pub const PC_SHAKER: Hits = Hits { first: 477, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Cabasa: 1 velocities, 2 takes of each.
pub const PC_CABASA: Hits = Hits { first: 479, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Wood block: 1 velocities, 2 takes of each.
pub const PC_WOOD: Hits = Hits { first: 481, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Open triangle: 1 velocities, 1 takes of each.
pub const PC_TRIANGLE: Hits = Hits { first: 483, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Muted triangle: 1 velocities, 2 takes of each.
pub const PC_TRIANGLE_MUTE: Hits = Hits { first: 484, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Hand claps: 1 velocities, 3 takes of each.
pub const PC_CLAP: Hits = Hits { first: 486, layers: 1, takes: 3, tune: 0.0, gain: 0.0 };

/// Cajon, first stroke: 2 velocities, 2 takes of each.
pub const PC_CAJON_A: Hits = Hits { first: 489, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Cajon, second stroke: 2 velocities, 2 takes of each.
pub const PC_CAJON_B: Hits = Hits { first: 493, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Timpani: 2 velocities, 1 takes of each.
pub const PC_TIMPANI: Hits = Hits { first: 497, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Concert bass drum: 2 velocities, 1 takes of each.
pub const PC_BASS_DRUM: Hits = Hits { first: 499, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Gong: 1 velocities, 1 takes of each.
pub const PC_GONG: Hits = Hits { first: 501, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Anvil: 2 velocities, 1 takes of each.
pub const PC_ANVIL: Hits = Hits { first: 502, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };
