// Copyright 2026 The base16ct-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `base16ct` 1.0.0.
//!
//! A case is a line `KIND ROOM INPUT STATUS SIZE OUTPUT`, with all numbers in base 10. INPUT and OUTPUT are numbers
//! of bytes: those of the input follow the line, then those of the output, and then a line break. STATUS is 0 for
//! `Ok`, 1 for `InvalidEncoding` and 2 for `InvalidLength`. SIZE is the length of the slice that `Ok` gives, or 0.
//! The kinds are:
//!
//! - `l`, `u` and `m`: `decode` of `lower`, `upper` and `mixed`, into a slice of ROOM bytes that are all 170. The
//!   output is what the slice holds then.
//! - `L`, `U` and `M`: `decode_vec` of the same
//! - `e` and `E`: `encode` of `lower` and `upper`, into a slice as above
//! - `f` and `F`: `encode_str` of the same, into a slice as above
//! - `s` and `S`: `encode_string` of the same
//! - `x`, `X` and `d`: `HexDisplay` with `{:x}`, `{:X}` and `{}`
//! - `n`: `decoded_len`, where SIZE is its value

use base16ct::{Error, HexDisplay};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// Digits in lower case, in upper case, or in both, with now and then a character that isn't one.
    fn text(&mut self, len: usize) -> Vec<u8> {
        let case = self.below(3);
        let bad = self.below(4) == 0;
        let mut text: Vec<u8> = (0..len)
            .map(|_| {
                let is_upper = case == 1 || case == 2 && self.below(2) == 0;
                let v = self.below(16);
                if is_upper { b"0123456789ABCDEF"[v] } else { b"0123456789abcdef"[v] }
            })
            .collect();
        if bad && len > 0 {
            let close = b"/:@G`g\0 \x10\x80\xb0\xff";
            let at = self.below(len);
            text[at] = if self.below(2) == 0 { close[self.below(close.len())] } else { self.next() as u8 };
        }
        text
    }
}

fn status(error: &Error) -> u8 {
    match error {
        Error::InvalidEncoding => 1,
        Error::InvalidLength => 2,
    }
}

struct Out {
    out: std::io::BufWriter<std::fs::File>,
    count: usize,
}

impl Out {
    fn case(&mut self, kind: u8, room: usize, input: &[u8], status: u8, size: usize, output: &[u8]) {
        writeln!(self.out, "{} {} {} {} {} {}", kind as char, room, input.len(), status, size, output.len()).unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
        self.count += 1;
    }

    fn all(&mut self, input: &[u8], room: usize) {
        for kind in [b'l', b'u', b'm'] {
            let mut slice = vec![170u8; room];
            let result = match kind {
                b'l' => base16ct::lower::decode(input, &mut slice).map(|r| r.len()),
                b'u' => base16ct::upper::decode(input, &mut slice).map(|r| r.len()),
                _ => base16ct::mixed::decode(input, &mut slice).map(|r| r.len()),
            };
            match result {
                Ok(size) => self.case(kind, room, input, 0, size, &slice),
                Err(e) => self.case(kind, room, input, status(&e), 0, &slice),
            }
            let result = match kind {
                b'l' => base16ct::lower::decode_vec(input),
                b'u' => base16ct::upper::decode_vec(input),
                _ => base16ct::mixed::decode_vec(input),
            };
            let big = kind.to_ascii_uppercase();
            match result {
                Ok(bytes) => self.case(big, 0, input, 0, 0, &bytes),
                Err(e) => self.case(big, 0, input, status(&e), 0, &[]),
            }
        }
        match base16ct::decoded_len(input) {
            Ok(size) => self.case(b'n', 0, input, 0, size, &[]),
            Err(e) => self.case(b'n', 0, input, status(&e), 0, &[]),
        }
    }

    fn encodings(&mut self, input: &[u8], room: usize) {
        for kind in [b'e', b'E', b'f', b'F'] {
            let mut slice = vec![170u8; room];
            let result = match kind {
                b'e' => base16ct::lower::encode(input, &mut slice).map(|r| r.len()),
                b'E' => base16ct::upper::encode(input, &mut slice).map(|r| r.len()),
                b'f' => base16ct::lower::encode_str(input, &mut slice).map(|r| r.len()),
                _ => base16ct::upper::encode_str(input, &mut slice).map(|r| r.len()),
            };
            match result {
                Ok(size) => self.case(kind, room, input, 0, size, &slice),
                Err(e) => self.case(kind, room, input, status(&e), 0, &slice),
            }
        }
        self.case(b's', 0, input, 0, 0, base16ct::lower::encode_string(input).as_bytes());
        self.case(b'S', 0, input, 0, 0, base16ct::upper::encode_string(input).as_bytes());
        self.case(b'x', 0, input, 0, 0, format!("{:x}", HexDisplay(input)).as_bytes());
        self.case(b'X', 0, input, 0, 0, format!("{:X}", HexDisplay(input)).as_bytes());
        self.case(b'd', 0, input, 0, 0, format!("{}", HexDisplay(input)).as_bytes());
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the path of the file to write");
    let file = std::fs::File::create(&path).unwrap();
    let mut out = Out { out: std::io::BufWriter::new(file), count: 0 };
    // Every text of two characters, so every pair of nibble values, good or bad.
    for c in 0..=255u8 {
        for d in 0..=255u8 {
            out.all(&[c, d], 1);
        }
    }
    // Every byte, alone.
    for b in 0..=255u8 {
        out.encodings(&[b], 2);
    }
    let mut random = Random { state: 0x5eed_b16c };
    for _ in 0..4000 {
        let len = random.below(80);
        let text = random.text(len);
        let room = if random.below(4) == 0 { random.below(50) } else { len / 2 + random.below(3) };
        out.all(&text, room);
        let len = random.below(70);
        let bytes = random.bytes(len);
        let room = if random.below(4) == 0 { random.below(150) } else { 2 * bytes.len() + random.below(3) };
        out.encodings(&bytes, room);
    }
    out.out.flush().unwrap();
    eprintln!("{} cases", out.count);
}
