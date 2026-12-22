# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `base16ct`

Copyright (c) 2018-2026 The RustCrypto Project Developers, under the [MIT](licenses/base16ct/LICENSE-MIT) or
[Apache-2.0](licenses/base16ct/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `base16ct/src/lib.rt`, `lower.rt`, `upper.rt`, `mixed.rt` | The interface of version 1.0.0: the names, the signatures, what each function does, the two errors and their messages |
| `base16ct/src/nibble.rt` | The arithmetic of the crate's `decode_nibble` and `encode_nibble`, which the crate takes from Steve Thomas's ConstTimeEncoding (`hex.cpp`), written here in `u16` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Proofs from another port

`base16ct/proofs/Slices.antt` and parts of `base16ct/proofs/Reading.antt` are adapted from
[hex-rattle](https://github.com/jiayaoqijia/hex-rattle), which is under the same license and has the same authors.

## The definition

`base16ct/specs/Lib.antt` follows section 8 of [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), by S. Josefsson,
which calls the encoding base 16. It copies no text from there. One of the RFC's examples is in
`base16ct/proofs/Examples.antt`, beside some from the documentation of the Rust crate.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
