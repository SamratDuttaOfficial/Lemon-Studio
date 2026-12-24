// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The recordings the sampler plays and the instruments made of them. Written by `samples/pack.py` (do not edit
//! by hand); where each recording comes from is in `samples/CREDITS.md`.

use super::sampler::{Hits, Inst, Rec, Zone};

pub const COUNT: usize = 982;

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
    Rec { flac: include_bytes!("../../samples/upright/022-1.flac"), key: 22.34, start: 64230, end: 80294, fade: 6.09 },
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
    Rec { flac: include_bytes!("../../samples/rhodes/029-1.flac"), key: 29.05, start: 17889, end: 29635, fade: 1.52 },
    Rec { flac: include_bytes!("../../samples/rhodes/029-2.flac"), key: 29.05, start: 93441, end: 105822, fade: 1.50 },
    Rec { flac: include_bytes!("../../samples/rhodes/035-1.flac"), key: 35.05, start: 48962, end: 61434, fade: 2.28 },
    Rec { flac: include_bytes!("../../samples/rhodes/035-2.flac"), key: 35.05, start: 88457, end: 100886, fade: 1.50 },
    Rec { flac: include_bytes!("../../samples/rhodes/040-1.flac"), key: 40.04, start: 41898, end: 54264, fade: 1.73 },
    Rec { flac: include_bytes!("../../samples/rhodes/040-2.flac"), key: 40.04, start: 75387, end: 87759, fade: 2.26 },
    Rec { flac: include_bytes!("../../samples/rhodes/045-1.flac"), key: 45.02, start: 28629, end: 41401, fade: 2.02 },
    Rec { flac: include_bytes!("../../samples/rhodes/045-2.flac"), key: 45.02, start: 87243, end: 99722, fade: 2.70 },
    Rec { flac: include_bytes!("../../samples/rhodes/050-1.flac"), key: 50.04, start: 26425, end: 39011, fade: 3.95 },
    Rec { flac: include_bytes!("../../samples/rhodes/050-2.flac"), key: 50.04, start: 71354, end: 83942, fade: 4.62 },
    Rec { flac: include_bytes!("../../samples/rhodes/055-1.flac"), key: 55.04, start: 29743, end: 42781, fade: 2.74 },
    Rec { flac: include_bytes!("../../samples/rhodes/055-2.flac"), key: 55.04, start: 78900, end: 91614, fade: 2.96 },
    Rec { flac: include_bytes!("../../samples/rhodes/059-1.flac"), key: 59.02, start: 53522, end: 66462, fade: 3.66 },
    Rec { flac: include_bytes!("../../samples/rhodes/059-2.flac"), key: 59.02, start: 57038, end: 69981, fade: 4.39 },
    Rec { flac: include_bytes!("../../samples/rhodes/065-1.flac"), key: 65.00, start: 69674, end: 83328, fade: 4.09 },
    Rec { flac: include_bytes!("../../samples/rhodes/065-2.flac"), key: 65.00, start: 70474, end: 83306, fade: 4.71 },
    Rec { flac: include_bytes!("../../samples/rhodes/071-1.flac"), key: 71.03, start: 63795, end: 78212, fade: 4.81 },
    Rec { flac: include_bytes!("../../samples/rhodes/071-2.flac"), key: 71.03, start: 65395, end: 78133, fade: 5.64 },
    Rec { flac: include_bytes!("../../samples/rhodes/076-1.flac"), key: 76.04, start: 59453, end: 73782, fade: 10.21 },
    Rec { flac: include_bytes!("../../samples/rhodes/076-2.flac"), key: 76.04, start: 60352, end: 73908, fade: 9.26 },
    Rec { flac: include_bytes!("../../samples/rhodes/081-1.flac"), key: 81.04, start: 54504, end: 69665, fade: 6.51 },
    Rec { flac: include_bytes!("../../samples/rhodes/081-2.flac"), key: 81.04, start: 56904, end: 69745, fade: 7.16 },
    Rec { flac: include_bytes!("../../samples/rhodes/086-1.flac"), key: 86.04, start: 47051, end: 65479, fade: 7.31 },
    Rec { flac: include_bytes!("../../samples/rhodes/086-2.flac"), key: 86.04, start: 44651, end: 65446, fade: 7.80 },
    Rec { flac: include_bytes!("../../samples/rhodes/091-1.flac"), key: 91.06, start: 45994, end: 61192, fade: 14.77 },
    Rec { flac: include_bytes!("../../samples/rhodes/091-2.flac"), key: 91.06, start: 43594, end: 61195, fade: 15.38 },
    Rec { flac: include_bytes!("../../samples/rhodes/096-1.flac"), key: 96.06, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/rhodes/096-2.flac"), key: 96.06, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/fm_piano/028-1.flac"), key: 28.03, start: 80486, end: 92124, fade: 2.93 },
    Rec { flac: include_bytes!("../../samples/fm_piano/028-2.flac"), key: 28.03, start: 80486, end: 92891, fade: 3.04 },
    Rec { flac: include_bytes!("../../samples/fm_piano/036-1.flac"), key: 36.02, start: 81488, end: 93712, fade: 3.15 },
    Rec { flac: include_bytes!("../../samples/fm_piano/036-2.flac"), key: 36.02, start: 81488, end: 93707, fade: 3.21 },
    Rec { flac: include_bytes!("../../samples/fm_piano/044-1.flac"), key: 44.01, start: 76122, end: 88760, fade: 4.35 },
    Rec { flac: include_bytes!("../../samples/fm_piano/044-2.flac"), key: 44.01, start: 76122, end: 88754, fade: 4.40 },
    Rec { flac: include_bytes!("../../samples/fm_piano/052-1.flac"), key: 52.01, start: 70320, end: 82943, fade: 5.19 },
    Rec { flac: include_bytes!("../../samples/fm_piano/052-2.flac"), key: 52.01, start: 70320, end: 82937, fade: 5.22 },
    Rec { flac: include_bytes!("../../samples/fm_piano/060-1.flac"), key: 60.01, start: 56455, end: 77385, fade: 6.07 },
    Rec { flac: include_bytes!("../../samples/fm_piano/060-2.flac"), key: 60.01, start: 56455, end: 77388, fade: 6.11 },
    Rec { flac: include_bytes!("../../samples/fm_piano/068-1.flac"), key: 68.00, start: 50549, end: 71366, fade: 8.60 },
    Rec { flac: include_bytes!("../../samples/fm_piano/068-2.flac"), key: 68.00, start: 50549, end: 71444, fade: 8.65 },
    Rec { flac: include_bytes!("../../samples/fm_piano/076-1.flac"), key: 76.00, start: 47819, end: 65349, fade: 10.24 },
    Rec { flac: include_bytes!("../../samples/fm_piano/076-2.flac"), key: 76.00, start: 48619, end: 65421, fade: 10.32 },
    Rec { flac: include_bytes!("../../samples/fm_piano/084-1.flac"), key: 84.00, start: 46673, end: 59462, fade: 12.00 },
    Rec { flac: include_bytes!("../../samples/fm_piano/084-2.flac"), key: 84.00, start: 45873, end: 59488, fade: 12.06 },
    Rec { flac: include_bytes!("../../samples/fm_piano/092-1.flac"), key: 91.99, start: 32716, end: 53533, fade: 17.10 },
    Rec { flac: include_bytes!("../../samples/fm_piano/092-2.flac"), key: 91.99, start: 32716, end: 53533, fade: 17.20 },
    Rec { flac: include_bytes!("../../samples/fm_piano/096-1.flac"), key: 96.02, start: 29736, end: 50526, fade: 17.13 },
    Rec { flac: include_bytes!("../../samples/fm_piano/096-2.flac"), key: 96.02, start: 29736, end: 50556, fade: 17.18 },
    Rec { flac: include_bytes!("../../samples/organ/024-1.flac"), key: 23.97, start: 22768, end: 75604, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/030-1.flac"), key: 30.00, start: 17391, end: 61045, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/036-1.flac"), key: 35.97, start: 16988, end: 83814, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/042-1.flac"), key: 41.99, start: 24168, end: 64968, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/048-1.flac"), key: 47.97, start: 24168, end: 72616, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/054-1.flac"), key: 53.99, start: 19368, end: 57880, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/060-1.flac"), key: 59.99, start: 16968, end: 86063, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/066-1.flac"), key: 65.99, start: 16968, end: 65490, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/072-1.flac"), key: 71.99, start: 21768, end: 83155, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/078-1.flac"), key: 78.00, start: 24168, end: 90787, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/organ/084-1.flac"), key: 84.00, start: 16968, end: 75874, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/055-1.flac"), key: 55.00, start: 22400, end: 52611, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/059-1.flac"), key: 58.99, start: 19442, end: 43426, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/063-1.flac"), key: 63.00, start: 13526, end: 51848, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/067-1.flac"), key: 67.00, start: 19442, end: 56185, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/071-1.flac"), key: 70.99, start: 10568, end: 48877, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/075-1.flac"), key: 74.97, start: 22400, end: 48051, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/079-1.flac"), key: 79.00, start: 19442, end: 57818, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/083-1.flac"), key: 82.99, start: 22400, end: 60838, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/087-1.flac"), key: 86.97, start: 10568, end: 47396, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/091-1.flac"), key: 91.01, start: 13526, end: 55127, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/combo_organ/096-1.flac"), key: 96.01, start: 10568, end: 44171, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/acoustic/040-1.flac"), key: 39.91, start: 94206, end: 103993, fade: 3.43 },
    Rec { flac: include_bytes!("../../samples/acoustic/043-1.flac"), key: 42.92, start: 53051, end: 62904, fade: 15.33 },
    Rec { flac: include_bytes!("../../samples/acoustic/046-1.flac"), key: 45.93, start: 89398, end: 99884, fade: 5.46 },
    Rec { flac: include_bytes!("../../samples/acoustic/049-1.flac"), key: 48.90, start: 74466, end: 84920, fade: 9.43 },
    Rec { flac: include_bytes!("../../samples/acoustic/052-1.flac"), key: 51.93, start: 85679, end: 95630, fade: 6.47 },
    Rec { flac: include_bytes!("../../samples/acoustic/055-1.flac"), key: 54.94, start: 56705, end: 73230, fade: 14.60 },
    Rec { flac: include_bytes!("../../samples/acoustic/058-1.flac"), key: 57.89, start: 81284, end: 91376, fade: 5.12 },
    Rec { flac: include_bytes!("../../samples/acoustic/061-1.flac"), key: 60.89, start: 79077, end: 89187, fade: 5.79 },
    Rec { flac: include_bytes!("../../samples/acoustic/064-1.flac"), key: 63.87, start: 53400, end: 63782, fade: 11.52 },
    Rec { flac: include_bytes!("../../samples/acoustic/068-1.flac"), key: 67.89, start: 44846, end: 55165, fade: 7.31 },
    Rec { flac: include_bytes!("../../samples/acoustic/071-1.flac"), key: 70.89, start: 29123, end: 40606, fade: 30.91 },
    Rec { flac: include_bytes!("../../samples/acoustic/074-1.flac"), key: 73.87, start: 19301, end: 29516, fade: 23.72 },
    Rec { flac: include_bytes!("../../samples/acoustic/077-1.flac"), key: 77.00, start: 38960, end: 49133, fade: 14.40 },
    Rec { flac: include_bytes!("../../samples/acoustic/080-1.flac"), key: 79.86, start: 26988, end: 37280, fade: 15.40 },
    Rec { flac: include_bytes!("../../samples/acoustic/083-1.flac"), key: 82.85, start: 11673, end: 21879, fade: 40.89 },
    Rec { flac: include_bytes!("../../samples/nylon/040-1.flac"), key: 40.01, start: 94213, end: 103916, fade: 8.63 },
    Rec { flac: include_bytes!("../../samples/nylon/043-1.flac"), key: 43.09, start: 92195, end: 102266, fade: 7.74 },
    Rec { flac: include_bytes!("../../samples/nylon/047-1.flac"), key: 47.08, start: 82918, end: 99738, fade: 12.18 },
    Rec { flac: include_bytes!("../../samples/nylon/050-1.flac"), key: 50.04, start: 87138, end: 97143, fade: 10.47 },
    Rec { flac: include_bytes!("../../samples/nylon/053-1.flac"), key: 53.04, start: 84950, end: 95009, fade: 14.01 },
    Rec { flac: include_bytes!("../../samples/nylon/056-1.flac"), key: 56.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/nylon/059-1.flac"), key: 59.11, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/nylon/062-1.flac"), key: 62.08, start: 78342, end: 88436, fade: 19.55 },
    Rec { flac: include_bytes!("../../samples/nylon/065-1.flac"), key: 65.03, start: 73567, end: 86287, fade: 14.59 },
    Rec { flac: include_bytes!("../../samples/nylon/069-1.flac"), key: 69.03, start: 73170, end: 83357, fade: 8.45 },
    Rec { flac: include_bytes!("../../samples/nylon/072-1.flac"), key: 72.10, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/nylon/075-1.flac"), key: 75.04, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/nylon/078-1.flac"), key: 78.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/nylon/081-1.flac"), key: 81.09, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/nylon/084-1.flac"), key: 84.07, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ukulele/060-1.flac"), key: 60.01, start: 55495, end: 63079, fade: 7.10 },
    Rec { flac: include_bytes!("../../samples/ukulele/062-1.flac"), key: 62.04, start: 53968, end: 62020, fade: 12.25 },
    Rec { flac: include_bytes!("../../samples/ukulele/064-1.flac"), key: 64.01, start: 48599, end: 61137, fade: 10.01 },
    Rec { flac: include_bytes!("../../samples/ukulele/066-1.flac"), key: 66.05, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ukulele/069-1.flac"), key: 69.00, start: 49808, end: 58543, fade: 11.97 },
    Rec { flac: include_bytes!("../../samples/ukulele/071-1.flac"), key: 71.00, start: 45394, end: 57457, fade: 16.72 },
    Rec { flac: include_bytes!("../../samples/ukulele/073-1.flac"), key: 72.98, start: 43858, end: 56404, fade: 13.91 },
    Rec { flac: include_bytes!("../../samples/ukulele/075-1.flac"), key: 74.97, start: 31121, end: 39210, fade: 40.13 },
    Rec { flac: include_bytes!("../../samples/ukulele/077-1.flac"), key: 76.95, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ukulele/079-1.flac"), key: 78.94, start: 35777, end: 47346, fade: 32.61 },
    Rec { flac: include_bytes!("../../samples/ukulele/081-1.flac"), key: 80.92, start: 39624, end: 52121, fade: 26.86 },
    Rec { flac: include_bytes!("../../samples/ukulele/084-1.flac"), key: 83.99, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/guitar/037-1.flac"), key: 37.05, start: 96200, end: 105978, fade: 4.52 },
    Rec { flac: include_bytes!("../../samples/guitar/037-2.flac"), key: 37.05, start: 96200, end: 105964, fade: 3.49 },
    Rec { flac: include_bytes!("../../samples/guitar/040-1.flac"), key: 40.10, start: 94220, end: 103942, fade: 4.35 },
    Rec { flac: include_bytes!("../../samples/guitar/040-2.flac"), key: 40.10, start: 94220, end: 103926, fade: 4.42 },
    Rec { flac: include_bytes!("../../samples/guitar/045-1.flac"), key: 45.06, start: 90764, end: 100655, fade: 7.04 },
    Rec { flac: include_bytes!("../../samples/guitar/045-2.flac"), key: 45.06, start: 90764, end: 100661, fade: 6.78 },
    Rec { flac: include_bytes!("../../samples/guitar/048-1.flac"), key: 48.04, start: 88592, end: 98596, fade: 7.95 },
    Rec { flac: include_bytes!("../../samples/guitar/048-2.flac"), key: 48.04, start: 88592, end: 98589, fade: 11.00 },
    Rec { flac: include_bytes!("../../samples/guitar/051-1.flac"), key: 51.02, start: 85770, end: 96887, fade: 4.69 },
    Rec { flac: include_bytes!("../../samples/guitar/051-2.flac"), key: 51.02, start: 86410, end: 96489, fade: 4.94 },
    Rec { flac: include_bytes!("../../samples/guitar/054-1.flac"), key: 53.95, start: 81658, end: 94351, fade: 4.74 },
    Rec { flac: include_bytes!("../../samples/guitar/054-2.flac"), key: 53.95, start: 81018, end: 94572, fade: 4.43 },
    Rec { flac: include_bytes!("../../samples/guitar/057-1.flac"), key: 57.01, start: 82020, end: 92056, fade: 5.01 },
    Rec { flac: include_bytes!("../../samples/guitar/057-2.flac"), key: 57.01, start: 82020, end: 92058, fade: 3.52 },
    Rec { flac: include_bytes!("../../samples/guitar/060-1.flac"), key: 59.96, start: 79815, end: 90116, fade: 4.58 },
    Rec { flac: include_bytes!("../../samples/guitar/060-2.flac"), key: 59.96, start: 79815, end: 89875, fade: 4.57 },
    Rec { flac: include_bytes!("../../samples/guitar/063-1.flac"), key: 63.00, start: 77604, end: 87769, fade: 4.71 },
    Rec { flac: include_bytes!("../../samples/guitar/063-2.flac"), key: 63.00, start: 77604, end: 87786, fade: 4.78 },
    Rec { flac: include_bytes!("../../samples/guitar/066-1.flac"), key: 66.01, start: 71549, end: 85633, fade: 12.81 },
    Rec { flac: include_bytes!("../../samples/guitar/066-2.flac"), key: 66.01, start: 75389, end: 85578, fade: 12.44 },
    Rec { flac: include_bytes!("../../samples/guitar/069-1.flac"), key: 68.98, start: 73169, end: 83340, fade: 15.56 },
    Rec { flac: include_bytes!("../../samples/guitar/069-2.flac"), key: 68.98, start: 73169, end: 83370, fade: 7.62 },
    Rec { flac: include_bytes!("../../samples/guitar/072-1.flac"), key: 71.99, start: 70947, end: 81165, fade: 10.01 },
    Rec { flac: include_bytes!("../../samples/guitar/072-2.flac"), key: 71.99, start: 70947, end: 81228, fade: 9.14 },
    Rec { flac: include_bytes!("../../samples/guitar/075-1.flac"), key: 74.91, start: 62321, end: 78913, fade: 9.87 },
    Rec { flac: include_bytes!("../../samples/guitar/075-2.flac"), key: 74.91, start: 62321, end: 79018, fade: 11.14 },
    Rec { flac: include_bytes!("../../samples/guitar/078-1.flac"), key: 78.01, start: 66494, end: 76693, fade: 9.22 },
    Rec { flac: include_bytes!("../../samples/guitar/078-2.flac"), key: 78.01, start: 66494, end: 76738, fade: 11.98 },
    Rec { flac: include_bytes!("../../samples/guitar/081-1.flac"), key: 81.01, start: 62984, end: 74479, fade: 15.36 },
    Rec { flac: include_bytes!("../../samples/guitar/081-2.flac"), key: 81.01, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/guitar/084-1.flac"), key: 84.03, start: 57553, end: 72237, fade: 15.66 },
    Rec { flac: include_bytes!("../../samples/guitar/084-2.flac"), key: 84.03, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/guitar/086-1.flac"), key: 85.95, start: 54784, end: 70821, fade: 13.17 },
    Rec { flac: include_bytes!("../../samples/guitar/086-2.flac"), key: 85.95, start: 56064, end: 70820, fade: 17.90 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/040-1.flac"), key: 40.11, start: 94222, end: 103932, fade: 3.65 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/040-2.flac"), key: 40.11, start: 94222, end: 103917, fade: 3.47 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/043-1.flac"), key: 43.14, start: 92199, end: 101958, fade: 2.23 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/043-2.flac"), key: 43.14, start: 92199, end: 102262, fade: 2.59 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/046-1.flac"), key: 46.14, start: 90043, end: 99896, fade: 3.43 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/046-2.flac"), key: 46.14, start: 90043, end: 99881, fade: 2.98 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/049-1.flac"), key: 49.07, start: 87867, end: 98010, fade: 3.04 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/049-2.flac"), key: 49.07, start: 87867, end: 97777, fade: 4.40 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/052-1.flac"), key: 52.09, start: 85682, end: 95734, fade: 6.79 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/052-2.flac"), key: 52.09, start: 85682, end: 95919, fade: 2.17 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/055-1.flac"), key: 55.09, start: 83488, end: 93729, fade: 9.75 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/055-2.flac"), key: 55.09, start: 78368, end: 93749, fade: 15.20 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/058-1.flac"), key: 58.11, start: 81287, end: 91398, fade: 6.46 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/058-2.flac"), key: 58.11, start: 81287, end: 91396, fade: 6.07 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/061-1.flac"), key: 61.08, start: 79079, end: 89313, fade: 8.13 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/061-2.flac"), key: 61.08, start: 79079, end: 89200, fade: 8.48 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/064-1.flac"), key: 64.04, start: 76866, end: 87042, fade: 6.87 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/064-2.flac"), key: 64.04, start: 76866, end: 87046, fade: 7.14 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/067-1.flac"), key: 67.06, start: 74649, end: 84901, fade: 9.94 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/067-2.flac"), key: 67.06, start: 74649, end: 84819, fade: 9.75 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/070-1.flac"), key: 70.02, start: 66029, end: 82712, fade: 9.49 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/070-2.flac"), key: 70.02, start: 66029, end: 82650, fade: 11.99 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/073-1.flac"), key: 72.96, start: 63805, end: 80359, fade: 7.25 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/073-2.flac"), key: 72.96, start: 67645, end: 80500, fade: 9.23 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/076-1.flac"), key: 75.93, start: 61578, end: 78153, fade: 7.75 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/076-2.flac"), key: 75.93, start: 66058, end: 78287, fade: 7.18 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/079-1.flac"), key: 78.91, start: 60630, end: 75973, fade: 16.05 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/079-2.flac"), key: 78.91, start: 65750, end: 75969, fade: 10.26 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/082-1.flac"), key: 81.89, start: 57120, end: 73781, fade: 11.83 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/082-2.flac"), key: 81.89, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/086-1.flac"), key: 85.86, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/guitar_hollow/086-2.flac"), key: 85.86, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/039-1.flac"), key: 39.32, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/042-1.flac"), key: 42.48, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/045-1.flac"), key: 45.48, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/049-1.flac"), key: 49.42, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/052-1.flac"), key: 52.44, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/056-1.flac"), key: 55.58, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/058-1.flac"), key: 58.29, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/061-1.flac"), key: 61.41, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/067-1.flac"), key: 67.14, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/banjo/071-1.flac"), key: 71.08, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bass/023-1.flac"), key: 23.02, start: 61121, end: 68121, fade: 2.27 },
    Rec { flac: include_bytes!("../../samples/bass/023-2.flac"), key: 23.02, start: 61601, end: 68604, fade: 2.67 },
    Rec { flac: include_bytes!("../../samples/bass/026-1.flac"), key: 26.03, start: 62035, end: 69229, fade: 2.72 },
    Rec { flac: include_bytes!("../../samples/bass/026-2.flac"), key: 26.03, start: 61555, end: 68748, fade: 3.60 },
    Rec { flac: include_bytes!("../../samples/bass/029-1.flac"), key: 29.09, start: 62405, end: 69553, fade: 2.29 },
    Rec { flac: include_bytes!("../../samples/bass/029-2.flac"), key: 29.09, start: 62405, end: 69534, fade: 3.44 },
    Rec { flac: include_bytes!("../../samples/bass/032-1.flac"), key: 32.01, start: 62703, end: 70118, fade: 2.86 },
    Rec { flac: include_bytes!("../../samples/bass/032-2.flac"), key: 32.01, start: 62703, end: 70106, fade: 2.49 },
    Rec { flac: include_bytes!("../../samples/bass/035-1.flac"), key: 35.07, start: 62964, end: 70348, fade: 2.33 },
    Rec { flac: include_bytes!("../../samples/bass/035-2.flac"), key: 35.07, start: 62964, end: 70334, fade: 3.82 },
    Rec { flac: include_bytes!("../../samples/bass/038-1.flac"), key: 38.02, start: 62376, end: 69584, fade: 2.10 },
    Rec { flac: include_bytes!("../../samples/bass/038-2.flac"), key: 38.02, start: 62376, end: 69572, fade: 3.97 },
    Rec { flac: include_bytes!("../../samples/bass/041-1.flac"), key: 40.96, start: 61355, end: 68804, fade: 2.70 },
    Rec { flac: include_bytes!("../../samples/bass/041-2.flac"), key: 40.96, start: 61355, end: 68799, fade: 3.16 },
    Rec { flac: include_bytes!("../../samples/bass/044-1.flac"), key: 44.01, start: 60292, end: 67697, fade: 2.86 },
    Rec { flac: include_bytes!("../../samples/bass/044-2.flac"), key: 44.01, start: 60292, end: 67689, fade: 2.79 },
    Rec { flac: include_bytes!("../../samples/bass/047-1.flac"), key: 46.98, start: 59147, end: 66546, fade: 2.99 },
    Rec { flac: include_bytes!("../../samples/bass/047-2.flac"), key: 46.98, start: 59147, end: 66541, fade: 2.81 },
    Rec { flac: include_bytes!("../../samples/bass/050-1.flac"), key: 49.95, start: 57993, end: 65540, fade: 5.12 },
    Rec { flac: include_bytes!("../../samples/bass/050-2.flac"), key: 49.95, start: 57993, end: 65533, fade: 4.70 },
    Rec { flac: include_bytes!("../../samples/bass/053-1.flac"), key: 52.92, start: 56831, end: 64572, fade: 2.85 },
    Rec { flac: include_bytes!("../../samples/bass/053-2.flac"), key: 52.92, start: 56831, end: 64432, fade: 2.85 },
    Rec { flac: include_bytes!("../../samples/bass/056-1.flac"), key: 55.89, start: 55664, end: 63341, fade: 3.00 },
    Rec { flac: include_bytes!("../../samples/bass/056-2.flac"), key: 55.89, start: 55664, end: 63343, fade: 3.00 },
    Rec { flac: include_bytes!("../../samples/bass/059-1.flac"), key: 58.84, start: 54491, end: 62042, fade: 10.17 },
    Rec { flac: include_bytes!("../../samples/bass/059-2.flac"), key: 58.84, start: 54491, end: 62044, fade: 8.95 },
    Rec { flac: include_bytes!("../../samples/bass/062-1.flac"), key: 61.81, start: 52834, end: 61019, fade: 4.14 },
    Rec { flac: include_bytes!("../../samples/bass/062-2.flac"), key: 61.81, start: 53314, end: 61085, fade: 5.09 },
    Rec { flac: include_bytes!("../../samples/bass/064-1.flac"), key: 63.80, start: 51568, end: 60257, fade: 5.83 },
    Rec { flac: include_bytes!("../../samples/bass/064-2.flac"), key: 63.80, start: 50608, end: 60188, fade: 8.97 },
    Rec { flac: include_bytes!("../../samples/bass_pick/023-1.flac"), key: 23.08, start: 61611, end: 68591, fade: 4.00 },
    Rec { flac: include_bytes!("../../samples/bass_pick/023-2.flac"), key: 23.08, start: 61611, end: 68593, fade: 3.53 },
    Rec { flac: include_bytes!("../../samples/bass_pick/026-1.flac"), key: 26.16, start: 62052, end: 69217, fade: 3.74 },
    Rec { flac: include_bytes!("../../samples/bass_pick/026-2.flac"), key: 26.16, start: 59652, end: 70690, fade: 3.79 },
    Rec { flac: include_bytes!("../../samples/bass_pick/029-1.flac"), key: 29.12, start: 62409, end: 69526, fade: 2.00 },
    Rec { flac: include_bytes!("../../samples/bass_pick/029-2.flac"), key: 29.12, start: 62409, end: 69523, fade: 2.63 },
    Rec { flac: include_bytes!("../../samples/bass_pick/032-1.flac"), key: 32.06, start: 62706, end: 70090, fade: 2.65 },
    Rec { flac: include_bytes!("../../samples/bass_pick/032-2.flac"), key: 32.06, start: 62706, end: 70083, fade: 2.58 },
    Rec { flac: include_bytes!("../../samples/bass_pick/035-1.flac"), key: 34.99, start: 62958, end: 70352, fade: 2.85 },
    Rec { flac: include_bytes!("../../samples/bass_pick/035-2.flac"), key: 34.99, start: 62958, end: 70354, fade: 3.03 },
    Rec { flac: include_bytes!("../../samples/bass_pick/038-1.flac"), key: 37.99, start: 62374, end: 69577, fade: 2.52 },
    Rec { flac: include_bytes!("../../samples/bass_pick/038-2.flac"), key: 37.99, start: 62374, end: 69575, fade: 2.54 },
    Rec { flac: include_bytes!("../../samples/bass_pick/041-1.flac"), key: 41.02, start: 61358, end: 68777, fade: 2.95 },
    Rec { flac: include_bytes!("../../samples/bass_pick/041-2.flac"), key: 41.02, start: 61358, end: 68778, fade: 3.04 },
    Rec { flac: include_bytes!("../../samples/bass_pick/044-1.flac"), key: 43.96, start: 60291, end: 67703, fade: 3.41 },
    Rec { flac: include_bytes!("../../samples/bass_pick/044-2.flac"), key: 43.96, start: 60291, end: 67932, fade: 3.77 },
    Rec { flac: include_bytes!("../../samples/bass_pick/047-1.flac"), key: 46.95, start: 59146, end: 66583, fade: 2.98 },
    Rec { flac: include_bytes!("../../samples/bass_pick/047-2.flac"), key: 46.95, start: 59146, end: 66556, fade: 3.44 },
    Rec { flac: include_bytes!("../../samples/bass_pick/050-1.flac"), key: 49.90, start: 57992, end: 65561, fade: 3.56 },
    Rec { flac: include_bytes!("../../samples/bass_pick/050-2.flac"), key: 49.90, start: 57992, end: 65558, fade: 3.23 },
    Rec { flac: include_bytes!("../../samples/bass_pick/053-1.flac"), key: 52.87, start: 56831, end: 64317, fade: 3.60 },
    Rec { flac: include_bytes!("../../samples/bass_pick/053-2.flac"), key: 52.87, start: 56831, end: 64312, fade: 2.97 },
    Rec { flac: include_bytes!("../../samples/bass_pick/056-1.flac"), key: 55.96, start: 55665, end: 63207, fade: 3.09 },
    Rec { flac: include_bytes!("../../samples/bass_pick/056-2.flac"), key: 55.96, start: 55665, end: 63197, fade: 3.31 },
    Rec { flac: include_bytes!("../../samples/bass_pick/059-1.flac"), key: 58.88, start: 54492, end: 62227, fade: 4.77 },
    Rec { flac: include_bytes!("../../samples/bass_pick/059-2.flac"), key: 58.88, start: 54492, end: 62035, fade: 4.53 },
    Rec { flac: include_bytes!("../../samples/bass_pick/063-1.flac"), key: 62.84, start: 52921, end: 60560, fade: 5.92 },
    Rec { flac: include_bytes!("../../samples/bass_pick/063-2.flac"), key: 62.84, start: 52921, end: 60558, fade: 4.65 },
    Rec { flac: include_bytes!("../../samples/violin/055-1.flac"), key: 55.00, start: 16484, end: 38239, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/060-1.flac"), key: 60.05, start: 13526, end: 35071, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/064-1.flac"), key: 63.98, start: 10568, end: 43682, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/violin/069-1.flac"), key: 69.11, start: 16484, end: 52488, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/strings/083-1.flac"), key: 83.01, start: 98080, end: 136457, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/strings_trem/072-1.flac"), key: 72.00, start: 22400, end: 54469, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/076-1.flac"), key: 76.00, start: 10568, end: 38762, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/083-1.flac"), key: 83.01, start: 22400, end: 48027, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/strings_trem/086-1.flac"), key: 86.00, start: 16484, end: 51020, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/folk_harp/036-1.flac"), key: 36.31, start: 70636, end: 81382, fade: 5.73 },
    Rec { flac: include_bytes!("../../samples/folk_harp/040-1.flac"), key: 40.10, start: 63927, end: 79502, fade: 4.54 },
    Rec { flac: include_bytes!("../../samples/folk_harp/044-1.flac"), key: 44.08, start: 66738, end: 76606, fade: 2.80 },
    Rec { flac: include_bytes!("../../samples/folk_harp/048-1.flac"), key: 47.98, start: 62991, end: 74274, fade: 8.61 },
    Rec { flac: include_bytes!("../../samples/folk_harp/052-1.flac"), key: 52.02, start: 56028, end: 72136, fade: 3.99 },
    Rec { flac: include_bytes!("../../samples/folk_harp/056-1.flac"), key: 55.99, start: 59287, end: 69313, fade: 10.08 },
    Rec { flac: include_bytes!("../../samples/folk_harp/060-1.flac"), key: 59.97, start: 56775, end: 66839, fade: 4.40 },
    Rec { flac: include_bytes!("../../samples/folk_harp/064-1.flac"), key: 64.00, start: 51053, end: 64352, fade: 15.27 },
    Rec { flac: include_bytes!("../../samples/folk_harp/068-1.flac"), key: 67.98, start: 47243, end: 61996, fade: 11.02 },
    Rec { flac: include_bytes!("../../samples/folk_harp/072-1.flac"), key: 71.97, start: 42787, end: 59340, fade: 6.79 },
    Rec { flac: include_bytes!("../../samples/folk_harp/076-1.flac"), key: 75.96, start: 45366, end: 56937, fade: 14.74 },
    Rec { flac: include_bytes!("../../samples/folk_harp/080-1.flac"), key: 80.01, start: 38341, end: 54381, fade: 13.09 },
    Rec { flac: include_bytes!("../../samples/folk_harp/084-1.flac"), key: 83.98, start: 35153, end: 51821, fade: 24.94 },
    Rec { flac: include_bytes!("../../samples/folk_harp/088-1.flac"), key: 88.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/folk_harp/092-1.flac"), key: 91.99, start: 0, end: 0, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/piccolo/079-1.flac"), key: 79.02, start: 18642, end: 41662, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/084-1.flac"), key: 84.07, start: 11126, end: 32270, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/091-1.flac"), key: 90.99, start: 14884, end: 33142, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/096-1.flac"), key: 95.95, start: 22400, end: 36814, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/piccolo/103-1.flac"), key: 103.01, start: 18642, end: 38789, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/050-1.flac"), key: 49.98, start: 23040, end: 37617, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/058-1.flac"), key: 58.01, start: 14884, end: 29431, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/062-1.flac"), key: 61.99, start: 18642, end: 33007, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/070-1.flac"), key: 70.01, start: 11126, end: 25518, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/074-1.flac"), key: 74.01, start: 7368, end: 21777, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/082-1.flac"), key: 82.03, start: 7368, end: 23662, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/086-1.flac"), key: 86.05, start: 18642, end: 34957, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet/089-1.flac"), key: 89.02, start: 11126, end: 27469, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/recorder/084-1.flac"), key: 84.04, start: 18642, end: 39770, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/recorder/088-1.flac"), key: 88.04, start: 22400, end: 42551, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/069-1.flac"), key: 69.01, start: 22400, end: 45388, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/073-1.flac"), key: 72.98, start: 7368, end: 26632, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/076-1.flac"), key: 75.99, start: 22400, end: 44469, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/080-1.flac"), key: 80.10, start: 22400, end: 36754, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/ocarina/085-1.flac"), key: 85.00, start: 14884, end: 29267, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/060-1.flac"), key: 60.01, start: 10646, end: 28242, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/064-1.flac"), key: 64.00, start: 14564, end: 28833, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/072-1.flac"), key: 72.00, start: 14564, end: 26605, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/076-1.flac"), key: 75.99, start: 22400, end: 35169, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/079-1.flac"), key: 79.00, start: 18482, end: 32857, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/084-1.flac"), key: 84.02, start: 22400, end: 35964, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/088-1.flac"), key: 87.99, start: 22400, end: 38367, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/091-1.flac"), key: 91.05, start: 22400, end: 36775, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/harmonica/096-1.flac"), key: 96.03, start: 19000, end: 31009, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/047-1.flac"), key: 47.24, start: 22400, end: 41729, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/050-1.flac"), key: 50.30, start: 14799, end: 40399, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/054-1.flac"), key: 54.07, start: 14884, end: 40849, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/055-1.flac"), key: 55.21, start: 22400, end: 40838, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/057-1.flac"), key: 57.22, start: 22400, end: 42690, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/059-1.flac"), key: 59.15, start: 18642, end: 39682, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/060-1.flac"), key: 60.17, start: 11126, end: 30394, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/062-1.flac"), key: 62.25, start: 14884, end: 32307, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/064-1.flac"), key: 64.14, start: 18642, end: 37816, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/066-1.flac"), key: 66.18, start: 18642, end: 38924, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/067-1.flac"), key: 67.16, start: 7368, end: 27442, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/069-1.flac"), key: 69.17, start: 14884, end: 37007, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/071-1.flac"), key: 71.14, start: 7368, end: 21833, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/072-1.flac"), key: 72.21, start: 22400, end: 42531, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/074-1.flac"), key: 74.16, start: 14472, end: 40333, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/076-1.flac"), key: 76.21, start: 18642, end: 36940, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/accordion/079-1.flac"), key: 79.07, start: 22400, end: 36818, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/trumpet_mute/081-1.flac"), key: 81.00, start: 14884, end: 30195, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/marimba/089-1.flac"), key: 89.04, start: 17137, end: 22291, fade: 22.40 },
    Rec { flac: include_bytes!("../../samples/marimba/096-1.flac"), key: 96.10, start: 12136, end: 18519, fade: 23.07 },
    Rec { flac: include_bytes!("../../samples/xylophone/067-1.flac"), key: 67.12, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/072-1.flac"), key: 72.12, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/079-1.flac"), key: 79.16, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/084-1.flac"), key: 84.14, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/091-1.flac"), key: 90.92, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/096-1.flac"), key: 95.94, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/103-1.flac"), key: 103.21, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/xylophone/108-1.flac"), key: 108.19, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/vibraphone/053-1.flac"), key: 53.00, start: 0, end: 0, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/kalimba/046-1.flac"), key: 46.49, start: 29997, end: 40448, fade: 10.53 },
    Rec { flac: include_bytes!("../../samples/kalimba/051-1.flac"), key: 51.35, start: 30416, end: 39287, fade: 16.74 },
    Rec { flac: include_bytes!("../../samples/kalimba/056-1.flac"), key: 55.62, start: 27922, end: 37741, fade: 10.47 },
    Rec { flac: include_bytes!("../../samples/kalimba/059-1.flac"), key: 58.61, start: 27960, end: 36438, fade: 8.48 },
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
    Rec { flac: include_bytes!("../../samples/hand_chimes/060-1.flac"), key: 60.14, start: 72296, end: 87585, fade: 2.43 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/064-1.flac"), key: 64.06, start: 68652, end: 86353, fade: 2.20 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/068-1.flac"), key: 68.02, start: 69802, end: 84962, fade: 4.37 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/072-1.flac"), key: 72.01, start: 66947, end: 83817, fade: 8.18 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/076-1.flac"), key: 76.03, start: 66486, end: 82528, fade: 10.90 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/080-1.flac"), key: 80.03, start: 63621, end: 81237, fade: 4.79 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/084-1.flac"), key: 84.01, start: 67153, end: 79955, fade: 10.33 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/088-1.flac"), key: 88.04, start: 57882, end: 78664, fade: 13.54 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/092-1.flac"), key: 92.05, start: 56610, end: 77399, fade: 18.17 },
    Rec { flac: include_bytes!("../../samples/hand_chimes/096-1.flac"), key: 96.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/balafon/061-1.flac"), key: 61.06, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/balafon/065-1.flac"), key: 65.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/balafon/072-1.flac"), key: 71.74, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/balafon/077-1.flac"), key: 76.99, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/balafon/084-1.flac"), key: 84.05, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/balafon/089-1.flac"), key: 88.90, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/062-1.flac"), key: 61.84, start: 19282, end: 40905, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/066-1.flac"), key: 65.91, start: 16164, end: 50800, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/070-1.flac"), key: 70.03, start: 22400, end: 49191, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/074-1.flac"), key: 74.22, start: 9928, end: 30328, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/078-1.flac"), key: 78.09, start: 16164, end: 37961, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/erhu/081-1.flac"), key: 81.23, start: 16164, end: 36681, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/047-1.flac"), key: 46.98, start: 66062, end: 75938, fade: 5.58 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/049-1.flac"), key: 49.00, start: 65038, end: 75447, fade: 5.17 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/051-1.flac"), key: 51.19, start: 60813, end: 74202, fade: 3.00 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/054-1.flac"), key: 54.02, start: 62459, end: 72716, fade: 7.38 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/056-1.flac"), key: 56.14, start: 61422, end: 71433, fade: 8.39 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/059-1.flac"), key: 59.06, start: 56018, end: 70291, fade: 3.95 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/061-1.flac"), key: 61.47, start: 52416, end: 69224, fade: 9.97 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/063-1.flac"), key: 63.06, start: 55205, end: 68040, fade: 11.65 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/066-1.flac"), key: 65.92, start: 54908, end: 66488, fade: 18.49 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/068-1.flac"), key: 67.93, start: 53855, end: 65458, fade: 22.04 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/071-1.flac"), key: 70.96, start: 47154, end: 63738, fade: 19.30 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/073-1.flac"), key: 72.98, start: 49298, end: 62715, fade: 15.37 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/075-1.flac"), key: 75.01, start: 51441, end: 61670, fade: 11.19 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/078-1.flac"), key: 77.94, start: 49853, end: 60102, fade: 12.80 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/080-1.flac"), key: 79.94, start: 48794, end: 59002, fade: 16.02 },
    Rec { flac: include_bytes!("../../samples/dan_tranh/083-1.flac"), key: 82.91, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/didgeridoo/037-1.flac"), key: 37.00, start: 64000, end: 147284, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/055-1.flac"), key: 55.02, start: 10646, end: 27402, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/058-1.flac"), key: 58.00, start: 14564, end: 36217, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/061-1.flac"), key: 60.72, start: 22400, end: 40878, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/064-1.flac"), key: 64.14, start: 22400, end: 34275, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/067-1.flac"), key: 66.95, start: 18482, end: 31401, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/070-1.flac"), key: 70.10, start: 18482, end: 31194, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/073-1.flac"), key: 73.11, start: 14564, end: 36220, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/076-1.flac"), key: 75.94, start: 18240, end: 39048, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/079-1.flac"), key: 78.96, start: 18482, end: 32839, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/082-1.flac"), key: 82.03, start: 22400, end: 36807, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/085-1.flac"), key: 85.21, start: 22400, end: 35989, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/088-1.flac"), key: 88.17, start: 6728, end: 26711, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/091-1.flac"), key: 91.00, start: 22400, end: 35212, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/094-1.flac"), key: 94.46, start: 14564, end: 28979, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/pipes/096-1.flac"), key: 96.00, start: 10646, end: 31427, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/bowed_cymbal/078-1.flac"), key: 78.00, start: 169214, end: 191261, fade: 3.20 },
    Rec { flac: include_bytes!("../../samples/voice/036-1.flac"), key: 36.00, start: 10586, end: 35928, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/039-1.flac"), key: 39.07, start: 22400, end: 47053, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/042-1.flac"), key: 41.94, start: 22400, end: 45313, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/045-1.flac"), key: 44.69, start: 22400, end: 55080, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/048-1.flac"), key: 47.80, start: 13526, end: 34811, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/051-1.flac"), key: 50.59, start: 22400, end: 43869, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/054-1.flac"), key: 53.53, start: 22400, end: 44093, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/voice/058-1.flac"), key: 57.60, start: 16484, end: 49699, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/055-1.flac"), key: 54.98, start: 13768, end: 25310, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/059-1.flac"), key: 58.79, start: 18400, end: 25493, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/062-1.flac"), key: 61.94, start: 11840, end: 19595, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/064-1.flac"), key: 63.91, start: 12004, end: 20080, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/067-1.flac"), key: 66.82, start: 8014, end: 20081, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/069-1.flac"), key: 68.86, start: 13920, end: 21055, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/071-1.flac"), key: 70.69, start: 6240, end: 14947, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/076-1.flac"), key: 75.96, start: 8840, end: 18013, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/079-1.flac"), key: 79.16, start: 9823, end: 17544, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/081-1.flac"), key: 80.77, start: 7200, end: 17311, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/083-1.flac"), key: 82.97, start: 9332, end: 19369, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/086-1.flac"), key: 86.21, start: 7108, end: 16733, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano/088-1.flac"), key: 87.90, start: 8756, end: 20242, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/051-1.flac"), key: 51.50, start: 6568, end: 13792, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/055-1.flac"), key: 55.35, start: 9512, end: 19288, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/058-1.flac"), key: 57.54, start: 5920, end: 16514, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/059-1.flac"), key: 59.23, start: 11370, end: 20826, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/064-1.flac"), key: 64.04, start: 6720, end: 14039, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/067-1.flac"), key: 67.11, start: 7520, end: 18559, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/069-1.flac"), key: 68.92, start: 9352, end: 18889, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/071-1.flac"), key: 70.99, start: 13768, end: 24392, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/074-1.flac"), key: 74.03, start: 10080, end: 20673, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/076-1.flac"), key: 76.01, start: 14280, end: 24379, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/079-1.flac"), key: 79.33, start: 11869, end: 21419, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/081-1.flac"), key: 81.27, start: 11360, end: 18556, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/083-1.flac"), key: 83.43, start: 13972, end: 21142, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/086-1.flac"), key: 86.15, start: 5920, end: 15063, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/soprano_oh/088-1.flac"), key: 87.96, start: 5920, end: 13598, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/048-1.flac"), key: 47.68, start: 9493, end: 26136, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/050-1.flac"), key: 49.60, start: 8138, end: 29403, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/052-1.flac"), key: 51.55, start: 8849, end: 26016, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/054-1.flac"), key: 53.60, start: 7368, end: 26497, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/056-1.flac"), key: 55.68, start: 9505, end: 25910, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/058-1.flac"), key: 57.62, start: 8711, end: 25900, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/060-1.flac"), key: 60.02, start: 16968, end: 38053, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/062-1.flac"), key: 62.11, start: 19360, end: 37451, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/064-1.flac"), key: 64.14, start: 16968, end: 41083, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/066-1.flac"), key: 66.32, start: 9768, end: 32766, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/068-1.flac"), key: 68.13, start: 16968, end: 36132, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/070-1.flac"), key: 70.13, start: 16968, end: 35301, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/072-1.flac"), key: 72.06, start: 14568, end: 32733, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/074-1.flac"), key: 74.13, start: 7368, end: 22698, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/076-1.flac"), key: 76.41, start: 14568, end: 35652, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor/079-1.flac"), key: 79.35, start: 14568, end: 30865, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/048-1.flac"), key: 47.74, start: 10077, end: 24200, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/050-1.flac"), key: 49.82, start: 10702, end: 28745, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/051-1.flac"), key: 51.50, start: 10170, end: 26471, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/054-1.flac"), key: 53.78, start: 12799, end: 27096, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/056-1.flac"), key: 56.07, start: 9768, end: 27020, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/058-1.flac"), key: 57.98, start: 8872, end: 29207, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/060-1.flac"), key: 60.21, start: 16968, end: 34156, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/062-1.flac"), key: 62.28, start: 16968, end: 31429, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/064-1.flac"), key: 64.23, start: 16968, end: 33205, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/066-1.flac"), key: 66.16, start: 14568, end: 37550, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/068-1.flac"), key: 68.17, start: 16968, end: 34215, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/070-1.flac"), key: 70.20, start: 14568, end: 39459, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/072-1.flac"), key: 72.11, start: 12168, end: 38139, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/074-1.flac"), key: 74.04, start: 12168, end: 31340, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/076-1.flac"), key: 76.37, start: 7368, end: 25574, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tenor_oh/079-1.flac"), key: 79.26, start: 7368, end: 26596, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/041-1.flac"), key: 40.95, start: 13768, end: 34054, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/043-1.flac"), key: 42.78, start: 13768, end: 32700, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/045-1.flac"), key: 45.03, start: 19040, end: 38165, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/047-1.flac"), key: 46.79, start: 18568, end: 38770, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/049-1.flac"), key: 48.88, start: 18568, end: 53080, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/053-1.flac"), key: 52.99, start: 8968, end: 38333, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/055-1.flac"), key: 54.90, start: 11368, end: 30685, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone/058-1.flac"), key: 57.92, start: 16168, end: 37790, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/041-1.flac"), key: 41.14, start: 18568, end: 43338, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/043-1.flac"), key: 42.81, start: 16168, end: 40575, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/045-1.flac"), key: 44.90, start: 13768, end: 35717, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/047-1.flac"), key: 47.03, start: 11368, end: 35412, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/049-1.flac"), key: 48.83, start: 18568, end: 42573, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/052-1.flac"), key: 51.92, start: 18568, end: 39184, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/054-1.flac"), key: 54.00, start: 8968, end: 30492, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/baritone_oh/059-1.flac"), key: 59.12, start: 16168, end: 49459, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/049-1.flac"), key: 49.32, start: 7368, end: 21577, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/052-1.flac"), key: 52.34, start: 22400, end: 48478, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/055-1.flac"), key: 55.43, start: 14884, end: 36848, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/059-1.flac"), key: 58.54, start: 22400, end: 37698, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/062-1.flac"), key: 62.31, start: 7368, end: 21922, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/065-1.flac"), key: 65.36, start: 22400, end: 36754, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/070-1.flac"), key: 70.35, start: 14884, end: 34971, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/073-1.flac"), key: 73.46, start: 11126, end: 30280, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/076-1.flac"), key: 76.46, start: 22400, end: 45431, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/081-1.flac"), key: 80.59, start: 22400, end: 46453, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/clarinet_bass/084-1.flac"), key: 83.65, start: 18642, end: 34993, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/celesta/060-1.flac"), key: 60.13, start: 67656, end: 77362, fade: 15.32 },
    Rec { flac: include_bytes!("../../samples/celesta/063-1.flac"), key: 63.10, start: 63525, end: 75165, fade: 14.09 },
    Rec { flac: include_bytes!("../../samples/celesta/066-1.flac"), key: 66.08, start: 61309, end: 72835, fade: 10.78 },
    Rec { flac: include_bytes!("../../samples/celesta/069-1.flac"), key: 69.00, start: 60049, end: 70666, fade: 9.06 },
    Rec { flac: include_bytes!("../../samples/celesta/072-1.flac"), key: 72.10, start: 56867, end: 68476, fade: 19.71 },
    Rec { flac: include_bytes!("../../samples/celesta/075-1.flac"), key: 75.09, start: 55602, end: 66091, fade: 13.73 },
    Rec { flac: include_bytes!("../../samples/celesta/078-1.flac"), key: 78.10, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/celesta/081-1.flac"), key: 81.00, start: 50664, end: 61719, fade: 7.11 },
    Rec { flac: include_bytes!("../../samples/celesta/084-1.flac"), key: 84.10, start: 51793, end: 59485, fade: 21.44 },
    Rec { flac: include_bytes!("../../samples/celesta/087-1.flac"), key: 87.10, start: 45240, end: 57259, fade: 14.76 },
    Rec { flac: include_bytes!("../../samples/celesta/090-1.flac"), key: 90.10, start: 43966, end: 55022, fade: 22.27 },
    Rec { flac: include_bytes!("../../samples/celesta/093-1.flac"), key: 93.01, start: 41731, end: 52745, fade: 20.25 },
    Rec { flac: include_bytes!("../../samples/celesta/096-1.flac"), key: 96.11, start: 39496, end: 50520, fade: 21.51 },
    Rec { flac: include_bytes!("../../samples/celesta/099-1.flac"), key: 99.12, start: 42859, end: 50543, fade: 15.03 },
    Rec { flac: include_bytes!("../../samples/celesta/102-1.flac"), key: 102.14, start: 42862, end: 50535, fade: 27.90 },
    Rec { flac: include_bytes!("../../samples/celesta/105-1.flac"), key: 105.13, start: 42385, end: 50537, fade: 31.10 },
    Rec { flac: include_bytes!("../../samples/celesta/108-1.flac"), key: 108.18, start: 41907, end: 50557, fade: 29.20 },
    Rec { flac: include_bytes!("../../samples/hang/057-1.flac"), key: 57.30, start: 39944, end: 53245, fade: 28.31 },
    Rec { flac: include_bytes!("../../samples/hang/062-1.flac"), key: 62.04, start: 39835, end: 52699, fade: 23.64 },
    Rec { flac: include_bytes!("../../samples/hang/064-1.flac"), key: 64.02, start: 40173, end: 52346, fade: 22.80 },
    Rec { flac: include_bytes!("../../samples/hang/065-1.flac"), key: 65.03, start: 36821, end: 52129, fade: 16.65 },
    Rec { flac: include_bytes!("../../samples/hang/067-1.flac"), key: 67.14, start: 36517, end: 51950, fade: 26.45 },
    Rec { flac: include_bytes!("../../samples/hang/069-1.flac"), key: 69.00, start: 38769, end: 51635, fade: 17.17 },
    Rec { flac: include_bytes!("../../samples/hang/070-1.flac"), key: 70.00, start: 37976, end: 51421, fade: 18.36 },
    Rec { flac: include_bytes!("../../samples/hang/072-1.flac"), key: 72.10, start: 38307, end: 51179, fade: 19.70 },
    Rec { flac: include_bytes!("../../samples/hang/074-1.flac"), key: 74.02, start: 40557, end: 50731, fade: 29.00 },
    Rec { flac: include_bytes!("../../samples/carillon/061-1.flac"), key: 60.76, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/064-1.flac"), key: 63.78, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/066-1.flac"), key: 66.48, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/070-1.flac"), key: 69.56, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/073-1.flac"), key: 72.72, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/076-1.flac"), key: 75.70, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/079-1.flac"), key: 78.52, start: 96896, end: 122444, fade: 20.28 },
    Rec { flac: include_bytes!("../../samples/carillon/082-1.flac"), key: 81.58, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/085-1.flac"), key: 84.65, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/088-1.flac"), key: 87.77, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/090-1.flac"), key: 90.46, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/094-1.flac"), key: 93.56, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/097-1.flac"), key: 96.67, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/100-1.flac"), key: 99.74, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/102-1.flac"), key: 102.43, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/106-1.flac"), key: 105.52, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/109-1.flac"), key: 108.64, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/carillon/111-1.flac"), key: 110.60, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/074-1.flac"), key: 74.05, start: 14884, end: 39906, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/076-1.flac"), key: 76.17, start: 11126, end: 25488, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/078-1.flac"), key: 78.06, start: 22400, end: 44450, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/081-1.flac"), key: 81.18, start: 11126, end: 27398, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/083-1.flac"), key: 83.31, start: 18642, end: 41728, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/085-1.flac"), key: 85.00, start: 11126, end: 27473, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/088-1.flac"), key: 88.12, start: 22400, end: 41565, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/090-1.flac"), key: 90.18, start: 11126, end: 25513, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/093-1.flac"), key: 93.26, start: 7368, end: 23706, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/095-1.flac"), key: 95.10, start: 14884, end: 36949, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/098-1.flac"), key: 98.33, start: 22400, end: 38735, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/dizi/100-1.flac"), key: 100.29, start: 15600, end: 30006, fade: 0.00 },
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
    Rec { flac: include_bytes!("../../samples/tb_na/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_tin/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ta/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ta/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ta/1-3.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_tun/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_tun/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_tun/1-3.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_te/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_te/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_tit/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ke/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ke/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ke/1-3.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge/1-3.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge_long/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge_long/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge_bent/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_ge_bent/1-2.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_dha/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
    Rec { flac: include_bytes!("../../samples/tb_dhin/1-1.flac"), key: 60.00, start: 0, end: 0, fade: 0.00 },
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
        Zone { rec: 36, lo: 0, hi: 26, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 37, lo: 27, hi: 33, vlo: 0, vhi: 127, gain: 0.0 },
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

/// Rhodes Mark I Stage 73 electric piano, two velocities.
pub static RHODES: Inst = Inst {
    id: "rhodes",
    zones: &[
        Zone { rec: 64, lo: 0, hi: 32, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 65, lo: 0, hi: 32, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 66, lo: 33, hi: 37, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 67, lo: 33, hi: 37, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 68, lo: 38, hi: 42, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 69, lo: 38, hi: 42, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 70, lo: 43, hi: 47, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 71, lo: 43, hi: 47, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 72, lo: 48, hi: 52, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 73, lo: 48, hi: 52, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 74, lo: 53, hi: 57, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 75, lo: 53, hi: 57, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 76, lo: 58, hi: 62, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 77, lo: 58, hi: 62, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 78, lo: 63, hi: 68, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 79, lo: 63, hi: 68, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 80, lo: 69, hi: 73, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 81, lo: 69, hi: 73, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 82, lo: 74, hi: 78, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 83, lo: 74, hi: 78, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 84, lo: 79, hi: 83, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 85, lo: 79, hi: 83, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 86, lo: 84, hi: 88, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 87, lo: 84, hi: 88, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 88, lo: 89, hi: 93, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 89, lo: 89, hi: 93, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 90, lo: 94, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 91, lo: 94, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// FM electric piano (Yamaha TX81Z), two velocities.
pub static FM_PIANO: Inst = Inst {
    id: "fm_piano",
    zones: &[
        Zone { rec: 92, lo: 0, hi: 32, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 93, lo: 0, hi: 32, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 94, lo: 33, hi: 40, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 95, lo: 33, hi: 40, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 96, lo: 41, hi: 48, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 97, lo: 41, hi: 48, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 98, lo: 49, hi: 56, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 99, lo: 49, hi: 56, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 100, lo: 57, hi: 64, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 101, lo: 57, hi: 64, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 102, lo: 65, hi: 72, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 103, lo: 65, hi: 72, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 104, lo: 73, hi: 80, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 105, lo: 73, hi: 80, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 106, lo: 81, hi: 88, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 107, lo: 81, hi: 88, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 108, lo: 89, hi: 94, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 109, lo: 89, hi: 94, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 110, lo: 95, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 111, lo: 95, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// Pipe organ, full: its pedal pipes for the low notes, the manual above them.
pub static ORGAN: Inst = Inst {
    id: "organ",
    zones: &[
        Zone { rec: 112, lo: 0, hi: 27, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 113, lo: 28, hi: 33, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 114, lo: 34, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 115, lo: 40, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 116, lo: 46, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 117, lo: 52, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 118, lo: 58, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 119, lo: 64, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 120, lo: 70, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 121, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 122, lo: 82, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Transistor combo organ (Unitra B-11), its violin voice.
pub static COMBO_ORGAN: Inst = Inst {
    id: "combo_organ",
    zones: &[
        Zone { rec: 123, lo: 0, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 124, lo: 58, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 125, lo: 62, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 126, lo: 66, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 127, lo: 70, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 128, lo: 74, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 129, lo: 78, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 130, lo: 82, hi: 85, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 131, lo: 86, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 132, lo: 90, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 133, lo: 94, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Steel-string acoustic guitar (Martin HD28).
pub static ACOUSTIC: Inst = Inst {
    id: "acoustic",
    zones: &[
        Zone { rec: 134, lo: 0, hi: 41, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 135, lo: 42, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 136, lo: 45, hi: 47, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 137, lo: 48, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 138, lo: 51, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 139, lo: 54, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 140, lo: 57, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 141, lo: 60, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 142, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 143, lo: 67, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 144, lo: 70, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 145, lo: 73, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 146, lo: 76, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 147, lo: 79, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 148, lo: 82, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Nylon-string classical guitar (Spanish).
pub static NYLON: Inst = Inst {
    id: "nylon",
    zones: &[
        Zone { rec: 149, lo: 0, hi: 41, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 150, lo: 42, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 151, lo: 46, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 152, lo: 49, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 153, lo: 52, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 154, lo: 55, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 155, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 156, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 157, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 158, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 159, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 160, lo: 74, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 161, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 162, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 163, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tenor ukulele (Flight Fireball).
pub static UKULELE: Inst = Inst {
    id: "ukulele",
    zones: &[
        Zone { rec: 164, lo: 0, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 165, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 166, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 167, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 168, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 169, lo: 71, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 170, lo: 73, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 171, lo: 75, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 172, lo: 77, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 173, lo: 79, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 174, lo: 81, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 175, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Solid-body electric guitar (Epiphone), two velocities.
pub static GUITAR: Inst = Inst {
    id: "guitar",
    zones: &[
        Zone { rec: 176, lo: 0, hi: 38, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 177, lo: 0, hi: 38, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 178, lo: 39, hi: 42, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 179, lo: 39, hi: 42, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 180, lo: 43, hi: 46, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 181, lo: 43, hi: 46, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 182, lo: 47, hi: 49, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 183, lo: 47, hi: 49, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 184, lo: 50, hi: 52, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 185, lo: 50, hi: 52, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 186, lo: 53, hi: 55, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 187, lo: 53, hi: 55, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 188, lo: 56, hi: 58, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 189, lo: 56, hi: 58, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 190, lo: 59, hi: 61, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 191, lo: 59, hi: 61, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 192, lo: 62, hi: 64, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 193, lo: 62, hi: 64, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 194, lo: 65, hi: 67, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 195, lo: 65, hi: 67, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 196, lo: 68, hi: 70, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 197, lo: 68, hi: 70, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 198, lo: 71, hi: 73, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 199, lo: 71, hi: 73, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 200, lo: 74, hi: 76, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 201, lo: 74, hi: 76, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 202, lo: 77, hi: 79, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 203, lo: 77, hi: 79, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 204, lo: 80, hi: 82, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 205, lo: 80, hi: 82, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 206, lo: 83, hi: 85, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 207, lo: 83, hi: 85, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 208, lo: 86, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 209, lo: 86, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// Hollow-body electric guitar (Gretsch Anniversary), two velocities.
pub static GUITAR_HOLLOW: Inst = Inst {
    id: "guitar_hollow",
    zones: &[
        Zone { rec: 210, lo: 0, hi: 41, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 211, lo: 0, hi: 41, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 212, lo: 42, hi: 44, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 213, lo: 42, hi: 44, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 214, lo: 45, hi: 47, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 215, lo: 45, hi: 47, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 216, lo: 48, hi: 50, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 217, lo: 48, hi: 50, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 218, lo: 51, hi: 53, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 219, lo: 51, hi: 53, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 220, lo: 54, hi: 56, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 221, lo: 54, hi: 56, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 222, lo: 57, hi: 59, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 223, lo: 57, hi: 59, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 224, lo: 60, hi: 62, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 225, lo: 60, hi: 62, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 226, lo: 63, hi: 65, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 227, lo: 63, hi: 65, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 228, lo: 66, hi: 68, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 229, lo: 66, hi: 68, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 230, lo: 69, hi: 71, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 231, lo: 69, hi: 71, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 232, lo: 72, hi: 74, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 233, lo: 72, hi: 74, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 234, lo: 75, hi: 77, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 235, lo: 75, hi: 77, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 236, lo: 78, hi: 80, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 237, lo: 78, hi: 80, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 238, lo: 81, hi: 84, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 239, lo: 81, hi: 84, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 240, lo: 85, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 241, lo: 85, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// Six-string banjo.
pub static BANJO: Inst = Inst {
    id: "banjo",
    zones: &[
        Zone { rec: 242, lo: 0, hi: 40, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 243, lo: 41, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 244, lo: 44, hi: 47, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 245, lo: 48, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 246, lo: 51, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 247, lo: 55, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 248, lo: 58, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 249, lo: 60, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 250, lo: 65, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 251, lo: 70, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Electric bass played with the fingers (Washburn AB-95), two velocities.
pub static BASS: Inst = Inst {
    id: "bass",
    zones: &[
        Zone { rec: 252, lo: 0, hi: 24, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 253, lo: 0, hi: 24, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 254, lo: 25, hi: 27, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 255, lo: 25, hi: 27, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 256, lo: 28, hi: 30, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 257, lo: 28, hi: 30, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 258, lo: 31, hi: 33, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 259, lo: 31, hi: 33, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 260, lo: 34, hi: 36, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 261, lo: 34, hi: 36, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 262, lo: 37, hi: 39, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 263, lo: 37, hi: 39, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 264, lo: 40, hi: 42, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 265, lo: 40, hi: 42, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 266, lo: 43, hi: 45, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 267, lo: 43, hi: 45, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 268, lo: 46, hi: 48, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 269, lo: 46, hi: 48, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 270, lo: 49, hi: 51, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 271, lo: 49, hi: 51, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 272, lo: 52, hi: 54, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 273, lo: 52, hi: 54, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 274, lo: 55, hi: 57, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 275, lo: 55, hi: 57, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 276, lo: 58, hi: 60, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 277, lo: 58, hi: 60, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 278, lo: 61, hi: 63, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 279, lo: 61, hi: 63, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 280, lo: 64, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 281, lo: 64, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// Electric bass played with a pick, two velocities.
pub static BASS_PICK: Inst = Inst {
    id: "bass_pick",
    zones: &[
        Zone { rec: 282, lo: 0, hi: 24, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 283, lo: 0, hi: 24, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 284, lo: 25, hi: 27, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 285, lo: 25, hi: 27, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 286, lo: 28, hi: 30, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 287, lo: 28, hi: 30, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 288, lo: 31, hi: 33, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 289, lo: 31, hi: 33, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 290, lo: 34, hi: 36, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 291, lo: 34, hi: 36, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 292, lo: 37, hi: 39, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 293, lo: 37, hi: 39, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 294, lo: 40, hi: 42, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 295, lo: 40, hi: 42, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 296, lo: 43, hi: 45, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 297, lo: 43, hi: 45, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 298, lo: 46, hi: 48, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 299, lo: 46, hi: 48, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 300, lo: 49, hi: 51, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 301, lo: 49, hi: 51, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 302, lo: 52, hi: 54, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 303, lo: 52, hi: 54, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 304, lo: 55, hi: 57, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 305, lo: 55, hi: 57, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 306, lo: 58, hi: 61, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 307, lo: 58, hi: 61, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 308, lo: 62, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 309, lo: 62, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// Solo violin, with vibrato.
pub static VIOLIN: Inst = Inst {
    id: "violin",
    zones: &[
        Zone { rec: 310, lo: 0, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 311, lo: 58, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 312, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 313, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 314, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 315, lo: 79, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 316, lo: 85, hi: 90, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 317, lo: 91, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 318, lo: 95, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Solo cello.
pub static CELLO: Inst = Inst {
    id: "cello",
    zones: &[
        Zone { rec: 319, lo: 0, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 320, lo: 40, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 321, lo: 46, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 322, lo: 52, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 323, lo: 58, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 324, lo: 64, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 325, lo: 70, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 326, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 327, lo: 82, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Solo double bass, bowed.
pub static CONTRABASS: Inst = Inst {
    id: "contrabass",
    zones: &[
        Zone { rec: 328, lo: 0, hi: 31, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 329, lo: 32, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 330, lo: 37, hi: 40, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 331, lo: 41, hi: 45, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 332, lo: 46, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 333, lo: 53, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 334, lo: 58, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Double bass, plucked: two velocities.
pub static BASS_PIZZ: Inst = Inst {
    id: "bass_pizz",
    zones: &[
        Zone { rec: 335, lo: 0, hi: 25, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 336, lo: 0, hi: 25, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 337, lo: 26, hi: 29, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 338, lo: 26, hi: 29, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 339, lo: 30, hi: 32, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 340, lo: 30, hi: 32, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 341, lo: 33, hi: 36, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 342, lo: 33, hi: 36, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 343, lo: 37, hi: 39, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 344, lo: 37, hi: 39, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 345, lo: 40, hi: 43, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 346, lo: 40, hi: 43, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 347, lo: 44, hi: 46, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 348, lo: 44, hi: 46, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 349, lo: 47, hi: 50, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 350, lo: 47, hi: 50, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 351, lo: 51, hi: 53, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 352, lo: 51, hi: 53, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 353, lo: 54, hi: 56, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 354, lo: 54, hi: 56, vlo: 73, vhi: 127, gain: 0.0 },
        Zone { rec: 355, lo: 57, hi: 127, vlo: 0, vhi: 72, gain: 0.0 },
        Zone { rec: 356, lo: 57, hi: 127, vlo: 73, vhi: 127, gain: 0.0 },
    ],
};

/// String section: cellos, violas and violins.
pub static STRINGS: Inst = Inst {
    id: "strings",
    zones: &[
        Zone { rec: 357, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 358, lo: 39, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 359, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 360, lo: 51, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 361, lo: 57, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 362, lo: 63, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 363, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 364, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 365, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 366, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// String section, spiccato.
pub static STRINGS_SHORT: Inst = Inst {
    id: "strings_short",
    zones: &[
        Zone { rec: 367, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 368, lo: 39, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 369, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 370, lo: 51, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 371, lo: 57, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 372, lo: 63, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 373, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 374, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 375, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 376, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// String section, pizzicato.
pub static STRINGS_PIZZ: Inst = Inst {
    id: "strings_pizz",
    zones: &[
        Zone { rec: 377, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 378, lo: 39, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 379, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 380, lo: 51, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 381, lo: 57, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 382, lo: 63, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 383, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 384, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 385, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 386, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// String section, tremolo.
pub static STRINGS_TREM: Inst = Inst {
    id: "strings_trem",
    zones: &[
        Zone { rec: 387, lo: 0, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 388, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 389, lo: 51, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 390, lo: 60, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 391, lo: 70, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 392, lo: 75, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 393, lo: 80, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 394, lo: 85, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Folk harp.
pub static FOLK_HARP: Inst = Inst {
    id: "folk_harp",
    zones: &[
        Zone { rec: 395, lo: 0, hi: 38, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 396, lo: 39, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 397, lo: 43, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 398, lo: 47, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 399, lo: 51, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 400, lo: 55, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 401, lo: 59, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 402, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 403, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 404, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 405, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 406, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 407, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 408, lo: 87, hi: 90, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 409, lo: 91, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Concert harp.
pub static HARP: Inst = Inst {
    id: "harp",
    zones: &[
        Zone { rec: 410, lo: 0, hi: 29, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 411, lo: 30, hi: 33, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 412, lo: 34, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 413, lo: 37, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 414, lo: 40, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 415, lo: 44, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 416, lo: 47, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 417, lo: 51, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 418, lo: 54, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 419, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 420, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 421, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 422, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 423, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 424, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 425, lo: 78, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 426, lo: 82, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 427, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 428, lo: 88, hi: 91, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 429, lo: 92, hi: 95, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 430, lo: 96, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 431, lo: 100, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Flute, without vibrato.
pub static FLUTE: Inst = Inst {
    id: "flute",
    zones: &[
        Zone { rec: 432, lo: 0, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 433, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 434, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 435, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 436, lo: 79, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 437, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Piccolo.
pub static PICCOLO: Inst = Inst {
    id: "piccolo",
    zones: &[
        Zone { rec: 438, lo: 0, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 439, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 440, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 441, lo: 94, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 442, lo: 100, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Clarinet.
pub static CLARINET: Inst = Inst {
    id: "clarinet",
    zones: &[
        Zone { rec: 443, lo: 0, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 444, lo: 55, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 445, lo: 61, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 446, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 447, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 448, lo: 79, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 449, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 450, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Oboe, without vibrato.
pub static OBOE: Inst = Inst {
    id: "oboe",
    zones: &[
        Zone { rec: 451, lo: 0, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 452, lo: 61, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 453, lo: 67, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 454, lo: 73, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 455, lo: 79, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 456, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 457, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Bassoon.
pub static BASSOON: Inst = Inst {
    id: "bassoon",
    zones: &[
        Zone { rec: 458, lo: 0, hi: 37, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 459, lo: 38, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 460, lo: 44, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 461, lo: 51, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 462, lo: 58, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 463, lo: 65, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 464, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 465, lo: 74, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Alto recorder (baroque).
pub static RECORDER: Inst = Inst {
    id: "recorder",
    zones: &[
        Zone { rec: 466, lo: 0, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 467, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 468, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 469, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 470, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 471, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 472, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Ocarina.
pub static OCARINA: Inst = Inst {
    id: "ocarina",
    zones: &[
        Zone { rec: 473, lo: 0, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 474, lo: 72, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 475, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 476, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 477, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Diatonic harmonica in C (Hohner Special 20).
pub static HARMONICA: Inst = Inst {
    id: "harmonica",
    zones: &[
        Zone { rec: 478, lo: 0, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 479, lo: 63, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 480, lo: 69, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 481, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 482, lo: 78, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 483, lo: 82, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 484, lo: 87, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 485, lo: 90, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 486, lo: 94, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Button accordion (Hohner), its reeds held.
pub static ACCORDION: Inst = Inst {
    id: "accordion",
    zones: &[
        Zone { rec: 487, lo: 0, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 488, lo: 49, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 489, lo: 53, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 490, lo: 55, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 491, lo: 57, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 492, lo: 59, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 493, lo: 60, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 494, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 495, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 496, lo: 66, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 497, lo: 67, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 498, lo: 69, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 499, lo: 71, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 500, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 501, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 502, lo: 76, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 503, lo: 78, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Alto saxophone.
pub static SAX_ALTO: Inst = Inst {
    id: "sax_alto",
    zones: &[
        Zone { rec: 504, lo: 0, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 505, lo: 52, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 506, lo: 56, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 507, lo: 60, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 508, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 509, lo: 68, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 510, lo: 72, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 511, lo: 76, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 512, lo: 79, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tenor saxophone, without vibrato.
pub static SAX_TENOR: Inst = Inst {
    id: "sax_tenor",
    zones: &[
        Zone { rec: 513, lo: 0, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 514, lo: 47, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 515, lo: 51, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 516, lo: 55, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 517, lo: 59, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 518, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 519, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 520, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 521, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 522, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 523, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 524, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Baritone saxophone.
pub static SAX_BARI: Inst = Inst {
    id: "sax_bari",
    zones: &[
        Zone { rec: 525, lo: 0, hi: 39, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 526, lo: 40, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 527, lo: 44, hi: 47, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 528, lo: 48, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 529, lo: 52, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 530, lo: 56, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 531, lo: 60, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 532, lo: 64, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 533, lo: 67, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Trumpet.
pub static TRUMPET: Inst = Inst {
    id: "trumpet",
    zones: &[
        Zone { rec: 534, lo: 0, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 535, lo: 56, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 536, lo: 61, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 537, lo: 66, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 538, lo: 71, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 539, lo: 78, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 540, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Trumpet with a harmon mute.
pub static TRUMPET_MUTE: Inst = Inst {
    id: "trumpet_mute",
    zones: &[
        Zone { rec: 541, lo: 0, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 542, lo: 61, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 543, lo: 66, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 544, lo: 72, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 545, lo: 78, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tenor trombone.
pub static TROMBONE: Inst = Inst {
    id: "trombone",
    zones: &[
        Zone { rec: 546, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 547, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 548, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 549, lo: 49, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 550, lo: 56, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 551, lo: 63, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// French horn.
pub static HORN: Inst = Inst {
    id: "horn",
    zones: &[
        Zone { rec: 552, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 553, lo: 37, hi: 41, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 554, lo: 42, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 555, lo: 47, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 556, lo: 54, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 557, lo: 66, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 558, lo: 76, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tuba.
pub static TUBA: Inst = Inst {
    id: "tuba",
    zones: &[
        Zone { rec: 559, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 560, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 561, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 562, lo: 49, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 563, lo: 55, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Marimba.
pub static MARIMBA: Inst = Inst {
    id: "marimba",
    zones: &[
        Zone { rec: 564, lo: 0, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 565, lo: 45, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 566, lo: 52, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 567, lo: 58, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 568, lo: 63, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 569, lo: 69, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 570, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 571, lo: 82, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 572, lo: 87, hi: 92, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 573, lo: 93, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Xylophone, hard mallets.
pub static XYLOPHONE: Inst = Inst {
    id: "xylophone",
    zones: &[
        Zone { rec: 574, lo: 0, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 575, lo: 70, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 576, lo: 76, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 577, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 578, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 579, lo: 94, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 580, lo: 100, hi: 105, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 581, lo: 106, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Vibraphone, hard mallets.
pub static VIBRAPHONE: Inst = Inst {
    id: "vibraphone",
    zones: &[
        Zone { rec: 582, lo: 0, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 583, lo: 56, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 584, lo: 59, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 585, lo: 63, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 586, lo: 66, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 587, lo: 70, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 588, lo: 73, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 589, lo: 76, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 590, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 591, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 592, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Glockenspiel.
pub static GLOCKENSPIEL: Inst = Inst {
    id: "glockenspiel",
    zones: &[
        Zone { rec: 593, lo: 0, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 594, lo: 82, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 595, lo: 88, hi: 93, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 596, lo: 94, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 597, lo: 100, hi: 105, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 598, lo: 106, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Tubular bells.
pub static CHIMES: Inst = Inst {
    id: "chimes",
    zones: &[
        Zone { rec: 599, lo: 0, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 600, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 601, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 602, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 603, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 604, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 605, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 606, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 607, lo: 76, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Kalimba (Tanzania).
pub static KALIMBA: Inst = Inst {
    id: "kalimba",
    zones: &[
        Zone { rec: 608, lo: 0, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 609, lo: 45, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 610, lo: 49, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 611, lo: 54, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 612, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 613, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 614, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 615, lo: 68, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 616, lo: 72, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 617, lo: 76, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 618, lo: 80, hi: 83, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 619, lo: 84, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 620, lo: 87, hi: 90, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 621, lo: 91, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 622, lo: 95, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Steel pan (tenor).
pub static STEELPAN: Inst = Inst {
    id: "steelpan",
    zones: &[
        Zone { rec: 623, lo: 0, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 624, lo: 62, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 625, lo: 65, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 626, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 627, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 628, lo: 74, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 629, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 630, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 631, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Hand chimes.
pub static HAND_CHIMES: Inst = Inst {
    id: "hand_chimes",
    zones: &[
        Zone { rec: 632, lo: 0, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 633, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 634, lo: 67, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 635, lo: 71, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 636, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 637, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 638, lo: 83, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 639, lo: 87, hi: 90, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 640, lo: 91, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 641, lo: 95, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Balafon (West African xylophone), traditional mallets.
pub static BALAFON: Inst = Inst {
    id: "balafon",
    zones: &[
        Zone { rec: 642, lo: 0, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 643, lo: 64, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 644, lo: 69, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 645, lo: 75, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 646, lo: 81, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 647, lo: 87, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Erhu.
pub static ERHU: Inst = Inst {
    id: "erhu",
    zones: &[
        Zone { rec: 648, lo: 0, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 649, lo: 65, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 650, lo: 69, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 651, lo: 73, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 652, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 653, lo: 80, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Dan tranh (Vietnamese zither).
pub static DAN_TRANH: Inst = Inst {
    id: "dan_tranh",
    zones: &[
        Zone { rec: 654, lo: 0, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 655, lo: 49, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 656, lo: 51, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 657, lo: 53, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 658, lo: 56, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 659, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 660, lo: 61, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 661, lo: 63, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 662, lo: 65, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 663, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 664, lo: 70, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 665, lo: 73, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 666, lo: 75, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 667, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 668, lo: 80, hi: 81, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 669, lo: 82, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Didgeridoo, a held drone (C#2).
pub static DIDGERIDOO: Inst = Inst {
    id: "didgeridoo",
    zones: &[
        Zone { rec: 670, lo: 0, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Bagpipes (Squidpipes chanter).
pub static PIPES: Inst = Inst {
    id: "pipes",
    zones: &[
        Zone { rec: 671, lo: 0, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 672, lo: 57, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 673, lo: 60, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 674, lo: 63, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 675, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 676, lo: 69, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 677, lo: 72, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 678, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 679, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 680, lo: 81, hi: 83, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 681, lo: 84, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 682, lo: 87, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 683, lo: 90, hi: 92, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 684, lo: 93, hi: 95, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 685, lo: 96, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A cymbal played with a bow (its strongest tone F#5).
pub static BOWED_CYMBAL: Inst = Inst {
    id: "bowed_cymbal",
    zones: &[
        Zone { rec: 686, lo: 0, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A man singing "ah".
pub static VOICE: Inst = Inst {
    id: "voice",
    zones: &[
        Zone { rec: 687, lo: 0, hi: 37, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 688, lo: 38, hi: 40, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 689, lo: 41, hi: 43, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 690, lo: 44, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 691, lo: 47, hi: 49, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 692, lo: 50, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 693, lo: 53, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 694, lo: 57, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A soprano (Claudia) singing "ah".
pub static SOPRANO: Inst = Inst {
    id: "soprano",
    zones: &[
        Zone { rec: 695, lo: 0, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 696, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 697, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 698, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 699, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 700, lo: 69, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 701, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 702, lo: 74, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 703, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 704, lo: 81, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 705, lo: 83, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 706, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 707, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A soprano (Claudia) singing "oh".
pub static SOPRANO_OH: Inst = Inst {
    id: "soprano_oh",
    zones: &[
        Zone { rec: 708, lo: 0, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 709, lo: 54, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 710, lo: 57, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 711, lo: 59, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 712, lo: 62, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 713, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 714, lo: 69, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 715, lo: 71, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 716, lo: 73, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 717, lo: 76, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 718, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 719, lo: 81, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 720, lo: 83, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 721, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 722, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A tenor (Mirko) singing "ah".
pub static TENOR: Inst = Inst {
    id: "tenor",
    zones: &[
        Zone { rec: 723, lo: 0, hi: 49, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 724, lo: 50, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 725, lo: 52, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 726, lo: 54, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 727, lo: 56, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 728, lo: 58, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 729, lo: 60, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 730, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 731, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 732, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 733, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 734, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 735, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 736, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 737, lo: 76, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 738, lo: 78, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A tenor (Mirko) singing "oh".
pub static TENOR_OH: Inst = Inst {
    id: "tenor_oh",
    zones: &[
        Zone { rec: 739, lo: 0, hi: 49, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 740, lo: 50, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 741, lo: 51, hi: 52, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 742, lo: 53, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 743, lo: 56, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 744, lo: 58, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 745, lo: 60, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 746, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 747, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 748, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 749, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 750, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 751, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 752, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 753, lo: 76, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 754, lo: 78, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A baritone (Sven) singing "ah".
pub static BARITONE: Inst = Inst {
    id: "baritone",
    zones: &[
        Zone { rec: 755, lo: 0, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 756, lo: 43, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 757, lo: 45, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 758, lo: 47, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 759, lo: 49, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 760, lo: 52, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 761, lo: 55, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 762, lo: 57, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A baritone (Sven) singing "oh".
pub static BARITONE_OH: Inst = Inst {
    id: "baritone_oh",
    zones: &[
        Zone { rec: 763, lo: 0, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 764, lo: 43, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 765, lo: 45, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 766, lo: 47, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 767, lo: 49, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 768, lo: 51, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 769, lo: 54, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 770, lo: 57, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Bass clarinet (University of Iowa).
pub static CLARINET_BASS: Inst = Inst {
    id: "clarinet_bass",
    zones: &[
        Zone { rec: 771, lo: 0, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 772, lo: 51, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 773, lo: 54, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 774, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 775, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 776, lo: 64, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 777, lo: 68, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 778, lo: 72, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 779, lo: 75, hi: 78, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 780, lo: 79, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 781, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Celesta (a Mustel).
pub static CELESTA: Inst = Inst {
    id: "celesta",
    zones: &[
        Zone { rec: 782, lo: 0, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 783, lo: 62, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 784, lo: 65, hi: 67, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 785, lo: 68, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 786, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 787, lo: 74, hi: 76, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 788, lo: 77, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 789, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 790, lo: 83, hi: 85, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 791, lo: 86, hi: 88, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 792, lo: 89, hi: 91, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 793, lo: 92, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 794, lo: 95, hi: 97, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 795, lo: 98, hi: 100, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 796, lo: 101, hi: 103, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 797, lo: 104, hi: 106, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 798, lo: 107, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Hang (a handpan) tuned in D minor.
pub static HANG: Inst = Inst {
    id: "hang",
    zones: &[
        Zone { rec: 799, lo: 0, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 800, lo: 60, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 801, lo: 64, hi: 64, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 802, lo: 65, hi: 66, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 803, lo: 67, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 804, lo: 69, hi: 69, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 805, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 806, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 807, lo: 74, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// The Westerkerk carillon, Amsterdam (bells by the Hemony brothers).
pub static CARILLON: Inst = Inst {
    id: "carillon",
    zones: &[
        Zone { rec: 808, lo: 0, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 809, lo: 63, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 810, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 811, lo: 69, hi: 71, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 812, lo: 72, hi: 74, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 813, lo: 75, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 814, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 815, lo: 81, hi: 83, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 816, lo: 84, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 817, lo: 87, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 818, lo: 90, hi: 92, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 819, lo: 93, hi: 95, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 820, lo: 96, hi: 98, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 821, lo: 99, hi: 101, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 822, lo: 102, hi: 104, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 823, lo: 105, hi: 107, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 824, lo: 108, hi: 110, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 825, lo: 111, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Dizi (a bamboo flute in G), its membrane buzzing.
pub static DIZI: Inst = Inst {
    id: "dizi",
    zones: &[
        Zone { rec: 826, lo: 0, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 827, lo: 76, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 828, lo: 78, hi: 79, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 829, lo: 80, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 830, lo: 83, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 831, lo: 85, hi: 86, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 832, lo: 87, hi: 89, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 833, lo: 90, hi: 91, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 834, lo: 92, hi: 94, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 835, lo: 95, hi: 96, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 836, lo: 97, hi: 99, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 837, lo: 100, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Trumpet, horn and trombone together.
pub static BRASS_SECTION: Inst = Inst {
    id: "brass_section",
    zones: &[
        Zone { rec: 534, lo: 55, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 535, lo: 56, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 536, lo: 61, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 537, lo: 66, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 538, lo: 71, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 539, lo: 78, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 540, lo: 83, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 553, lo: 40, hi: 41, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 554, lo: 42, hi: 46, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 555, lo: 47, hi: 53, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 556, lo: 54, hi: 65, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 557, lo: 66, hi: 74, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 546, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 547, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 548, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 549, lo: 49, hi: 55, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 550, lo: 56, hi: 62, vlo: 0, vhi: 127, gain: -2.0 },
        Zone { rec: 551, lo: 63, hi: 66, vlo: 0, vhi: 127, gain: -2.0 },
    ],
};

/// Trombone, tuba and horn together.
pub static LOW_BRASS: Inst = Inst {
    id: "low_brass",
    zones: &[
        Zone { rec: 546, lo: 33, hi: 36, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 547, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 548, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 549, lo: 49, hi: 55, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 550, lo: 56, hi: 62, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 551, lo: 63, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 559, lo: 0, hi: 36, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 560, lo: 37, hi: 42, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 561, lo: 43, hi: 48, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 562, lo: 49, hi: 52, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 552, lo: 36, hi: 36, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 553, lo: 37, hi: 41, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 554, lo: 42, hi: 46, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 555, lo: 47, hi: 53, vlo: 0, vhi: 127, gain: -3.0 },
        Zone { rec: 556, lo: 54, hi: 64, vlo: 0, vhi: 127, gain: -3.0 },
    ],
};

/// A choir singing "ah": baritone, tenor and soprano together.
pub static CHOIR: Inst = Inst {
    id: "choir",
    zones: &[
        Zone { rec: 755, lo: 0, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 756, lo: 43, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 757, lo: 45, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 758, lo: 47, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 759, lo: 49, hi: 51, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 760, lo: 52, hi: 54, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 761, lo: 55, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 762, lo: 57, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 723, lo: 45, hi: 49, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 724, lo: 50, hi: 51, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 725, lo: 52, hi: 53, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 726, lo: 54, hi: 55, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 727, lo: 56, hi: 57, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 728, lo: 58, hi: 59, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 729, lo: 60, hi: 61, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 730, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 731, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 732, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 733, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 734, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 735, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 736, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 737, lo: 76, hi: 76, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 695, lo: 57, hi: 57, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 696, lo: 58, hi: 60, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 697, lo: 61, hi: 63, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 698, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 699, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 700, lo: 69, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 701, lo: 71, hi: 73, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 702, lo: 74, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 703, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 704, lo: 81, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 705, lo: 83, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 706, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 707, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// A choir singing "oh": baritone, tenor and soprano together.
pub static CHOIR_OH: Inst = Inst {
    id: "choir_oh",
    zones: &[
        Zone { rec: 763, lo: 0, hi: 42, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 764, lo: 43, hi: 44, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 765, lo: 45, hi: 46, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 766, lo: 47, hi: 48, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 767, lo: 49, hi: 50, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 768, lo: 51, hi: 53, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 769, lo: 54, hi: 56, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 770, lo: 57, hi: 59, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 739, lo: 45, hi: 49, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 740, lo: 50, hi: 50, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 741, lo: 51, hi: 52, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 742, lo: 53, hi: 55, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 743, lo: 56, hi: 57, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 744, lo: 58, hi: 59, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 745, lo: 60, hi: 61, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 746, lo: 62, hi: 63, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 747, lo: 64, hi: 65, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 748, lo: 66, hi: 67, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 749, lo: 68, hi: 69, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 750, lo: 70, hi: 71, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 751, lo: 72, hi: 73, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 752, lo: 74, hi: 75, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 753, lo: 76, hi: 76, vlo: 0, vhi: 127, gain: -1.0 },
        Zone { rec: 710, lo: 57, hi: 58, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 711, lo: 59, hi: 61, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 712, lo: 62, hi: 65, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 713, lo: 66, hi: 68, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 714, lo: 69, hi: 70, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 715, lo: 71, hi: 72, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 716, lo: 73, hi: 75, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 717, lo: 76, hi: 77, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 718, lo: 78, hi: 80, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 719, lo: 81, hi: 82, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 720, lo: 83, hi: 84, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 721, lo: 85, hi: 87, vlo: 0, vhi: 127, gain: 0.0 },
        Zone { rec: 722, lo: 88, hi: 127, vlo: 0, vhi: 127, gain: 0.0 },
    ],
};

/// Every recorded instrument.
pub static INSTS: &[&Inst] = &[
    &PIANO,
    &UPRIGHT,
    &HARPSICHORD,
    &RHODES,
    &FM_PIANO,
    &ORGAN,
    &COMBO_ORGAN,
    &ACOUSTIC,
    &NYLON,
    &UKULELE,
    &GUITAR,
    &GUITAR_HOLLOW,
    &BANJO,
    &BASS,
    &BASS_PICK,
    &VIOLIN,
    &CELLO,
    &CONTRABASS,
    &BASS_PIZZ,
    &STRINGS,
    &STRINGS_SHORT,
    &STRINGS_PIZZ,
    &STRINGS_TREM,
    &FOLK_HARP,
    &HARP,
    &FLUTE,
    &PICCOLO,
    &CLARINET,
    &OBOE,
    &BASSOON,
    &RECORDER,
    &OCARINA,
    &HARMONICA,
    &ACCORDION,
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
    &HAND_CHIMES,
    &BALAFON,
    &ERHU,
    &DAN_TRANH,
    &DIDGERIDOO,
    &PIPES,
    &BOWED_CYMBAL,
    &VOICE,
    &SOPRANO,
    &SOPRANO_OH,
    &TENOR,
    &TENOR_OH,
    &BARITONE,
    &BARITONE_OH,
    &CLARINET_BASS,
    &CELESTA,
    &HANG,
    &CARILLON,
    &DIZI,
    &BRASS_SECTION,
    &LOW_BRASS,
    &CHOIR,
    &CHOIR_OH,
];

/// Kick: 3 velocities, 2 takes of each.
pub const VD_KICK: Hits = Hits { first: 838, layers: 3, takes: 2, tune: 0.0, gain: 0.0 };

/// Snare: 4 velocities, 2 takes of each.
pub const VD_SNARE: Hits = Hits { first: 844, layers: 4, takes: 2, tune: 0.0, gain: 0.0 };

/// Snare rim shot: 2 velocities, 2 takes of each.
pub const VD_RIM: Hits = Hits { first: 852, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Side stick: 2 velocities, 2 takes of each.
pub const VD_STICK: Hits = Hits { first: 856, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Closed hi-hat: 2 velocities, 2 takes of each.
pub const VD_HAT: Hits = Hits { first: 860, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Open hi-hat: 2 velocities, 1 takes of each.
pub const VD_HAT_OPEN: Hits = Hits { first: 864, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Pedal hi-hat: 2 velocities, 1 takes of each.
pub const VD_HAT_PEDAL: Hits = Hits { first: 866, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High tom: 2 velocities, 2 takes of each.
pub const VD_TOM_HI: Hits = Hits { first: 868, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Low tom: 2 velocities, 2 takes of each.
pub const VD_TOM_LO: Hits = Hits { first: 872, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Crash: 2 velocities, 1 takes of each.
pub const VD_CRASH: Hits = Hits { first: 876, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Ride: 2 velocities, 1 takes of each.
pub const VD_RIDE: Hits = Hits { first: 878, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Ride bell: 1 velocities, 1 takes of each.
pub const VD_BELL: Hits = Hits { first: 880, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Kick: 2 velocities, 2 takes of each.
pub const SW_KICK: Hits = Hits { first: 881, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Brush snare: 3 velocities, 2 takes of each.
pub const SW_SNARE: Hits = Hits { first: 885, layers: 3, takes: 2, tune: 0.0, gain: 0.0 };

/// Brush swish: 1 velocities, 2 takes of each.
pub const SW_SWISH: Hits = Hits { first: 891, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Closed hi-hat: 2 velocities, 2 takes of each.
pub const SW_HAT: Hits = Hits { first: 893, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Open hi-hat: 2 velocities, 1 takes of each.
pub const SW_HAT_OPEN: Hits = Hits { first: 897, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Pedal hi-hat: 1 velocities, 2 takes of each.
pub const SW_HAT_PEDAL: Hits = Hits { first: 899, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Floor tom: 2 velocities, 1 takes of each.
pub const SW_TOM_FLOOR: Hits = Hits { first: 901, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Low tom: 2 velocities, 1 takes of each.
pub const SW_TOM_LO: Hits = Hits { first: 903, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High tom: 2 velocities, 1 takes of each.
pub const SW_TOM_HI: Hits = Hits { first: 905, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Ride: 2 velocities, 1 takes of each.
pub const SW_RIDE: Hits = Hits { first: 907, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Crash: 1 velocities, 1 takes of each.
pub const SW_CRASH: Hits = Hits { first: 909, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Tambourine: 2 velocities, 1 takes of each.
pub const PC_TAMB: Hits = Hits { first: 910, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Cowbell: 2 velocities, 1 takes of each.
pub const PC_COWBELL: Hits = Hits { first: 912, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High bongo: 2 velocities, 2 takes of each.
pub const PC_BONGO_HI: Hits = Hits { first: 914, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Low bongo: 2 velocities, 2 takes of each.
pub const PC_BONGO_LO: Hits = Hits { first: 918, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Open conga: 2 velocities, 1 takes of each.
pub const PC_CONGA: Hits = Hits { first: 922, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Muted conga: 1 velocities, 2 takes of each.
pub const PC_CONGA_MUTE: Hits = Hits { first: 924, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Claves: 2 velocities, 1 takes of each.
pub const PC_CLAVES: Hits = Hits { first: 926, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// High agogo: 2 velocities, 1 takes of each.
pub const PC_AGOGO_HI: Hits = Hits { first: 928, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Low agogo: 2 velocities, 1 takes of each.
pub const PC_AGOGO_LO: Hits = Hits { first: 930, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Shaker: 1 velocities, 2 takes of each.
pub const PC_SHAKER: Hits = Hits { first: 932, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Cabasa: 1 velocities, 2 takes of each.
pub const PC_CABASA: Hits = Hits { first: 934, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Wood block: 1 velocities, 2 takes of each.
pub const PC_WOOD: Hits = Hits { first: 936, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Open triangle: 1 velocities, 1 takes of each.
pub const PC_TRIANGLE: Hits = Hits { first: 938, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Muted triangle: 1 velocities, 2 takes of each.
pub const PC_TRIANGLE_MUTE: Hits = Hits { first: 939, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Hand claps: 1 velocities, 3 takes of each.
pub const PC_CLAP: Hits = Hits { first: 941, layers: 1, takes: 3, tune: 0.0, gain: 0.0 };

/// Cajon, first stroke: 2 velocities, 2 takes of each.
pub const PC_CAJON_A: Hits = Hits { first: 944, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Cajon, second stroke: 2 velocities, 2 takes of each.
pub const PC_CAJON_B: Hits = Hits { first: 948, layers: 2, takes: 2, tune: 0.0, gain: 0.0 };

/// Timpani: 2 velocities, 1 takes of each.
pub const PC_TIMPANI: Hits = Hits { first: 952, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Concert bass drum: 2 velocities, 1 takes of each.
pub const PC_BASS_DRUM: Hits = Hits { first: 954, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Gong: 1 velocities, 1 takes of each.
pub const PC_GONG: Hits = Hits { first: 956, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Anvil: 2 velocities, 1 takes of each.
pub const PC_ANVIL: Hits = Hits { first: 957, layers: 2, takes: 1, tune: 0.0, gain: 0.0 };

/// Tabla: Na: 1 velocities, 1 takes of each.
pub const TB_NA: Hits = Hits { first: 959, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Tabla: Tin (Na left ringing): 1 velocities, 1 takes of each.
pub const TB_TIN: Hits = Hits { first: 960, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Tabla: Ta: 1 velocities, 3 takes of each.
pub const TB_TA: Hits = Hits { first: 961, layers: 1, takes: 3, tune: 0.0, gain: 0.0 };

/// Tabla: Tun: 1 velocities, 3 takes of each.
pub const TB_TUN: Hits = Hits { first: 964, layers: 1, takes: 3, tune: 0.0, gain: 0.0 };

/// Tabla: Te: 1 velocities, 2 takes of each.
pub const TB_TE: Hits = Hits { first: 967, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Tabla: Tit: 1 velocities, 1 takes of each.
pub const TB_TIT: Hits = Hits { first: 969, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Tabla: Ke: 1 velocities, 3 takes of each.
pub const TB_KE: Hits = Hits { first: 970, layers: 1, takes: 3, tune: 0.0, gain: 0.0 };

/// Tabla: Ge: 1 velocities, 3 takes of each.
pub const TB_GE: Hits = Hits { first: 973, layers: 1, takes: 3, tune: 0.0, gain: 0.0 };

/// Tabla: Ge, ringing: 1 velocities, 2 takes of each.
pub const TB_GE_LONG: Hits = Hits { first: 976, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Tabla: Ge, bent up: 1 velocities, 2 takes of each.
pub const TB_GE_BENT: Hits = Hits { first: 978, layers: 1, takes: 2, tune: 0.0, gain: 0.0 };

/// Tabla: Dha: 1 velocities, 1 takes of each.
pub const TB_DHA: Hits = Hits { first: 980, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };

/// Tabla: Dhin: 1 velocities, 1 takes of each.
pub const TB_DHIN: Hits = Hits { first: 981, layers: 1, takes: 1, tune: 0.0, gain: 0.0 };
