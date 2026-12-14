*Rust Basics · Deep dive 2 of 12*

# Basic types, properly

Integers, floats, `bool`, `char`, tuples, arrays and slices, plus the rules that bite: overflow, NaN, lossy casts and inference. Every snippet targets the 2024 edition and is checked against rustc 1.97 in this repo. You can also paste any of them into the [Rust Playground](https://play.rust-lang.org/) (wrap in `fn main() { … }` where needed).

## How to use this lesson

This lesson is a Cargo package, `basics-02-types`, in this directory:

- `examples/`: every code block that compiles is a runnable example, named after its section (`s05_as_casts.rs`). Run one with `cargo run -p basics-02-types --example <name>`. Where the output is deterministic, the example carries an `// expect-stdout:` block that the checker compares with the real output, so the `// value` comments below are verified.
- `snippets/`: every code block that is meant to fail is a standalone file whose header names the error rustc must report. Try one with `rustc --edition 2024 snippets/<name>.rs`.
- `src/exercises.rs`: the practice problems at the end, as functions with `todo!()` bodies. Run `cargo test -p basics-02-types` to check your work. Reference solutions are in `src/solutions.rs` (`cargo test -p basics-02-types --features solutions`).
- `cargo xtask check course/01-basics/02-types` (from the repo root) validates all of the above in one go.

Each code block below is followed by a ▶ line that names the file backing it (for a quiz, that line is inside the answer). Overflow behaviour differs between debug and release builds: add `--release` to a `cargo run` to see the other side.

**Sections:** [1 · Integers](#ints) · [2 · Overflow](#overflow) · [3 · Floats & NaN](#floats) · [4 · bool, char, str](#text) · [5 · Casting](#casts) · [6 · Tuples, arrays, slices](#compound) · [7 · Inference & turbofish](#inference) · [Exercises](#exercises) · [Cheat-sheet](#recap)

<a id="ints"></a>

## Integers: sizes, literals and the i32 default

Rust has ten fixed-width integer types plus two pointer-sized ones. Signed types use two's complement. There are no implicit conversions between any of them: an `i32` and an `i64` can't be added without saying how.

| Bits | Signed | Unsigned | Signed range |
|---|---|---|---|
| 8 | `i8` | `u8` | −128 … 127 (u8: 0 … 255) |
| 16 | `i16` | `u16` | −32 768 … 32 767 |
| 32 | `i32` | `u32` | ≈ ±2.1 × 10⁹ |
| 64 | `i64` | `u64` | ≈ ±9.2 × 10¹⁸ |
| 128 | `i128` | `u128` | ≈ ±1.7 × 10³⁸ |
| pointer | `isize` | `usize` | 32 or 64 bits, matching the target |

`usize` is the type of lengths and indices: `len()` returns it and `[]` indexing requires it. Every type exposes its limits as associated constants: `i8::MIN`, `u8::MAX`, `u32::BITS`.

### Literals

```rust
let a = 42;                 // i32: nothing else constrains it, so the default applies
let b = 42u8;               // type suffix
let c: u64 = 42;            // annotation
let d = 1_000i64;           // underscores are ignored anywhere after the first digit
let mask = 0b1111_0000u8;   // 240  binary
let perms = 0o755;          // 493  octal (note: 0o, not a leading 0)
let red = 0xff;             // 255  hex
let byte = b'A';            // 65   byte literal, type u8 only
let e = 2.5e3_f32;          // 2500 a float with exponent and suffix
println!("{mask} {perms} {red} {byte} {e}");   // 240 493 255 65 2500

// Inference beats the default: i is used as an index, so it becomes usize.
let v = [10, 20, 30];
let i = 2;
println!("{}", v[i]);          // 30
```

▶ Run: `cargo run -p basics-02-types --example s01_literals`

> The `i32` default is a *fallback*, not a rule. An unsuffixed literal starts as a placeholder type `{integer}`; the compiler resolves it from how the value is used anywhere in the function, and falls back to `i32` only if nothing pins it down.

**Quiz:** Does this compile, and if so what does it print?

```rust
let x = 3_000_000_000;
println!("{x}");
```

- **A.** Prints 3000000000: the compiler widens to `i64` because the value needs it
- **B.** Prints a wrapped negative number
- **C.** Compile error: literal out of range for `i32`

<details>
<summary>Answer</summary>

**C.** Compile error: literal out of range for `i32`

Right. Literal size never drives inference. Nothing constrains `x`, so it falls back to `i32`, and the deny-by-default lint `overflowing_literals` rejects 3 000 000 000. Fix it with `let x: i64 = …` or the suffix `3_000_000_000u32`.

▶ Must fail to compile: [snippets/s01_quiz_literal_out_of_range.rs](snippets/s01_quiz_literal_out_of_range.rs)

</details>

**Quiz:** What happens here?

```rust
let x = 2.pow(10);
```

- **A.** `x` is the `i32` 1024
- **B.** Error E0689: can't call method `pow` on ambiguous numeric type `{integer}`
- **C.** Parse error: `2.` is read as a float

<details>
<summary>Answer</summary>

**B.** Error E0689: can't call method `pow` on ambiguous numeric type `{integer}`

Right. Method lookup needs a concrete receiver type, and the `i32` fallback happens too late for that. Even `let x: i32 = 2.pow(10);` fails the same way, because the method is resolved on the receiver, not from the result. Write `2_i32.pow(10)`.

▶ Must fail with E0689: [snippets/s01_quiz_pow_on_ambiguous.rs](snippets/s01_quiz_pow_on_ambiguous.rs)

</details>

### Common pitfalls

- **No implicit widening.** `a + b` with `a: i32`, `b: i64` is E0308 (mismatched types), reported together with E0277 (``cannot add `i64` to `i32` ``). Convert explicitly, preferably with `i64::from(a)` (see Section 5).
- **Unary minus on unsigned** is E0600: `-x` where `x: u32` doesn't compile.
- **Precedence:** `-2i32.pow(2)` is `-(2.pow(2))` = `-4`, because method calls bind tighter than unary minus.
- **Division truncates toward zero** and `%` takes the sign of the dividend: `-7 / 2 == -3`, `-5 % 3 == -2`. Use `rem_euclid` / `div_euclid` for a mathematical modulus: `(-5i32).rem_euclid(3) == 1`.

<a id="overflow"></a>

## Overflow: debug vs release, and saying what you mean

Plain `+ - *` on integers have two behaviours depending on the `overflow-checks` setting. It is on in the default `dev` profile (`cargo build`, `cargo run`, `cargo test`) and off in `release`:

- **Debug:** overflow panics with `attempt to add with overflow` (or subtract, multiply…).
- **Release:** overflow wraps silently in two's complement. This is defined behaviour, never UB, but it is almost always a bug.

You can turn checks on in release with `overflow-checks = true` under `[profile.release]` in `Cargo.toml`. Two cases panic in *every* profile: integer division or remainder by zero, and `MIN / -1` on signed types.

```rust
fn main() {
    let x: u8 = std::env::args().count() as u8 + 254; // 255 when run with no arguments
    let y = x + 1;
    println!("{y}");
}
// cargo run            -> thread 'main' panicked at src/main.rs:3:13: attempt to add with overflow
// cargo run --release  -> 0
```

▶ Run: `cargo run -p basics-02-types --example s02_overflow_debug_panics` (panics, as intended; add `--release` and it prints 0)

> If the overflow is visible at compile time, e.g. `let x: u8 = 255 + 1;`, you don't get to run it at all: the deny-by-default lint `arithmetic_overflow` reports "this arithmetic operation will overflow" when you build or run it. That's why the example above smuggles the value in through `args()`. (This lint and `unconditional_panic` below run late in compilation, so `cargo check` does not report them; `cargo build` does.)

### Explicit overflow methods

Every integer type has four families of methods covering most operations (`add`, `sub`, `mul`, `div`, `rem`, `neg`, `pow`, `abs`, `shl`…). Not every family has every operation (there is no `saturating_shl` or `saturating_rem`, for example), and `neg`/`abs` variants exist only where they make sense. They behave the same in debug and release:

| Family | Returns | On overflow | Use for |
|---|---|---|---|
| `checked_*` | `Option<T>` | `None` | untrusted input, sizes, offsets |
| `wrapping_*` | `T` | wraps modulo 2ⁿ | hashes, checksums, RNGs |
| `saturating_*` | `T` | clamps to MIN / MAX | counters, health bars, audio |
| `overflowing_*` | `(T, bool)` | wrapped value + flag | multi-word arithmetic, carry bits |

```rust
let x: u8 = 250;
println!("{:?}", x.checked_add(5));         // Some(255)
println!("{:?}", x.checked_add(10));        // None
println!("{}", x.wrapping_add(10));         // 4
println!("{}", x.saturating_add(10));       // 255
println!("{:?}", x.overflowing_add(10));    // (4, true)

println!("{:?}", (-128i8).checked_abs());   // None: +128 doesn't fit in i8
println!("{:?}", 5u32.checked_div(0));      // None instead of a panic
println!("{}", 7u32.wrapping_mul(2_654_435_761)); // 1401181143, a typical hash step
```

▶ Run: `cargo run -p basics-02-types --example s02_explicit_overflow_methods`

For whole expressions of wrapping arithmetic, [`std::num::Wrapping<T>`](https://doc.rust-lang.org/std/num/struct.Wrapping.html) overloads the operators so you can write `a + b` instead of chains of `wrapping_add`.

**Quiz:** In a debug build, what does this do?

```rust
let total: u8 = [100u8, 100, 100].iter().sum();
println!("{total}");
```

- **A.** Prints 44 (300 mod 256)
- **B.** Prints 255 (sum saturates)
- **C.** Panics: attempt to add with overflow

<details>
<summary>Answer</summary>

**C.** Panics: attempt to add with overflow

Right. `Iterator::sum` uses ordinary `+`, so it inherits the profile's overflow behaviour: panic in debug, 44 in release. If you need a different policy, fold explicitly, e.g. `.fold(0u8, |a, &b| a.saturating_add(b))`, or sum into a wider type.

▶ Run: `cargo run -p basics-02-types --example s02_quiz_sum_overflow` (panics in debug; prints 44 with `--release`)

</details>

**Quiz:** What does this print, in both debug and release?

```rust
let hp: u32 = 5;
let dmg: u32 = 8;
println!("{} {:?}", hp.saturating_sub(dmg), hp.checked_sub(dmg));
```

- **A.** `0 None`
- **B.** `4294967293 None`
- **C.** `-3 Some(-3)`

<details>
<summary>Answer</summary>

**A.** `0 None`

Right. Saturating subtraction clamps at `u32::MIN` (0), and checked subtraction reports the overflow as `None`. The explicit methods are profile-independent, which is the whole point.

▶ Run: `cargo run -p basics-02-types --example s02_quiz_saturating_vs_checked`

</details>

### Common pitfalls

- **`v.len() - 1` on an empty collection** panics in debug ("attempt to subtract with overflow") and yields `usize::MAX` in release. Use `v.len().checked_sub(1)`, `v.last()`, or `saturating_sub`.
- Testing only in debug can hide release-only wraparound bugs, and vice versa a panic you saw in debug silently becomes wrong data in release. Pick the method that states your intent.
- `abs()` on `i32::MIN` overflows too. Use `checked_abs`, `unsigned_abs` or `abs_diff`.

<a id="floats"></a>

## Floats, NaN, and why f64 isn't Eq

`f32` and `f64` are IEEE-754 binary32 and binary64. Unsuffixed float literals default to `f64`, which on modern CPUs is about as fast as `f32` and much more precise. There is no implicit int-to-float conversion either.

```rust
let x = 2.0;              // f64
let y: f32 = 2.0;
// let z: f64 = 1;       // E0308: expected `f64`, found integer (write 1.0)
// let w = 5.0 / 2;      // E0277: cannot divide `{float}` by `{integer}`

println!("{}", 0.1 + 0.2);          // 0.30000000000000004
println!("{}", 0.1 + 0.2 == 0.3);   // false
println!("{}", 1.0 / 0.0);          // inf  (no panic for floats)
println!("{}", (-1.0f64).sqrt());   // NaN
println!("{}", -0.0 == 0.0);        // true
println!("{}", 0.1_f32 as f64);     // 0.10000000149011612: the f32 error becomes visible
```

▶ Run: `cargo run -p basics-02-types --example s03_float_basics`

### PartialEq vs Eq, PartialOrd vs Ord

IEEE-754 says `NaN` is not equal to anything, including itself. That breaks reflexivity (`a == a`), which `Eq` promises, so floats implement only `PartialEq`. Likewise `NaN` is unordered with everything, so they implement `PartialOrd` (where `partial_cmp` returns `Option<Ordering>`) but not `Ord`. Anything that requires a total order or hashing refuses floats:

```rust
let n = f64::NAN;
println!("{}", n == n);                       // false
println!("{}", n.is_nan());                   // true: the only reliable test
println!("{:?}", n.partial_cmp(&1.0));        // None
println!("{}", [1.0, f64::NAN].contains(&f64::NAN)); // false
println!("{:?}", f64::NAN.max(1.0));          // 1.0: min/max ignore a NaN operand

// v.sort();                        // E0277: the trait bound `f64: Ord` is not satisfied
// HashSet::<f64>::new().insert(x)  // E0599: `insert` exists, but its trait bounds (f64: Eq + Hash) were not satisfied

let mut v = vec![2.5, -1.0, f64::NAN, 9.0];
v.sort_by(f64::total_cmp);        // IEEE totalOrder: positive NaN sorts last
println!("{v:?}");                // [-1.0, 2.5, 9.0, NaN]
```

▶ Run: `cargo run -p basics-02-types --example s03_nan_and_ordering`

**Quiz:** Does this compile?

```rust
let mut v = vec![2.5, -1.0, 9.0];
v.sort();
```

- **A.** Yes, it sorts to `[-1.0, 2.5, 9.0]`
- **B.** No: `{float}: Ord` is not satisfied
- **C.** It compiles but panics if a NaN is present

<details>
<summary>Answer</summary>

**B.** No: `{float}: Ord` is not satisfied

Right. `sort` requires `T: Ord`, and no float type implements it, whether or not this particular vector contains a NaN. Use `v.sort_by(f64::total_cmp)`, or `sort_by(|a, b| a.partial_cmp(b).unwrap())` if a NaN should be a bug.

▶ Must fail with E0277: [snippets/s03_quiz_sort_floats.rs](snippets/s03_quiz_sort_floats.rs)

</details>

**Quiz:** Predict the output:

```rust
let n = f64::NAN;
println!("{} {}", n == n, n != n);
```

- **A.** `true false`
- **B.** `false true`
- **C.** `false false`

<details>
<summary>Answer</summary>

**B.** `false true`

Right. Every comparison involving NaN is false except `!=`, which is true. That's IEEE-754, not a Rust quirk, and it's exactly why `f64` can't be `Eq`.

▶ Run: `cargo run -p basics-02-types --example s03_quiz_nan_comparisons`

</details>

### Common pitfalls

- **Exact equality on computed floats.** Compare with a tolerance suited to your magnitudes, e.g. `(a - b).abs() < 1e-9`. `f64::EPSILON` is the gap above 1.0, not a universal tolerance.
- **Floats as map keys.** Not allowed directly. Store `to_bits()`, use integers (cents, not dollars), or a wrapper crate that defines a total order.
- **Silent NaN propagation.** One NaN poisons a whole computation, and `max`/`min` hide it by returning the other operand. Validate inputs at the boundary.

<a id="text"></a>

## bool, char, and a first look at &str vs String

### bool

`bool` is one byte with exactly two valid values. There is no truthiness: `if 1 { }` is E0308 (expected `bool`, found integer). `true as i32` is `1`, but the reverse cast `1 as bool` is E0054; write `n != 0`.

### char is a Unicode scalar value, not a byte

A `char` is always 4 bytes and holds any Unicode scalar value: U+0000 to U+D7FF or U+E000 to U+10FFFF (surrogate code points are excluded). That's very different from C's `char`; Rust's byte type is `u8`.

```rust
let c = 'é';                 // char, 4 bytes in memory
let crab = '🦀';              // still one char
let b = b'a';                // u8 = 97 (ASCII only)
let s = "a";                 // &str, not a char
// let x: char = b'a';         // E0308: expected `char`, found `u8`

println!("{}", c.len_utf8());                 // 2: bytes it needs inside a UTF-8 string
println!("{:?}", char::from_u32(0xD800));     // None: a surrogate isn't a scalar value
println!("{:?}", char::from(65u8));           // 'A'  (From<u8> is lossless)
println!("{:?}", char::try_from(0x1F980u32)); // Ok('🦀')
println!("{:?}", '7'.to_digit(10));           // Some(7)
println!("{}", '7' as u8);                    // 55: the code point, not the digit
println!("{}", ('a'..='e').count());          // 5: chars form ranges
```

▶ Run: `cargo run -p basics-02-types --example s04_char_basics`

### Strings, briefly

Text is UTF-8, so a string is a sequence of *bytes*, and one `char` takes 1 to 4 of them. The two everyday types:

- `&str`: a borrowed view into UTF-8 bytes somewhere (a pointer plus a length, 16 bytes on 64-bit). String literals are `&'static str`.
- `String`: an owned, growable, heap-allocated buffer (pointer, capacity, length: 24 bytes). `&String` derefs to `&str`, so take `&str` in function parameters.

```rust
let lit: &str = "héllo";
println!("{}", lit.len());            // 6: bytes, because é is 2 bytes
println!("{}", lit.chars().count());  // 5: chars
// lit[0]                 // E0277: the type `str` cannot be indexed by `{integer}`
// &lit[0..2]             // panics: end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)

let mut owned: String = lit.to_string();  // or String::from(lit)
owned.push_str("!");
let view: &str = &owned;                 // deref coercion; or owned.as_str()
println!("{view}");                       // héllo!
let joined = owned + " world";            // String + &str works (consumes owned)
// let bad = " world" + joined;           // E0369: cannot add `String` to `&str`
println!("{joined}");                     // héllo! world
```

▶ Run: `cargo run -p basics-02-types --example s04_str_vs_string`

**Quiz:** Predict the output:

```rust
println!("{}", 'A' as u8 + 1);
```

- **A.** `B`
- **B.** `66`
- **C.** Compile error: can't add an integer to a `char`

<details>
<summary>Answer</summary>

**B.** `66`

Right. `'A' as u8` is 65, and `65u8 + 1` is the `u8` 66, printed as a number. To get `'B'`, cast back: `('A' as u8 + 1) as char` (only `u8` may be cast to `char`).

▶ Run: `cargo run -p basics-02-types --example s04_quiz_char_as_u8`

</details>

**Quiz:** What do `"naïve".len()` and `"naïve".chars().count()` return?

- **A.** 5 and 5
- **B.** 6 and 5
- **C.** 20 and 5 (each char is 4 bytes)

<details>
<summary>Answer</summary>

**B.** 6 and 5

Right. `len()` counts UTF-8 bytes and `ï` takes two. A `char` is 4 bytes only as a standalone value; inside a `str`, characters are UTF-8 encoded.

</details>

### Common pitfalls

- Using `s.len()` as a character count, or slicing strings at arbitrary byte offsets. Use `char_indices()` to find safe boundaries.
- Writing `c as u8` on a non-ASCII `char`: `as` keeps only the low 8 bits of the code point, so `'🦀' as u8` (U+1F980) is 128, and `'é' as u8` is 233, which is its Latin-1 value, not a UTF-8 byte (é is `0xC3 0xA9` in UTF-8). `u8::try_from(c)` errors only for code points above U+00FF (it still gives `Ok(233)` for `'é'`), so if you need ASCII, check `c.is_ascii()`.
- Taking `&String` parameters: it forces callers with a `&str` to allocate. Take `&str`.

<a id="casts"></a>

## Casting: `as` vs From / TryFrom

`as` never fails and never panics. That's its danger: when the value doesn't fit, it quietly produces a different number. The rules:

- **Int → narrower int:** keep the low bits (truncate). **Same width, other signedness:** reinterpret the bits.
- **Int → wider int:** sign-extend if the *source* is signed, zero-extend if unsigned.
- **Float → int:** round toward zero, then *saturate* at the target's MIN/MAX; NaN becomes 0. (This has been defined since Rust 1.45; before that it was UB.)
- **Int → float:** round to nearest; large values lose precision.
- `bool` and `char` cast to any integer; only `u8` casts to `char` (E0604 otherwise).

```rust
println!("{}", 300i32 as u8);          // 44         300 = 0x12C, low byte 0x2C
println!("{}", -1i32 as u32);          // 4294967295 same bits, reinterpreted
println!("{}", 200u8 as i8);           // -56
println!("{}", -1i8 as i32);           // -1         sign-extended
println!("{}", -1i8 as u8 as i32);     // 255        zero-extended after the u8 step
println!("{}", (1u64 << 40) as u32);   // 0          all set bits were above bit 31

println!("{}", 3.99f64 as i32);        // 3          toward zero, not rounded
println!("{}", 300.7f64 as u8);        // 255        saturated
println!("{}", (-1.5f64) as u8);       // 0          saturated
println!("{}", f64::NAN as i32);       // 0
println!("{}", 16_777_217i32 as f32);  // 16777216   f32 has a 24-bit significand

let x: i32 = -5;
println!("{}", x as usize);            // 18446744073709551611 on 64-bit: a classic indexing bug
```

▶ Run: `cargo run -p basics-02-types --example s05_as_casts`

Note that `-1i32 as u32` means `(-1i32) as u32`: unary minus binds tighter than `as`.

### From / Into: lossless conversions

`From` is implemented only where every source value fits: `u8 → u16`, `i32 → i64`, `u32 → f64`, `u8 → char`, `bool → i32`, and so on. If `T: From<U>`, you also get `U: Into<T>`. The compiler then guarantees the conversion can't lose data, and if someone later narrows a type, the code stops compiling instead of silently truncating.

```rust
let a: u8 = 200;
let wide = i64::from(7i32);  // explicit target type
let w: u16 = a.into();       // target from the annotation
let u = usize::from(5u16);  // ok: usize is at least 16 bits
// usize::from(5u32)           // E0277: the trait bound `usize: From<u32>` is not satisfied
                               // (usize might be 16 bits on some targets)
println!("{wide} {w} {u}");    // 7 200 5
```

▶ Run: `cargo run -p basics-02-types --example s05_from_into`

### TryFrom / TryInto: fallible conversions

When a value might not fit, `TryFrom` returns a `Result`. `TryFrom` and `TryInto` are in the prelude since the 2021 edition (so also in 2024), so no `use` is needed.

```rust
println!("{:?}", u8::try_from(200i32));   // Ok(200)
println!("{:?}", u8::try_from(300i32));   // Err(TryFromIntError(PosOverflow))
let r: Result<u8, _> = 1000u32.try_into();
println!("{r:?}");                        // Err(TryFromIntError(PosOverflow))

fn to_index(i: i64) -> Option<usize> {
    usize::try_from(i).ok()     // negative or too big -> None
}
println!("{:?} {:?}", to_index(3), to_index(-1));   // Some(3) None
```

▶ Run: `cargo run -p basics-02-types --example s05_try_from`

The `PosOverflow` you see is the `Debug` output of a private field; match on `Err(_)` and use the error's `Display` text, not that detail.

> Rule of thumb: use `From`/`into` when widening, `TryFrom` when narrowing or changing sign, and reserve `as` for when you *want* truncation or wrapping (bit manipulation, hashing) or for float ↔ int where saturation is acceptable. Clippy's `cast_possible_truncation` and `cast_sign_loss` lints (in the `pedantic` group) can flag the rest.

**Quiz:** What does `println!("{}", 300i32 as u8)` print?

- **A.** `255`
- **B.** `44`
- **C.** It panics in debug builds

<details>
<summary>Answer</summary>

**B.** `44`

Right. Integer-to-integer `as` keeps the low 8 bits: 300 − 256 = 44. It never panics, even in debug; overflow checks apply to arithmetic, not casts.

</details>

**Quiz:** Predict the output:

```rust
println!("{} {} {}", (-1.5f64) as u8, 300.7f64 as u8, f64::NAN as i32);
```

- **A.** `0 255 0`
- **B.** `255 44 -2147483648`
- **C.** `254 45 0`

<details>
<summary>Answer</summary>

**A.** `0 255 0`

Right. Float → int casts truncate toward zero and saturate: −1.5 → −1 → clamped to 0; 300.7 → 300 → clamped to 255; NaN → 0.

▶ Run: `cargo run -p basics-02-types --example s05_quiz_float_to_int`

</details>

**Quiz:** Does this compile?

```rust
let x = 5u8;
let y: u32 = x.into();
let z: u8 = y.into();
```

- **A.** Yes: `y` is 5, which fits in `u8`
- **B.** No: `u8: From<u32>` is not satisfied (line 3)
- **C.** No: `into()` needs a turbofish on both lines

<details>
<summary>Answer</summary>

**B.** No: `u8: From<u32>` is not satisfied (line 3)

Right. Line 2 widens and is fine. Line 3 narrows, and `From` is only implemented for conversions that are lossless for *every* value of the type, so it's E0277. Use `u8::try_from(y)` or `y.try_into()`.

▶ Must fail with E0277: [snippets/s05_quiz_into_narrowing.rs](snippets/s05_quiz_into_narrowing.rs)

</details>

### Common pitfalls

- `as usize` on a possibly negative `i32` or `i64` turns −1 into a huge index. Use `usize::try_from`.
- `as` chains read left to right and each step applies its own rule: `-1i8 as u8 as i32` is 255, while `-1i8 as i32` is −1.
- Large `u64`/`i64` values (IDs, timestamps in ns) cast to `f64` lose precision above 2⁵³ and the round trip back is not the original value.

<a id="compound"></a>

## Tuples, unit, arrays and slices

### Tuples and the unit type

A tuple groups a fixed number of values of possibly different types. Its type is the list of its element types. Access fields with `.0`, `.1`… (an out-of-range index is a compile error, E0609) or destructure with a pattern.

```rust
let t: (i32, f64, &str) = (1, 2.0, "three");
let (a, b, c) = t;           // destructuring
let (first, _, _) = t;       // ignore parts with _
println!("{} {:?}", t.2, t);   // three (1, 2.0, "three")

let one = (5,);              // a 1-tuple: the trailing comma is required
let not_a_tuple = (5);       // just a parenthesised i32 (rustc warns: unused_parens)
println!("{}", (1, 'z') < (2, 'a'));   // true: comparison is lexicographic

let u: () = ();              // unit: the empty tuple, size 0
fn f() {}                     // same as fn f() -> ()
let r = f();                  // r: ()
let e = { 5; };               // a block ending in a statement has value ()
println!("{:?} {:?} {}", r, e, std::mem::size_of::<()>());   // () () 0
```

▶ Run: `cargo run -p basics-02-types --example s06_tuples_and_unit`

`()` is a real type with exactly one value. It's what functions "return" when they return nothing, what statements evaluate to, and it shows up in generics: `Result<(), E>` means "success carries no data", and a `HashMap<K, ()>` is effectively a set.

### Arrays: `[T; N]`

An array has a length that is *part of its type*: `[i32; 3]` and `[i32; 4]` are different types. It is stored inline (on the stack when it's a local), and it is `Copy` whenever `T` is, so assignment copies the whole thing.

```rust
let a = [1, 2, 3];             // [i32; 3]
let zeros = [0u8; 5];          // [0, 0, 0, 0, 0]
let grid = [[0u8; 3]; 2];      // [[0, 0, 0], [0, 0, 0]]
const N: usize = 3;
let sevens = [7u8; N];         // the length must be a constant
// let n = 3; let bad = [0; n];  // E0435: attempt to use a non-constant value in a constant
// let short: [i32; 3] = [1, 2]; // E0308: expected an array with a size of 3, found one with a size of 2
println!("{a:?} {zeros:?} {grid:?} {sevens:?}");   // [1, 2, 3] [0, 0, 0, 0, 0] [[0, 0, 0], [0, 0, 0]] [7, 7, 7]
```

▶ Run: `cargo run -p basics-02-types --example s06_arrays`

### Slices: `&[T]`

A slice is a view into a contiguous run of `T` whose length is known only at run time. `&[T]` is a *fat pointer*: data pointer plus length (16 bytes on 64-bit, versus 8 for `&[T; N]`, whose length lives in the type). Arrays, `Vec`s and ranges of either all give you slices, and `&[T; N]` / `&Vec<T>` coerce to `&[T]` automatically, so write functions against slices.

```rust
fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

let arr = [1, 2, 3, 4, 5];
let v = vec![4, 5];
println!("{}", sum(&arr));          // 15  &[i32; 5] coerces to &[i32]
println!("{}", sum(&v));            // 9   &Vec<i32> coerces too
println!("{}", sum(&arr[1..4]));    // 9   indices 1, 2, 3 -> 2 + 3 + 4 (end excluded)

let s: &[i32] = &arr[..];
let back: [i32; 5] = s.try_into().unwrap();  // slice -> array: checked length
println!("{back:?}");                        // [1, 2, 3, 4, 5]
```

▶ Run: `cargo run -p basics-02-types --example s06_slices`

### Bounds checking

Every `[]` index is checked. If the index is out of range at run time, the program panics with `index out of bounds: the len is 3 but the index is 3`; it never reads past the end. If the compiler can see the bad index at compile time, the deny-by-default lint `unconditional_panic` turns it into an error (in `cargo build`/`cargo run`, not in `cargo check`). For indices that may legitimately be out of range, use `get`, which returns an `Option`. The optimiser removes checks it can prove redundant, e.g. inside `for x in &arr`, so prefer iterators over index loops.

```rust
let a = [10, 20, 30];
println!("{:?}", a.get(0));    // Some(10)
println!("{:?}", a.get(10));   // None
// a[5]       // error: this operation will panic at runtime (index out of bounds: the length is 3 but the index is 5)
```

▶ Run: `cargo run -p basics-02-types --example s06_get_vs_index`

**Quiz:** Predict the output:

```rust
let mut a = [1, 2, 3];
let b = a;
a[0] = 99;
println!("{a:?} {b:?}");
```

- **A.** `[99, 2, 3] [99, 2, 3]`
- **B.** `[99, 2, 3] [1, 2, 3]`
- **C.** Compile error: `a` was moved into `b`

<details>
<summary>Answer</summary>

**B.** `[99, 2, 3] [1, 2, 3]`

Right. `[i32; 3]` is `Copy` because `i32` is, so `let b = a` copies all three elements. Arrays are values, not references; for big arrays that copy is real work.

▶ Run: `cargo run -p basics-02-types --example s06_quiz_array_copy`

</details>

**Quiz:** What happens?

```rust
let a = [0; 3];
let i = 7;
println!("{}", a[i]);
```

- **A.** Panics at run time: index out of bounds
- **B.** Compile error: this operation will panic at runtime
- **C.** Prints 0

<details>
<summary>Answer</summary>

**B.** Compile error: this operation will panic at runtime

Right. `i` is a plain constant binding, so const propagation sees index 7 into a length-3 array and the deny-by-default lint `unconditional_panic` rejects it: `error: this operation will panic at runtime` (`index out of bounds: the length is 3 but the index is 7`). Make the index depend on runtime input and you get the runtime panic instead. One surprise: `cargo check` accepts this program, because the lint runs only in a full build.

▶ Must fail to compile in a full build (`cargo check` accepts it): checked by [tests/lint_unconditional_panic.rs](tests/lint_unconditional_panic.rs) (`cargo test -p basics-02-types --test lint_unconditional_panic`)

</details>

**Quiz:** What is the type of `x` in `let x = (5);`?

- **A.** `(i32,)`, a 1-tuple
- **B.** `i32`
- **C.** `()`

<details>
<summary>Answer</summary>

**B.** `i32`

Right. Parentheses around a single expression only group it (rustc even warns about the unused parentheses). A 1-tuple needs a trailing comma: `(5,)`.

</details>

### Common pitfalls

- Taking `&Vec<T>` or `[T; N]` by value in signatures when `&[T]` would accept all of them.
- Expecting arrays to be cheap to pass around: a `[u8; 4096]` passed by value is a 4 KB copy.
- Index loops like `for i in 0..v.len() { v[i] }`: harder to read, and each access is checked unless the optimiser proves it safe. Iterate instead.

<a id="inference"></a>

## Type inference, annotations and the turbofish

Inference in Rust is **function-local**: signatures (parameters, return types, `const`/`static`, struct fields) must be written out, and inside a body the compiler solves for every type using all the constraints in that body, including uses that come *later*.

```rust
let x = 5;               // {integer} for now...
let y: u64 = x + 1;      // ...this line makes x a u64

let mut v = Vec::new();  // Vec<?>
v.push('a');           // now Vec<char>
println!("{y} {v:?}");  // 6 ['a']
```

▶ Run: `cargo run -p basics-02-types --example s07_backward_inference`

### When inference needs help

Generic functions whose type parameter appears only in the *return* type can't be inferred from their arguments. The usual suspects are `parse`, `collect`, `into`, `sum`, `product` and `Default::default`. You can supply the type in three places:

```rust
// 1. Annotate the binding
let n: i32 = "42".parse().unwrap();

// 2. Turbofish: ::<T> on the method or function
let n = "42".parse::<i32>().unwrap();
let total = [1, 2, 3].iter().sum::<i32>();
let v = (1..=4).collect::<Vec<_>>();     // _ = "infer this part": Vec<i32>

// 3. Let a later use constrain it
fn takes_u8(x: u8) {}
let m = "7".parse().unwrap();
takes_u8(m);                                // m: u8
println!("{n} {total} {v:?} {m}");          // 42 6 [1, 2, 3, 4] 7
```

▶ Run: `cargo run -p basics-02-types --example s07_three_ways_to_annotate`

The turbofish also appears on types in expression position, because there `Vec<i32>::new()` would parse as comparisons: rustc reports "comparison operators cannot be chained". Write `Vec::<i32>::new()`, or more idiomatically annotate the binding: `let v: Vec<i32> = Vec::new();`

> Debugging trick: to make the compiler tell you what type something has, assign it to a pattern of the wrong type, e.g. `let () = x;`. The E0308 error message names the real type. At run time, [`std::any::type_name_of_val(&x)`](https://doc.rust-lang.org/std/any/fn.type_name_of_val.html) returns it as a string (for debugging only; the format isn't stable).

**Quiz:** Does this compile?

```rust
let n = "5".parse().unwrap();
println!("{n}");
```

- **A.** Yes: it defaults to `i32` and prints 5
- **B.** No: E0284, type annotations needed
- **C.** Yes, but `n` is a `String`

<details>
<summary>Answer</summary>

**B.** No: E0284, type annotations needed

Right. `parse` is generic over any `F: FromStr`, and printing only requires `Display`, which dozens of types satisfy. The `i32` fallback applies to integer *literals*, not to generic parameters. Fix it with `parse::<i32>()` or `let n: i32`.

▶ Must fail with E0284: [snippets/s07_quiz_parse_needs_type.rs](snippets/s07_quiz_parse_needs_type.rs)

</details>

**Quiz:** After this code, what is the type of `x`?

```rust
let x = 5;
let y: u64 = x + 1;
```

- **A.** `i32`, and line 2 is a mismatched-types error
- **B.** `u64`
- **C.** `i32`, implicitly widened to `u64` on line 2

<details>
<summary>Answer</summary>

**B.** `u64`

Right. When line 1 is checked, `x` is still an unresolved `{integer}`; line 2 requires `x + 1` to be `u64`, which pins `x` to `u64`. The `i32` fallback never kicks in.

▶ Run: `cargo run -p basics-02-types --example s07_quiz_later_use_pins_type` (the example also prints the type of `x` with `std::any::type_name_of_val`)

</details>

### Common pitfalls

- Assuming inference flows only forward. A later line can change an earlier binding's type, which can make an "unrelated" edit produce a type error far away.
- `collect()` without a target type (E0283). Remember you can annotate partially: `Vec<_>`, `HashMap<_, _>`, `Result<Vec<_>, _>`.
- Over-annotating. Idiomatic Rust annotates signatures and the few places inference can't solve, and lets the rest flow.

<a id="exercises"></a>

## Practice, easy to harder

The exercises are real code in this package. Work in [`src/exercises.rs`](src/exercises.rs): each exercise is a function with a doc comment and a `todo!()` body. Check your work with:

```sh
cargo test -p basics-02-types                       # your code: fails until you replace every todo!()
cargo test -p basics-02-types --release             # same tests with overflow checks off
cargo test -p basics-02-types --features solutions  # the reference solutions in src/solutions.rs
```

Where overflow matters, the solution must pass in both debug and release. Try each one before opening the solution.

### 1 · Easy: fix the mixed arithmetic

This doesn't compile. Make it compile *without* `as`, so that the sum is computed exactly and the conversion back to `u8` reports failure instead of truncating. Print both.

```rust
let a: u8 = 200;
let b: u32 = 1000;
let c = a + b;      // E0308 (and E0277: cannot add `u32` to `u8`)
let d: u8 = c;
```

▶ Must fail with E0308: [snippets/s08_ex1_mixed_arithmetic.rs](snippets/s08_ex1_mixed_arithmetic.rs)

In `src/exercises.rs` this is `fn mixed_sum(a: u8, b: u32) -> (u32, Result<u8, TryFromIntError>)`, returning `c` and `d`.

<details>
<summary>Hint</summary>

Widen `a` losslessly with `From`, then narrow with `TryFrom`, which returns a `Result`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn mixed_sum(a: u8, b: u32) -> (u32, Result<u8, TryFromIntError>) {
    let c = u32::from(a) + b; // lossless widening
    let d = u8::try_from(c); // Err when c > 255; `c as u8` would silently truncate
    (c, d)
}
```

▶ Checked by `cargo test -p basics-02-types --features solutions` ([src/solutions.rs](src/solutions.rs)).

`mixed_sum(200, 1000)` returns `(1200, Err(TryFromIntError(PosOverflow)))`. For comparison, `1200u32 as u8` would silently give 176 (1200 mod 256).

</details>

### 2 · Medium: overflow-proof percentage

Write `fn percent(part: u32, whole: u32) -> Option<u8>` returning `part * 100 / whole`, or `None` if the multiplication overflows, `whole` is 0, or the result doesn't fit in a `u8`. It must behave identically in debug and release. Expected: `percent(1, 4) == Some(25)`, `percent(5, 0) == None`, `percent(3, 1) == None`, `percent(u32::MAX, 1) == None`.

<details>
<summary>Hint</summary>

`checked_mul` and `checked_div` both return `Option`, so `?` works on them inside a function returning `Option`. `Result::ok()` turns a `Result` into an `Option`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn percent(part: u32, whole: u32) -> Option<u8> {
    let scaled = part.checked_mul(100)?; // None on overflow
    let p = scaled.checked_div(whole)?; // None when whole == 0
    u8::try_from(p).ok() // None when p > 255
}
```

▶ Checked by `cargo test -p basics-02-types --features solutions` ([src/solutions.rs](src/solutions.rs)).

Note the consequence of checking the multiplication first: `percent(42_949_673, 42_949_673)` is `None` even though the ratio is 100%, because `42_949_673 * 100` overflows `u32`. The tests pin that behaviour down.

</details>

### 3 · Medium: digit sum, two ways

Write `fn digit_sum(s: &str) -> u32` that adds up the ASCII digits in a string and ignores everything else, so `digit_sum("a1b2c3 ٣") == 6` (the last character is an Arabic-Indic digit and must not count). Write it once over `chars()` and once over `bytes()`.

<details>
<summary>Hint</summary>

`char::to_digit(10)` returns `Option<u32>` and only accepts ASCII 0 to 9. For bytes, `u8::is_ascii_digit` and `b - b'0'` do the job; widen the result with `u32::from` before summing so the total can't overflow a `u8`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn digit_sum(s: &str) -> u32 {
    s.chars().filter_map(|c| c.to_digit(10)).sum()
}

pub fn digit_sum_bytes(s: &str) -> u32 {
    // Byte iteration is safe here: in UTF-8, bytes 0x30..=0x39 only ever mean ASCII
    // digits, because every byte of a multi-byte character is >= 0x80.
    s.bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| u32::from(b - b'0'))
        .sum()
}
```

▶ Checked by `cargo test -p basics-02-types --features solutions` ([src/solutions.rs](src/solutions.rs)).

</details>

### 4 · Harder: median of floats

Write `fn median(xs: &[f64]) -> Option<f64>` that ignores NaNs, returns `None` if nothing is left, and averages the two middle values for an even count. Expected: `median(&[3.0, f64::NAN, 1.0, 2.0]) == Some(2.0)`, `median(&[4.0, 1.0, 3.0, 2.0]) == Some(2.5)`, `median(&[f64::NAN]) == None`.

<details>
<summary>Hint</summary>

You can't sort the input slice (it's borrowed immutably), and you can't call `sort()` on floats at all. Copy into a `Vec<f64>` while filtering with `is_nan()`, then `sort_by(f64::total_cmp)`. Annotate the `Vec` so `collect` knows its target.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn median(xs: &[f64]) -> Option<f64> {
    let mut v: Vec<f64> = xs.iter().copied().filter(|x| !x.is_nan()).collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        Some(v[mid])
    } else {
        Some((v[mid - 1] + v[mid]) / 2.0) // mid >= 1 here, so no underflow
    }
}
```

▶ Checked by `cargo test -p basics-02-types --features solutions` ([src/solutions.rs](src/solutions.rs)).

</details>

<a id="recap"></a>

## Cheat-sheet

| Topic | Remember |
|---|---|
| Integer defaults | Unconstrained integer literal → `i32`; float literal → `f64`. Usage elsewhere in the function overrides the fallback. |
| Literals | `1_000`, `0xff`, `0o755`, `0b1010`, `b'A'` (u8), suffixes `5u8`, `2.0_f32`. Out-of-range literals are compile errors. |
| Indices | Lengths and indices are `usize`; `[]` is bounds-checked, `.get(i)` returns `Option`. |
| Overflow | Debug panics, release wraps. Say what you mean: `checked_` (Option), `wrapping_`, `saturating_`, `overflowing_` ((T, bool)). Division by zero always panics. |
| Floats | NaN ≠ NaN, so only `PartialEq`/`PartialOrd`. No `sort()`, no hashing: use `sort_by(f64::total_cmp)`, test with `is_nan()`. |
| bool / char | No truthiness. `char` = 4-byte Unicode scalar value; `u8` is a byte; only `u8 as char` is allowed. |
| Strings | `&str` borrowed UTF-8 view, `String` owned buffer. `len()` is bytes; no integer indexing. |
| `as` | Never fails: int narrowing truncates, sign changes reinterpret, float → int saturates (NaN → 0). |
| From / TryFrom | `From`/`into` for lossless widening; `TryFrom`/`try_into` returns `Result` for narrowing. Both in the prelude (2021 edition and later). |
| Tuples / unit | `t.0`, destructuring, `(x,)` for 1-tuples; `()` is the zero-sized "nothing" value. |
| Arrays / slices | `[T; N]`: length in the type, `Copy` if `T` is. `&[T]`: pointer + length, accept it in APIs. |
| Inference | Function-local, flows in both directions. Help it with `let x: T`, turbofish `::<T>`, or `_` for partial types. |

Reference: [The Book, ch. 3.2 Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html) · [Reference: type cast expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions) · [`f64::total_cmp`](https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp)

---

[← Back to the Rust Basics overview](../README.md) · [Next: Functions and expressions →](../03-functions/README.md)
