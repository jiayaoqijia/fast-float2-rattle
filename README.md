<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fast-float2-rattle</h1>

<p align="center">
  <strong>Decimal text to floats, rounded correctly, proved</strong>
  <br />
  The Rust crate <a href="https://github.com/Alexhuszagh/fast-float-rust"><code>fast-float2</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20fast--float2%200.2.4-98%2C005%20cases-blue" alt="tested against fast-float2 0.2.4: 98,005 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Alexhuszagh/fast-float-rust"><img src="https://img.shields.io/badge/port%20of-fast--float2-dea584?logo=rust&amp;logoColor=white" alt="port of: fast-float2" /></a>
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
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security.
>
> `parse` and `parse_partial` for `f64` and `f32` are proved: which bytes are read, and which float they give. That the
> float at the start of a text is the longest one is tested only, and so is the agreement with the Rust crate. It is
> about twice as slow as the Rust crate, and it takes `&[u8]` only. The rest is [missing](#what-is-missing).

Programs read floats from text all the time: CSV and JSON files, configuration, logs. The text `0.1` stands for a
number that no float holds, so the parser has to round, and to round right it may have to look at every digit: a text
can be just above or just below halfway between two floats, and only its 20th or 700th digit says which. Parsers that
take a short cut there are a classic source of answers that are off by one unit in the last place. Here it is proved,
for every text, that `parse` gives the float that Rattle's standard library defines for it, the nearest one, ties to
even, and that `parse_partial` reads exactly the bytes of the grammar.

```rust
let x = fast_float2::parse::<f64>(b"0.1");                    // Ok(0.1), the nearest f64
let y = fast_float2::parse::<f32>(b"16777217");               // Ok(16777216.0), a tie, to the even one
let z = fast_float2::parse::<f64>(b"1e400");                  // Ok(inf)
let p = fast_float2::parse_partial::<f64>(b"12.5kg");         // Ok((12.5, 4)): the float, and its length
let e = fast_float2::parse::<f64>(b"12.5kg");                 // Err: the whole text isn't a float
```

| Claim | Basis |
|:--|:--|
| `parse_partial` reads the bytes that the grammar says, and gives the float that Rattle's standard library reads from them, for every text; it fails exactly when no float begins the text | **Proved** |
| `parse` gives the float of the whole text, and fails exactly when the text isn't one float | **Proved** |
| The float at the start of a text is the longest one there | **Tested** |
| It gives the same results as the Rust crate in 98,005 cases, with halfway cases, long texts and malformed ones | **Tested** |
| It takes 1.7 to 2.1 times as long as the Rust crate | **Measured**, on one machine |

The Rust crate is widely used. On 23 December 2026, crates.io counted 41.8 million downloads of it and 73 crates that
depend on it. Among these are `polars-io`, `boa_engine`, `calamine` and `jsonb`.

## Features

- **Rounded by the standard library's proved parser.** The float of a text is `float_of` of Rattle's library, which
  `f64::from_str` and `f32::from_str` are proved to give: the nearest float to the exact decimal number, ties to even.
- **The grammar of the Rust crate**, proved: a sign, digits with a point, an exponent if one follows in full, or `inf`,
  `infinity` and `nan` in any case.
- **`parse` and `parse_partial`**, for `f64` and `f32`, and the trait `FastFloat` with `parse_float` and
  `parse_float_partial`.
- **No allocation**, and no `unsafe`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/fast-float2-rattle.git
cd fast-float2-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/fast-float2.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/fast-float2.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fast_float2_rattle")
local_path_override(module_name = "fast_float2_rattle", path = "../fast-float2-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@fast_float2_rattle//fast_float2",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`fast_float2/specs/Lib.antt`](fast_float2/specs/Lib.antt). A text is the list of its bytes,
and each function says how many bytes at its start are of one kind:

```
sign_len t = cond (begins minus t || begins plus t) 1 0           -- `-` or `+`, or nothing

exponent_len (mark ∷ rest) =                                      -- `e` or `E`, a sign, at least one digit
    let d = digits_len (drop (sign_len rest) rest) in
    cond (eqb (to_ascii_lowercase mark) 101 && ltb 0 d) (1 + sign_len rest + d) 0

number_len t =                                                    -- digits, a point, digits, an exponent
    let w = digits_len t in
    let p = cond (begins point (drop w t)) 1 0 in
    let f = digits_len (drop (w + p) t) in
    cond (ltb 0 (w + f)) (some (w + p + f + exponent_len (drop (w + p + f) t))) none

named_len t = cond (starts infinity_word t) 8 (cond (starts inf_word t || starts nan_word t) 3 0)

float_len t =                                                     -- a sign, then a number or a name
    let rest = drop (sign_len t) t in
    elim (number_len rest) [
      | some n ↦ some (sign_len t + n)
      | none ↦ cond (ltb 0 (named_len rest)) (some (sign_len t + named_len rest)) none
    ]
```

What the parsers give is said with `float_of` of Rattle's standard library, the float that a whole text stands for:

```
Partial value f text (Ok found) = (float_len text ≡ some found.1)             -- `×` means "and"
                                  × (float_of f (take found.1 text) ≡ some (value found.0))
Partial _ _ text (Err _) = float_len text ≡ none

Whole value f text (Ok x) = (float_len text ≡ some (length text)) × (float_of f text ≡ some (value x))
Whole _ _ text (Err _) = float_len text ≢ some (length text)
```

`float_of` takes the sign, reads the digits and the exponent as a whole number times a power of ten, and rounds that
exact value once to the format, to nearest with ties to even. Its proof, and that `from_str` gives it, are in the
standard library.

```mermaid
flowchart LR
    src["<b>fast_float2/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>fast_float2/specs</b><br/>the grammar"] --> rattle
    std["<b>Rattle's library</b><br/>float_of, from_str"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>fast_float2/proofs</b><br/>answers to the goals"] --> antt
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
| `parse_partial`, `FastFloat::parse_float_partial` | `Partial`: the length that `float_len` gives, and the float of those bytes; an error exactly when no float begins the text |
| `parse`, `FastFloat::parse_float` | `Whole`: the float of the whole text; an error exactly when the float at its start isn't all of it |
| `float_len` | The length of the float at the start of the text, by the grammar, or none |

Each holds for `f64` with `binary64` and for `f32` with `binary32`. Nothing panics, and every call ends.

Two facts make the error arms of the code impossible when a float begins the text, and are proved for every text: the
bytes that `float_len` measures are ASCII, so `str::from_utf8` accepts them, and `float_of` gives a float for them, so
`from_str` accepts them too.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`fast_float2/src`](fast_float2/src), and the definition above.
- **Rattle's standard library**, whose `float_of` says which float a text is, and whose proof shows that `from_str`
  gives it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The grammar takes digits as far as they go and an exponent only in full, but no theorem says that no longer prefix of
the text is a float. The proofs say nothing about how long a call takes.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `fast_float2` | 137 | 72 | 628 |

Most of the proofs are about lists of bytes: that the digits of a prefix are those of the text, cut off; that the
point, the sign and the exponent are read the same from the prefix as from the text; and that a word that `starts`
finds is spelled by those bytes. With these, the prefix is a float to `float_of`.

## Design

**The parser measures, and then reads.** `float_len` walks the text once, by the grammar, and gives the length of the
float at its start. The bytes up to there are then read by the standard library's `from_str`, which rounds:

```mermaid
flowchart LR
    t["bytes"] --> scan["float_len:<br/>sign, digits, point,<br/>digits, exponent,<br/>or a name"]
    scan -- "none" --> err["Err"]
    scan -- "some n" --> utf["the first n bytes<br/>as a str"]
    utf --> std["f64::from_str<br/>or f32::from_str"]
    std --> ok["Ok((x, n))"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class scan,utf,std step
    class ok,err done
```

The Rust crate reads the digits as it goes, with a fast path for up to 19 digits, the Eisel-Lemire algorithm and a
slow path with big numbers. This port reads the text twice instead, and its speed is that of the standard library's
parser.

## API

| Part | Available |
|:--|:--|
| Functions | `parse::<T>(s: &[u8])`, `parse_partial::<T>(s: &[u8])`, and `float_len` |
| `FastFloat` | `parse_float`, `parse_float_partial`, for `f32` and `f64` |
| `Error` | A unit struct, with `Clone`, `Copy`, `PartialEq`, `Eq` and `Debug` |

### What is missing

- Texts of any `AsRef<[u8]>` type: the functions take `&[u8]`, so pass `s.as_bytes()` for a `&str`.
- `Display` and `std::error::Error` for `Error`.
- The crate's feature `std`, which changes nothing here.

### What is different

- Nothing in the results, as far as the tests go.

## Use it with an AI model

[`skills/fast-float2-rattle`](skills/fast-float2-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/fast-float2-rattle
/plugin install fast-float2-rattle@fast-float2-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/fast-float2-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read the second column of a CSV line as an f64, and prove that it is the float of those bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fast_float2/src`](fast_float2/src) | The code, with its contracts |
| [`fast_float2/specs`](fast_float2/specs) | The grammar |
| [`fast_float2/proofs`](fast_float2/proofs) | The proofs |
| [`example`](example) | The number at the start of a field, with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. It goes over
98,005 texts and writes a line about each, with what `parse_partial` and `parse` give for `f64` and for `f32`, and the
proved program compares its lines with those of the Rust crate 0.2.4. Among the cases are:

- 59 names and malformed texts, such as `infinit`, `nan(123)`, `1e+`, `.e5`, `1_000` and `--1`, and 46 known hard
  cases, such as `2.2250738585072011e-308` and a text of 770 digits just below a halfway point
- 12,000 whole numbers for each format at, just below and just above a point halfway between two floats
- 1,800 decimal fractions for each format, written out exactly at a halfway point, and with digits added just above and
  just below it, down to the subnormals
- 60,000 random decimals with up to 20 or 60 digits, a point, a sign and an exponent
- 10,000 numbers followed by a tail, such as `x`, `e+`, `..` or `é`, and 300 texts of up to 900 digits

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in the scanner:
  - the digits stop one byte before the end of the text
  - a test for a byte misses the last byte of the text
  - `+` is no longer a sign
  - `inf` and `nan` have to be in lowercase
  - an `e` with no digits after it is taken as part of the number
  - a point alone is taken for a number
  - `infinity` takes only 3 bytes
  - `na` is taken for `nan`
- in the parsers:
  - `f32` is read as an `f64` and then rounded again
  - `parse` of `f64` and of `f32` accepts one byte after the float
  - `parse` reads only the float at the start
  - `parse_partial` says that the float takes the whole text

Each was refused because a contract was no longer proved, or a proof no longer held at the values that it printed.
Five more were refused too, among them `parse_partial` of `f64` reading the whole text instead of the float at its
start, and a `_` taken for a digit. They aren't counted, because they were refused only where a proof named a step that
was no longer there or had another type. The sources without the bugs build again.

</details>

## Benchmarks

One parse of a text, and the lower the better. `Rust` is `fast-float2` 0.2.4, compiled by rustc 1.97 with LTO. Rattle
always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Texts | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `f64`, up to 8 digits, such as `3141.5` | 62.7 ns | 37.0 ns | 35.8 ns |
| `f64`, 17 digits | 99.2 ns | 49.6 ns | 47.0 ns |
| `f64`, 16 digits and an exponent | 132.9 ns | 65.0 ns | 62.6 ns |
| `f32`, up to 8 digits | 63.8 ns | 34.8 ns | 35.5 ns |
| `f64` followed by ` kg`, by `parse_partial` | 81.2 ns | 44.6 ns | 43.6 ns |

This port is slower in every row: it takes 1.7 to 2.1 times as long as the Rust crate. It reads each text twice, once
to measure it and once in the standard library's parser, and that parser, which is proved, has none of the fast paths
of the Rust crate for short texts. The gap is largest for long texts and for texts with an exponent.

Measured on an Intel Xeon at 2.2 GHz that other programs used too. Each number is the least of 45 measurements, 15 in
each of 3 runs, over 4,096 texts, with the three programs in turn.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `fast-float2` there.

### Why does `parse_partial` give 1 for `1e+`?

An exponent counts only if it has a digit, so the float at the start is `1`, as in the Rust crate.

### Why not `str::parse`?

That works too, and gives the same floats: this library calls it. What this library adds is the grammar of the crate,
for bytes, and the float at the start of a text with its length, with proofs of both.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //fast_float2:fast_float2.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/fast-float2-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

fast-float2-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the grammar follow [`fast-float2`](https://github.com/Alexhuszagh/fast-float-rust), which is under
the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port. The rounding is that of Rattle's
standard library. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
