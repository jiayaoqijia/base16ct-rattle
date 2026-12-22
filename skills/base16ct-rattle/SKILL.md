---
name: base16ct-rattle
description: "Use base16ct-rattle, proved base 16 (hexadecimal) encoding and decoding for Rattle, written without branches on the data. Use when Rattle code (.rt files) writes keys, hashes or other secrets as hexadecimal text or reads them, when porting Rust code that uses the `base16ct` crate, or when a proof has to say what a hexadecimal text stands for."
license: GPL-3.0-only
---

# base16ct-rattle

Base 16 text, as in section 8 of RFC 4648, in three modules: `lower`, `upper` and `mixed`, which reads either case. Its
contracts are proved, so your own proofs can build on them. Constant time is **not** proved: the code has no branch on
the data, but nothing checks the machine code.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `base16ct-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/base16ct-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "base16ct_rattle")
   local_path_override(module_name = "base16ct_rattle", path = "../base16ct-rattle")
   ```

3. Add `"@base16ct_rattle//base16ct"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use base16ct::Error;

let mut buf = [0u8; 16];
let text = base16ct::lower::encode_string(b"kiwi");            // "6b697769"
let loud = base16ct::upper::encode_str(b"kiwi", &mut buf);     // Ok("6B697769")
let bytes = base16ct::mixed::decode_vec("6B697769");           // Ok(b"kiwi".to_vec())
let part = base16ct::lower::decode("6b697769", &mut buf);      // Ok(&buf[..4])
let bad = base16ct::lower::decode("6B697769", &mut buf);       // Err(Error::InvalidEncoding)
```

- **The input to `decode`** is a `&str`, a `&[u8]`, an array, or a reference to one. Write `&` for a `Vec` or a
  `String`.
- **`lower` takes only lower case and `upper` only upper case.** Use `mixed` for text from people.
- **There are two errors.** `InvalidLength`: an odd length, or a slice without room for the bytes (or the text, when
  encoding). `InvalidEncoding`: any character that isn't a digit. No place is given.
- **After `InvalidEncoding`, the slice holds a byte for each pair**, also for bad ones. Don't read it. After
  `InvalidLength` it is as it was.
- **`decoded_len(text)`** gives `Ok(len / 2)` or `InvalidLength`, and `encoded_len(bytes)` twice the length.
- `HexDisplay(&bytes)` formats with `{}`, `{:x}` and `{:X}`. It is tested, and has no contract.

## Prove with it

`Rattle.base16ct.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `digits is_upper bytes` | The text of the bytes |
| `value_lower`, `value_upper`, `value_mixed` | What a character stands for in each module, and 16 if it isn't a digit |
| `decode value room text` | `Ok` of the bytes, or `Err` of the error, for a slice of `room` bytes |
| `decode_vec value text` | What `decode_vec` gives |
| `after_decode value text slice` | What `decode` leaves in the slice |
| `fits room text`, `all_digits value text`, `bytes value text` | The parts of `decode` |

The decoders are generic, so their contract first says which list the input is:
`(text : List ℕ) × T-AsSlice.as_ref_gives src text × …`. For a `&[u8]` or a `&str` the list is `src.now`. Encoders
take a slice, so `base16ct::lower::encode_string(bytes)` gives `result ≡ digits false bytes.now`.

`Rattle.base16ct.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `decode-digits value u room list reads bytes room_ok` | Decoding the text of `list` gives it back, if `length list ≤ room`. `lower-reads`, `upper-reads` and `mixed-reads u` give `reads` |
| `decode_vec-digits value u list reads bytes` | The same for `decode_vec` |
| `decode-ok value room text list is` | From `decode … ≡ Ok list`: the text fits, all are digits, and `list ≡ bytes value text` |
| `refused value room text e is` | From `decode … ≡ Err e`: `InvalidLength` and it doesn't fit, or `InvalidEncoding`, it fits and a character is bad |
| `bad-digit value text e` | The place and the character that isn't a digit |
| `lower-canonical`, `upper-canonical` | What `lower` or `upper` takes is the text that its `encode` writes |
| `length-digits`, `digits-append` | The text is twice as long, and that of a whole is that of its parts |

`bytes : AreBytes list` says that each number is below 256. [`example/src/main.rt`](../../example/src/main.rt) has a
contract over `decode_vec value_mixed` that the default tactic proves alone.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
