// Copyright 2026 The fast-float2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub fn parse64(s: &[u8]) -> f64 {
    fast_float2::parse::<f64, _>(s).unwrap_or(0.0)
}

pub fn parse32(s: &[u8]) -> f32 {
    fast_float2::parse::<f32, _>(s).unwrap_or(0.0)
}

pub fn partial64(s: &[u8]) -> usize {
    fast_float2::parse_partial::<f64, _>(s).map(|(_, n)| n).unwrap_or(0)
}

fn main() {
    times::all();
}
