// Copyright 2026 The base16ct-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `base16ct`, with which it compares:
// see README.md.

use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261222;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `len` is that of the bytes, also for decoding. `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 100 / best;
    println!(
        "{:<16} {:<8} {:>9}.{} ns {:>4}.{:02} GB/s",
        name, size, tenths / 10, tenths % 10, speed / 100, speed % 100
    );
}

const RUNS: usize = 9;

fn one(size: &str, len: usize, rounds: usize) {
    let data = random(len);
    let text = base16ct::lower::encode_string(&data);
    let upper = base16ct::upper::encode_string(&data);
    let mut digits: Vec<u8> = Vec::new();
    digits.resize(len * 2, 0);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(len, 0);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(base16ct::lower::encode(black_box(&data), &mut digits).map(|r| r.len()));
            black_box(&digits);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("lower::encode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(base16ct::lower::encode_string(black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode_string", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(base16ct::lower::decode(black_box(&text), &mut bytes).map(|r| r.len()));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("lower::decode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(base16ct::mixed::decode(black_box(&upper), &mut bytes).map(|r| r.len()));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("mixed::decode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(base16ct::lower::decode_vec(black_box(&text)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode_vec", size, best, len, rounds);
}

pub fn all() {
    // A first round, not reported, so that the processor is up to speed for the first line.
    let data = random(1024);
    let mut digits: Vec<u8> = vec![0; 2048];
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        let _ = black_box(base16ct::lower::encode(black_box(&data), &mut digits).map(|r| r.len()));
    }
    one("8 bytes", 8, 1000000);
    one("32 bytes", 32, 1000000);
    one("1 KiB", 1024, 50000);
    one("1 MiB", 1048576, 50);
}
