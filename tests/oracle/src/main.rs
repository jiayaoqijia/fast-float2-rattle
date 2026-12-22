// Copyright 2026 The fast-float2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `fast-float2` 0.2.4 gives for each case of `tests/vector_test/src/cases.rs`, one line for
//! each case.

use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

pub fn partial64(s: &[u8]) -> Option<(u64, usize)> {
    fast_float2::parse_partial::<f64, _>(s).ok().map(|(x, n)| (x.to_bits(), n))
}

pub fn partial32(s: &[u8]) -> Option<(u32, usize)> {
    fast_float2::parse_partial::<f32, _>(s).ok().map(|(x, n)| (x.to_bits(), n))
}

pub fn whole64(s: &[u8]) -> Option<u64> {
    fast_float2::parse::<f64, _>(s).ok().map(|x| x.to_bits())
}

pub fn whole32(s: &[u8]) -> Option<u32> {
    fast_float2::parse::<f32, _>(s).ok().map(|x| x.to_bits())
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
