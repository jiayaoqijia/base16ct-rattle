<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">base16ct-rattle</h1>

<p align="center">
  <strong>Base 16 without branches on the data, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/formats/tree/master/base16ct"><code>base16ct</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-2%20calls%2C%20proved-brightgreen" alt="unsafe: 2 calls, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20base16ct%201.0.0-525%2C056%20cases-blue" alt="tested against base16ct 1.0.0: 525,056 cases" /></a>
  <img src="https://img.shields.io/badge/constant%20time-not%20proved-orange" alt="constant time: not proved" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/formats/tree/master/base16ct"><img src="https://img.shields.io/badge/port%20of-base16ct-dea584?logo=rust&amp;logoColor=white" alt="port of: base16ct" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Constant time is not proved.** The Rust crate is made so that no branch and no table lookup depends on the data,
> and this port keeps its arithmetic. But the proofs here are about results only. Nothing checks the machine code for
> branches, and the compiler may add some. `HexDisplay` is tested, and has no contract.

Keys and other secrets are often written as hexadecimal text. The Rust crate `base16ct` writes and reads that text with
arithmetic in place of branches and tables, so that the time should not tell an attacker what the text is. This port
has the same three modules and the same arithmetic. It is proved that each function gives exactly the text, the bytes
or the error that a short definition says, that decoding gives back what was encoded, and exactly which texts are
refused.

```rust
let raw = b"\xab\xcd\x12\x34";
let mut buf = [0u8; 16];

assert!(base16ct::lower::decode("abcd1234", &mut buf) == Ok(&raw[..]));
assert!(base16ct::lower::encode(raw, &mut buf) == Ok(&b"abcd1234"[..]));
assert!(base16ct::lower::encode_str(raw, &mut buf) == Ok("abcd1234"));
assert!(base16ct::upper::encode_string(raw) == "ABCD1234");
assert!(base16ct::mixed::decode("abCD1234", &mut buf) == Ok(&raw[..]));

assert!(base16ct::lower::decode("abCD1234", &mut buf) == Err(Error::InvalidEncoding));
assert!(base16ct::lower::decode("abc", &mut buf) == Err(Error::InvalidLength));
assert!(base16ct::lower::decode("abcd1234", &mut buf[..3]) == Err(Error::InvalidLength));
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly the text, the bytes or the error of the definition, leaves the slice as the contract says, and reads or writes no memory that it shouldn't | **Proved**, for every input |
| Decoding undoes encoding, and a text is refused just when its length is wrong or a character isn't a digit of the case | **Proved** |
| `lower` and `upper` take only the texts that their `encode` writes | **Proved** |
| No branch or table lookup depends on the data | **No claim**: the code is written that way, and nothing checks it |
| It gives the same results as the Rust crate, also `HexDisplay`, in 525,056 cases | **Tested** |
| From 1 KiB on it is faster than the Rust crate as rustc builds it by default, and 1.3 to 1.8 times slower than Rust with AVX2. For 8 bytes it is slower than both | **Measured**, on one machine |

**Related work.** [hex-rattle](https://github.com/jiayaoqijia/hex-rattle) is a port of the crate `hex`, with SIMD code
and the place of a bad character. Its digits depend on the data, through a table and branches. This one follows
`base16ct`: no table, no branch on a character, and one error for all bad characters.

## Features

- **Proved from the definition**, for texts and slices of every length, in each of the three cases.
- **The crate's arithmetic.** A digit is decoded by three subtractions, two `&` and a shift, as in the crate. The proof
  checker tries all 256 characters for it.
- **What a slice holds after an error is proved too.** As in the crate, a text that fits but has a bad character still
  has a byte written for each pair.
- **Proved laws for callers**: decoding undoes encoding, `lower` and `upper` take only their own texts, and a refused
  text has a wrong length or a character that isn't a digit, which the lemma names.
- **The interface of the Rust crate**: `lower`, `upper`, `mixed`, `decoded_len`, `encoded_len`, `Error` and
  `HexDisplay`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/base16ct-rattle.git
cd base16ct-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/base16ct.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/base16ct.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes here. This library's
own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "base16ct_rattle")
local_path_override(module_name = "base16ct_rattle", path = "../base16ct-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@base16ct_rattle//base16ct",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`base16ct/specs/Lib.antt`](base16ct/specs/Lib.antt). Texts and slices are lists of bytes, and
`∷` puts one in front of a list:

```
digit is_upper v = cond (ltb v 10) (48 + v) (cond is_upper 65 97 + (v - 10))

digits u [] = []
digits u (byte ∷ rest) = digit u (byte / 16) ∷ digit u (byte % 16) ∷ digits u rest

value_lower c = …       -- 0 to 15 for 0-9 and a-f, and 16 for every other character
value_upper c = …       -- the same for 0-9 and A-F
value_mixed c = …       -- the same for all three

pair high low = cond (ltb low 16) (cond (ltb high 16) (high * 16 + low) (240 + low)) 255

bytes value (high ∷ low ∷ rest) = pair (value high) (value low) ∷ bytes value rest
bytes _ _ = []

