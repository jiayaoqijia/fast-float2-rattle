// Copyright 2026 The fast-float2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the parsers. This file also compiles against the Rust crate `fast-float2`, through `crate::parse64`,
// `crate::parse32` and `crate::partial64`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together, each with `each` items.
fn report(name: &str, best: u64, rounds: usize, each: usize) {
    let hundredths = best * 100 / (rounds * each) as u64;
    println!("{:<34} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 15;
const ROUNDS: usize = 50;
const COUNT: usize = 4096;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 32
}

// Digits, a point among them, and perhaps an exponent.
fn text(state: &mut u64, digits: u64, exponent: bool) -> Vec<u8> {
    let mut t = Vec::new();
    let point = 1 + next(state) % digits;
    let mut i = 0;
    while i < digits {
        if i == point {
            t.push(b'.');
        }
        t.push(b'0' + (next(state) % 10) as u8);
        i += 1;
    }
    if exponent {
        t.push(b'e');
        if next(state) % 2 == 0 {
            t.push(b'-');
        }
        let e = next(state) % 300;
        let s = format!("{}", e);
        t.extend_from_slice(s.as_bytes());
    }
    t
}

fn time64(name: &str, texts: &Vec<Vec<u8>>) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for t in black_box(texts) {
                sum = sum.wrapping_add(crate::parse64(t).to_bits());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, texts.len());
}

pub fn all() {
    let mut state = 20261223;
    let mut short: Vec<Vec<u8>> = Vec::new();
    let mut long: Vec<Vec<u8>> = Vec::new();
    let mut scientific: Vec<Vec<u8>> = Vec::new();
    let mut tailed: Vec<Vec<u8>> = Vec::new();
    for _ in 0..COUNT {
        let digits = 1 + next(&mut state) % 8;
        short.push(text(&mut state, digits, false));
        long.push(text(&mut state, 17, false));
        scientific.push(text(&mut state, 16, true));
        let digits = 1 + next(&mut state) % 12;
        let mut t = text(&mut state, digits, false);
        t.extend_from_slice(b" kg");
        tailed.push(t);
    }

    time64("f64, up to 8 digits", &short);
    time64("f64, 17 digits", &long);
    time64("f64, 16 digits and an exponent", &scientific);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for t in black_box(&short) {
                sum = sum.wrapping_add(crate::parse32(t).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f32, up to 8 digits", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for t in black_box(&tailed) {
                sum = sum.wrapping_add(crate::partial64(t) as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f64 with a tail, partial", best, ROUNDS, COUNT);
}
