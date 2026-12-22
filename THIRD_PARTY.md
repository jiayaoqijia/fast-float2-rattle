# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fast-float2`

By Ivan Smirnov, Alex Huszagh and its other contributors, as its `Cargo.toml` says, under the
[MIT](licenses/fast-float2/LICENSE-MIT) or [Apache-2.0](licenses/fast-float2/LICENSE-APACHE) license, as you choose.
Its source is at [Alexhuszagh/fast-float-rust](https://github.com/Alexhuszagh/fast-float-rust).

| Files | Follow |
|:--|:--|
| `fast_float2/src/lib.rt` | The interface of version 0.2.4: `parse`, `parse_partial`, the trait `FastFloat` with its two methods, and `Error` |
| `fast_float2/src/scan.rt` | The grammar of the crate's `parse_number` and `parse_inf_nan`: which bytes at the start of a text are a float |
| `fast_float2/src/fast.rt` | The crate's one pass over the sign, digits and exponent, and its fast path: the limits 2^53 and ±22 (2^24 and ±10 for `f32`) and the tables of powers of ten. The fast path is W. D. Clinger's, from "How to Read Floating Point Numbers Accurately" (1990) |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's standard library

The rounding is that of Rattle's standard library: `f64::from_str` and `f32::from_str` in
`rattle/library/core/src/str/parse_float.rt`, with their proofs, which are under the Apache License 2.0. This port
calls them, and its contracts use their definition, `float_of` in `rattle/library/core/specs/Numbers/FloatText.antt`,
and that of `begins`, `digits_len` and `point` from the same file.

`mul-exact` in `fast_float2/proofs/Clinger.antt` restates a private lemma, `mul_values`, of
`rattle/library/core/proofs/Values/Floats/LastPlaces.antt`, and `div-exact` beside it follows it. That file is
therefore under both licenses, as its header says. The proofs cite the library's lemmas `round_same`, `round_whole`,
`neg-round` and `with_sign-round`.

## The definition

The rest of `fast_float2/specs` was written for this port. It copies no text from elsewhere.

## The random numbers of the tests and benchmarks

`tests/vector_test/src/cases.rs` has xorshift64 by George Marsaglia, and `bench/src/times.rs` a linear congruential
generator with the constants of Donald Knuth's MMIX. Both are in the public domain. Some of the known hard cases in
`cases.rs` are numbers that are well known from the literature on float parsing, which are facts and not anyone's text.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
