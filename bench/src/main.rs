// Copyright 2026 The fast-float2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub fn parse64(s: &[u8]) -> f64 {
    match fast_float2::parse::<f64>(s) {
        Ok(x) => x,
        Err(_) => 0.0,
    }
}

pub fn parse32(s: &[u8]) -> f32 {
    match fast_float2::parse::<f32>(s) {
        Ok(x) => x,
        Err(_) => 0.0,
    }
}

pub fn partial64(s: &[u8]) -> usize {
    match fast_float2::parse_partial::<f64>(s) {
        Ok((_, n)) => n,
        Err(_) => 0,
    }
}

fn main() {
    times::all();
}