fits room text = eqb (length text % 2) 0 && leb (length text / 2) room

decode value room text =
    cond (fits room text)
      (cond (all_digits value text) (Ok (bytes value text)) (Err InvalidEncoding))
      (Err InvalidLength)

after_decode value text slice =
    cond (fits (length slice) text) (bytes value text ++ drop (length text / 2) slice) slice
```

`pair` says what the crate writes for a pair with a bad character, which the crate doesn't document: 240 and the low
digit if only the high one is bad, and 255 if the low one is.

```mermaid
flowchart LR
    src["<b>base16ct/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>base16ct/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>base16ct/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `lower::encode`, `upper::encode` | If the slice has room, its start holds `digits` of the bytes, the result is that part, and the rest is as it was. Otherwise the result is `InvalidLength`, and the slice is as it was |
| `lower::encode_str`, `upper::encode_str` | The same, as a `&str` |
| `lower::encode_string`, `upper::encode_string` | The result is `digits` of the bytes |
| `lower::decode`, `upper::decode`, `mixed::decode` | The result is `decode` of the text with the room of the slice: the start of the slice with the bytes, or the error. The slice then holds `after_decode` |
| `lower::decode_vec`, `upper::decode_vec`, `mixed::decode_vec` | The result is `decode` with room for exactly the bytes |
| `decoded_len`, `encoded_len` | Half the length for an even one, or `InvalidLength`; twice the length |

Nothing panics, and every call ends. [`base16ct/specs/Lemmas.antt`](base16ct/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `decode-digits`, `decode_vec-digits` | Decoding undoes encoding: `lower` reads lower case, `upper` upper case and `mixed` both |
| `decode-ok`, `decode-takes` | A text is taken if and only if it fits and every character is a digit, and then it gives `bytes` |
| `refused`, `bad-digit` | A refused text has a wrong length (`InvalidLength`), or else fits and has a character that isn't a digit (`InvalidEncoding`), and `bad-digit` says where |
| `fits-is` | `fits` holds just for an even length and enough room |
| `lower-canonical`, `upper-canonical` | What `lower` or `upper` takes is exactly the text that its `encode` writes for those bytes |

[`example`](example) uses the contracts for a function that brings a text in any case to lower case.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`base16ct/src`](base16ct/src), and the definition above. The proof
  checker also computes [known texts](base16ct/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing, which is what the crate is
for. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 244 | 141 | 900 |

The arithmetic of a digit needs no work by hand: the proof checker computes it for every character, and every pair of
digit values. Most of the proof is about the slice, and what a pair at a time adds to it.

## Design

**Writing.** Each half of a byte is a number `v` below 16. The digit is `v + 48`, and the code adds 39 (or 7 for upper
case) without a branch: `57 - (v + 48)` wraps around below zero exactly when `v` is 10 or more, so its high byte is
then all ones, and masks the 39.

**Reading.** Each range of digits is tested with two subtractions: `(below - c) & (c - above)` has its high byte all
ones only if `c` lies between them. That mask keeps `c - offset`, and the sum over the ranges is the value, or 65535
for a character in none of them.

```mermaid
flowchart LR
    c["a character"] --> r1["<b>0-9</b><br/>mask · (c - 47)"]
    c --> r2["<b>a-f</b><br/>mask · (c - 86)"]
    c --> r3["<b>A-F</b><br/>mask · (c - 54)<br/>(upper, mixed)"]
    r1 --> sum(("65535 +"))
    r2 --> sum
    r3 --> sum
    sum --> v["0 to 15,<br/>or 65535"]
    v --> pair["<b>high · 16 | low</b><br/>in 16 bits"]
    pair --> byte["the low byte<br/>to the slice"]
    pair --> err["the high byte<br/>into the error"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class r1,r2,r3,pair step
    class byte done
    class err bad
```

The error is the `|` of the high bytes of all pairs, so it is looked at once, after the last pair. The crate computes in
`i16`. Here the same bits are computed in `u16`, where a shift right by 8 gives `0x00FF` in place of `0xFFFF`; both are
masked with a number below 256, so the results are the same.

## API

| Part | Available |
|:--|:--|
| `lower`, `upper` | `decode`, `decode_vec`, `encode`, `encode_str`, `encode_string` |
| `mixed` | `decode`, `decode_vec` |
| Lengths | `decoded_len`, `encoded_len` |
| `Error` | `InvalidEncoding`, `InvalidLength`, with `Clone`, `Copy`, `Debug`, `Display`, `PartialEq`, `Eq`, `std::error::Error` |
| `HexDisplay` | `{}` and `{:X}` in upper case, `{:x}` in lower case |

`decode` takes what can be seen as a slice of bytes and be copied: `&str`, `&[u8]`, `&String`, `&Vec<u8>`, arrays and
references to them.

### What is missing

- The alias `base16ct::Result<T>`. Write `Result<T, base16ct::Error>`.
- A `String` or a `Vec` by value as the input of `decode`. Write `&` before it.
- `From<Error> for core::fmt::Error`, and a `no_std` build.
- A proof about time. See the warning at the top.

## Use it with an AI model

[`skills/base16ct-rattle`](skills/base16ct-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/base16ct-rattle
/plugin install base16ct-rattle@base16ct-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/base16ct-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a 32-byte key from the command line as lower-case hexadecimal text, and prove that every other text is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`base16ct/src`](base16ct/src) | The code, with its contracts |
| [`base16ct/specs`](base16ct/specs) | The definition of the text, and laws for callers |
| [`base16ct/proofs`](base16ct/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 525,056 cases, and compares each with what the Rust crate 1.0.0 gave: the status, the size of
the slice that `Ok` gives, and the whole slice afterwards, which is filled with 170 before each call. Among them are
every text of two characters with each of the three cases, into a slice and into a `Vec`, which covers each pair of
digit values and bad characters; every single byte, encoded in both cases and shown by `HexDisplay`; and 4,000 random
texts and 4,000 random byte strings with slices of the right size, a little too large and too small. A quarter of the
texts have a character that isn't a digit. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Fourteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `upper::encode` starts the letters one place too late
- `encode` refuses a slice of just the right size
- `encode_str` refuses a slice of just the right size
- `lower::encode_str` writes upper case
- `upper::encode_string` writes lower case
- `lower::decode` takes `g` as a digit
- `mixed::decode` reads `A` as 9
- `decode` refuses a slice of just the right size
- `decode` drops the high bit of each byte
- `decode` gives `InvalidEncoding` for a text of odd length
- `decode_vec` reads with the alphabet of the next case
- `decode_vec` skips the first character
- `decoded_len` gives `InvalidEncoding` for a text of odd length
- `encoded_len` gives three characters a byte

Each time the build stopped with a goal that was open or false for some value, and made no executable. Bugs that the
build refused only because a proof no longer fit the code aren't counted.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes, so a text has twice as many characters. `Rust` is
`base16ct` 1.0.0, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets
rustc assume it too. Each figure is the best of three runs of nine.

| Call | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `lower::encode` | 8 bytes | 15.4 ns | 4.1 ns | 4.1 ns |
| `encode_string` | 8 bytes | 26.9 ns | 20 ns | 19.9 ns |
| `lower::decode` | 8 bytes | 37.2 ns | 12.6 ns | 7.1 ns |
| `mixed::decode` | 8 bytes | 50.3 ns | 15.3 ns | 8 ns |
| `decode_vec` | 8 bytes | 47 ns | 29.2 ns | 23 ns |
| `lower::encode` | 32 bytes | 7.3 ns | 9.2 ns | 5.6 ns |
| `encode_string` | 32 bytes | 36.1 ns | 25.3 ns | 21.7 ns |
| `lower::decode` | 32 bytes | 21.5 ns | 35.5 ns | 10.4 ns |
| `mixed::decode` | 32 bytes | 26.7 ns | 39.3 ns | 13.1 ns |
| `decode_vec` | 32 bytes | 35.9 ns | 50.9 ns | 25.7 ns |
| `lower::encode` | 1 KiB | 206 ns | 226 ns | 162 ns |
| `encode_string` | 1 KiB | 228 ns | 278 ns | 206 ns |
| `lower::decode` | 1 KiB | 451 ns | 974 ns | 261 ns |
| `mixed::decode` | 1 KiB | 611 ns | 1.18 µs | 336 ns |
| `decode_vec` | 1 KiB | 468 ns | 1.01 µs | 284 ns |
| `lower::encode` | 1 MiB | 208 µs | 222 µs | 158 µs |
| `encode_string` | 1 MiB | 251 µs | 271 µs | 211 µs |
| `lower::decode` | 1 MiB | 463 µs | 1.02 ms | 259 µs |
| `mixed::decode` | 1 MiB | 620 µs | 1.22 ms | 341 µs |
| `decode_vec` | 1 MiB | 481 µs | 1.07 ms | 281 µs |

This port is slower for short inputs: for 8 bytes 1.3 to 3.8 times slower than Rust, and up to 6 times slower than
Rust with AVX2. From 1 KiB on it is faster than Rust as rustc builds it by default, above all when decoding, and 1.3
times (encoding) to 1.8 times (decoding) slower than Rust with AVX2. Neither has SIMD code of its own.

## FAQ

**Is it constant time?** Not proved. The source has no branch and no table on the data, as in the crate, but the
compiler and the processor decide what runs. If that matters, check the machine code of your build and measure it.

**Why does a bad text still change my slice?** The crate writes every pair before it looks at the error, so that the
time doesn't depend on where the bad character is. This port does the same, and the contract says exactly which bytes
are written. Throw the slice away after an error.

**Why two errors only?** The crate has one error for all bad characters on purpose: saying which one would need a
branch on the data.

**Which of the crate's advisories does this rule out?** RustSec lists none for `base16ct`.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/base16ct-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface and the arithmetic are those of the Rust crate
[`base16ct`](https://github.com/RustCrypto/formats/tree/master/base16ct) by the RustCrypto developers, under MIT or
Apache-2.0, whose notices are in [`licenses/base16ct`](licenses/base16ct). [THIRD_PARTY.md](THIRD_PARTY.md) has the
details.
