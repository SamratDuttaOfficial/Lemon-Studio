// Copyright (C) 2026 Samrat Dutta
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The recordings the sampler plays and the instruments made of them. None are packed yet: until they are, every
//! sound is made by the synthesis engines.

use super::sampler::{Inst, Rec};

pub const COUNT: usize = 0;

pub static RECS: [Rec; COUNT] = [];

/// Every recorded instrument.
pub static INSTS: &[&Inst] = &[];
