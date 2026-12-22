# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`float_len` measures the float at the start of a text by the grammar**, for every text: a sign, then digits with at
most one point and at least one digit, then an exponent if one follows in full, or else `inf`, `infinity` or `nan` in
any case. The definition is in [`fast_float2/specs/Lib.antt`](fast_float2/specs/Lib.antt), and the contract in
[`fast_float2/src/scan.rt`](fast_float2/src/scan.rt).

**`parse_partial` gives the float of those bytes, and its length**, and an error exactly when `float_len` finds no
float. The float is the one that Rattle's standard library reads from the bytes, `float_of`: the nearest to the decimal
number, and of two that are as near the even one, with an infinity past the largest. The proof shows that the bytes
that `float_len` measures are ASCII, so they are UTF-8, and that `float_of` reads a float from each such text, so
neither of the error arms of the code can be taken then.

**The fast path gives the same float.** A one-pass reader, in [`fast_float2/src/fast.rt`](fast_float2/src/fast.rt), is
proved to measure what `float_len` measures, and to give the whole number of the digits and the powers of ten that
`float_of` reads from those bytes, and the sign. When the whole number is at most 2^53 and the power of ten within ±22
(2^24 and ±10 for `f32`), one conversion, one multiplication or division by an entry of a table of powers of ten, and
perhaps a negation, are proved to give `float_of` of the bytes. The proof uses Rattle's model of IEEE 754: the
conversion and the table entry are exact, and the operation rounds the exact product or quotient once, to nearest.
Each table entry is checked to be exactly its power of ten by computation. Every other number goes to `from_str` as
before, with the length that the reader measured.

**`parse` gives the float of the whole text**, and an error exactly when the float at its start isn't the whole text.

Both hold for `f64` and `f32`, through the methods of `FastFloat` and the generic functions.

**Nothing panics, and every call ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the float at the start the longest one? | The grammar takes digits as long as they go, and an exponent only in full. That no longer prefix is also a float isn't stated; the tests compare the lengths with the Rust crate |
| Does it behave as the Rust crate does? | 98,005 cases give the same results. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 50 lines: the lengths of a sign, of digits, of an exponent, of a number and of a name.
- **The standard library's `float_of`**, and the proof that `f64::from_str` and `f32::from_str` give it. The rounding
  is proved there, not here.
- **Rattle's model of IEEE 754 arithmetic**, which says that `*`, `/` and `as f64` round their exact result once, and
  that unary `-` changes the sign. The fast path is proved against it, and the tests run it on the real processor.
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

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
