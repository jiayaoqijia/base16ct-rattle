# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Encoding gives exactly the text of the bytes**, for every slice of bytes, in lower and in upper case. The contracts
are in [`base16ct/src/lower.rt`](base16ct/src/lower.rt) and [`upper.rt`](base16ct/src/upper.rt), and the text is
defined in [`base16ct/specs/Lib.antt`](base16ct/specs/Lib.antt). If the slice is too short, the error is
`InvalidLength` and the slice stays as it was.

**Decoding gives exactly the bytes, or exactly the error**, in each of the three modules. A text is refused with
`InvalidLength` just when its length is odd or the slice has no room for its bytes, and otherwise with
`InvalidEncoding` just when a character isn't a digit of the module's case. Every other text is taken.

**A slice is left as the contract says**, also after an error. After `InvalidEncoding` it holds a byte for each pair,
as in the crate.

**Decoding undoes encoding**, in every module that reads the case, and `lower` and `upper` take only the texts that
their own `encode` writes. These laws and more are in [`base16ct/specs/Lemmas.antt`](base16ct/specs/Lemmas.antt).

**The digit arithmetic is the crate's.** The proof checker computes it for all 256 characters, and for the 17 by 17
values that a pair can give.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- Two functions have an `unsafe` block, which turns bytes into a `str` or a `String`. The build asks for a proof that
  they are valid UTF-8, and has it. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or
  adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the time depend on the data? | **Nothing is proved.** The code has no branch and no table lookup on the data, as in the crate, but nothing checks the machine code, and the compiler may add branches |
| Is `HexDisplay` right? | It is tested against the crate, and has no contract |
| Is an error's message right? | The tests compare it with that of the Rust crate. It has no contract |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 525,056 cases give the same results. The contracts say nothing of the crate |
| What if the input is of a type of your own, with an `AsRef<[u8]>`? | The contract speaks of the bytes that its `as_ref_gives` allows. If you leave that out, the contract says little |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** It is about 60 lines. [`base16ct/proofs/Examples.antt`](base16ct/proofs/Examples.antt)
  has known texts, among them those of RFC 4648, that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
