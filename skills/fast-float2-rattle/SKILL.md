---
name: fast-float2-rattle
description: "Use fast-float2-rattle, a proved float parser for Rattle. Use when Rattle code (.rt files) reads an f64 or f32 from decimal text, as in CSV, JSON, configuration or log fields; needs the float at the start of a text and how many bytes it takes; when porting Rust code that uses the `fast-float2` or `fast-float` crate; or when a proof has to say which float a text stands for."
license: GPL-3.0-only
---

# fast-float2-rattle

Reading `f64` and `f32` from decimal text, with the interface of the Rust crate `fast-float2`. The parsers are proved,
so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fast-float2-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/fast-float2-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fast_float2_rattle")
   local_path_override(module_name = "fast_float2_rattle", path = "../fast-float2-rattle")
   ```

3. Add `"@fast_float2_rattle//fast_float2"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
let x: f64 = match fast_float2::parse::<f64>(b"3.14159") { Ok(x) => x, Err(_) => 0.0 };
let y = fast_float2::parse::<f32>(text.as_bytes());        // the whole text has to be a float
match fast_float2::parse_partial::<f64>(b"12.5kg") {      // Ok((12.5, 4)): the float at the start, and its length
    Ok((x, n)) => {}
    Err(_) => {}                                           // no float at the start
}
```

- **Takes `&[u8]`.** The Rust crate takes anything that is `AsRef<[u8]>`; pass `s.as_bytes()` for a `&str`.
- **The grammar**: an optional `+` or `-`, digits with at most one `.` and at least one digit, then an optional `e` or
  `E`, sign and digits. Or `inf`, `infinity` or `nan` in any case. No spaces, no `_`, no hex.
- **`parse_partial` takes the float at the start.** An `e` without digits after it isn't part of it: `1e+` gives 1
  byte. `infinity` gives 8 bytes, `infinit` 3.
- **Rounding** is to nearest, ties to even, from all the digits. Too large gives an infinity, too small a zero, each
  with the sign.
- **Missing**: the `FastFloat` methods on other types, `f16`, and options for other formats.

## Prove with it

`Rattle.fast_float2.specs` has the definitions; a text is the list of its bytes.

| Word | Meaning |
|:--|:--|
| `float_len text` | `some n` if the text begins with a float of `n` bytes, by the grammar above, else `none` |
| `float_of binary64 text` | The float that the whole text stands for, from Rattle's standard library: `some x` or `none` |
| `Partial value format text result` | What `parse_partial` gives: `Ok (x, n)` with `float_len text ≡ some n` and `float_of format (take n text) ≡ some x`, or `Err` with `float_len text ≡ none` |
| `Whole value format text result` | What `parse` gives: `Ok x` with `float_len text ≡ some (length text)` and `float_of format text ≡ some x`, or `Err` with `float_len text ≢ some (length text)` |

`value` is `λ x. x`, and `format` is `binary64` for `f64` and `binary32` for `f32`. After a call the fact is the
contract, as in the example: `fast_float2::parse_partial::<f64>(s)` gives `Partial (λ x. x) binary64 s.now result`.
`float_of` is `Rattle.core.specs.Numbers.FloatText.float_of`, the same that `f64::from_str` promises.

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
