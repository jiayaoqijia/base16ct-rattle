// Copyright 2026 The base16ct-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use base16ct::{Error, HexDisplay};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn status(error: &Error) -> usize {
    match *error {
        Error::InvalidEncoding => 1,
        Error::InvalidLength => 2,
    }
}

// What a call into a slice gives: the status, the size of the slice that `Ok` gives, and what the slice holds.
fn into_slice(result: Result<usize, Error>, slice: Vec<u8>) -> (usize, usize, Vec<u8>) {
    match result {
        Ok(size) => (0, size, slice),
        Err(error) => (status(&error), 0, slice),
    }
}

fn whole(result: Result<Vec<u8>, Error>) -> (usize, usize, Vec<u8>) {
    match result {
        Ok(bytes) => (0, 0, bytes),
        Err(error) => (status(&error), 0, Vec::new()),
    }
}

// The size of a part of the slice, if that part is its start.
fn start(part: &[u8], whole: &[u8]) -> usize {
    if part.len() <= whole.len() && part == &whole[..part.len()] { part.len() } else { usize::MAX }
}

// What this library gives for a case.
fn answer(kind: u8, room: usize, input: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut slice: Vec<u8> = vec![170; room];
    match kind {
        b'l' | b'u' | b'm' => {
            let result = match kind {
                b'l' => base16ct::lower::decode(input, &mut slice).map(|r| r.to_vec()),
                b'u' => base16ct::upper::decode(input, &mut slice).map(|r| r.to_vec()),
                _ => base16ct::mixed::decode(input, &mut slice).map(|r| r.to_vec()),
            };
            into_slice(result.map(|r| start(&r, &slice)), slice)
        }
        b'L' => whole(base16ct::lower::decode_vec(input)),
        b'U' => whole(base16ct::upper::decode_vec(input)),
        b'M' => whole(base16ct::mixed::decode_vec(input)),
        b'e' | b'E' => {
            let result = if kind == b'e' {
                base16ct::lower::encode(input, &mut slice).map(|r| r.to_vec())
            } else {
                base16ct::upper::encode(input, &mut slice).map(|r| r.to_vec())
            };
            into_slice(result.map(|r| start(&r, &slice)), slice)
        }
        b'f' | b'F' => {
            let result = if kind == b'f' {
                base16ct::lower::encode_str(input, &mut slice).map(|r| r.as_bytes().to_vec())
            } else {
                base16ct::upper::encode_str(input, &mut slice).map(|r| r.as_bytes().to_vec())
            };
            into_slice(result.map(|r| start(&r, &slice)), slice)
        }
        b's' => (0, 0, base16ct::lower::encode_string(input).into_bytes()),
        b'S' => (0, 0, base16ct::upper::encode_string(input).into_bytes()),
        b'x' => (0, 0, format!("{:x}", HexDisplay(input)).into_bytes()),
        b'X' => (0, 0, format!("{:X}", HexDisplay(input)).into_bytes()),
        b'd' => (0, 0, format!("{}", HexDisplay(input)).into_bytes()),
        _ => match base16ct::decoded_len(input) {
            Ok(size) => (0, size, Vec::new()),
            Err(error) => (status(&error), 0, Vec::new()),
        },
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (room, next) = number(&data, from + 2);
        let (input, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (size, next) = number(&data, next);
        let (output, begin) = number(&data, next);
        let middle = begin + input;
        let end = middle + output;
        let (got_status, got_size, list) = answer(kind, room, &data[begin..middle]);
        if (got_status, got_size) == (status, size) && list.as_slice() == &data[middle..end] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
