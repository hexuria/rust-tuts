# Primer: Basic types, properly

*This primer explains what a Rust type actually is, why Rust refuses to convert between number types on its own, and the iterator and `Option` tools the exercises use without the lesson teaching them. The lesson follows.*

## The big picture

At the machine level there are only bytes. A type is the rule that says how many bytes a value takes and what those bytes mean. The same eight bits `11001000` are the number 200 as a `u8`, the number -56 as an `i8`, and not a valid character on their own in UTF-8 text.

Most bugs with basic types come from a mismatch between those two things: a value that does not fit its type (overflow), a conversion that quietly changes the meaning of the bits (truncation, sign flips), or a "number" that is not really a number (NaN). Rust's answer is to make every one of those moments explicit in the code. You will not get a conversion you did not write, and when you write one you choose what should happen if it cannot be done exactly.

The lesson walks through integers, overflow, floats, `char` and strings, casts, compound types and inference. This primer gives you the picture that ties them together, then covers the library tools the exercises rely on.

## Mental model

Think of every value as **bits plus a lens**. The bits are stored; the type is the lens you read them through.

```text
bits in memory                         lens (type)    what you see
11001000                               u8             200
11001000                               i8             -56   (two's complement)
00000000 00000000 00000000 01100001    char           'a'   (a char is always 4 bytes)
01100001 11011001 10100011             &str (UTF-8)   "a٣"  ('a' is 1 byte, '٣' is 2)
```

Two rules follow:

1. **Changing the lens is a decision.** `b as i8` keeps the bits and swaps the lens, which is why 200 becomes -56. `i8::try_from(b)` checks first and refuses. `i16::from(b)` widens, which can never lose information, so it cannot fail.
2. **Arithmetic happens inside one lens.** `u8 + u32` has no single lens to work in, so Rust rejects it until you convert one side.

```rust
let b: u8 = 200;
println!("{b:08b}");                  // 11001000
println!("{}", b as i8);              // -56: the same bits, read as signed
println!("{}", size_of::<char>());    // 4
```

▶ Run: `cargo run -p basics-02-types --example p01_same_bits`

For text, keep two lenses in mind. `chars()` reads a string as Unicode scalar values (each 1 to 4 bytes long in UTF-8); `bytes()` reads the raw bytes. Both are correct; they answer different questions.

## Why Rust does it this way

**No implicit numeric conversions.** In C, `u8 + u32` silently promotes, and assigning the result to a `u8` silently truncates. Java widens implicitly too. JavaScript avoids the question by making every number an `f64`, and Python by giving integers unlimited size, both at a cost in speed or precision. Rust picks fixed sizes for speed and asks you to spell out every conversion, so a narrowing that loses data is always visible in the source.

**Overflow is defined, and loud in debug builds.** Signed overflow in C is undefined behaviour: the optimizer may assume it never happens. In Rust, overflow either panics (debug, where `overflow-checks` is on) or wraps in two's complement (release). It is never undefined. When you care about the result, the lesson's `checked_*`, `wrapping_*`, `saturating_*` and `overflowing_*` methods make the policy part of the code, so the program behaves the same in both profiles.

**Floats are honest about NaN.** `f64` follows IEEE 754, where NaN is not equal to itself. Rather than pretend otherwise, Rust gives floats `PartialEq` and `PartialOrd` but not `Eq` and `Ord`, so APIs that need a total order (like `sort`) refuse floats at compile time. You opt in to a total order with `f64::total_cmp`.

**`char` is a Unicode scalar value, strings are UTF-8.** Languages that treat a string as an array of 16-bit units (Java, JavaScript) let you index into the middle of a character. Rust stores text as UTF-8 and makes byte-level and character-level access separate, explicit operations.

## Before the exercises

The exercises in `src/exercises.rs` lean on a few tools that the lesson shows only briefly or not at all.

**Iterator pipelines.** `s.chars()`, `s.bytes()` and `xs.iter()` each return an *iterator*: something that hands out items one at a time. *Adapters* such as `map`, `filter`, `filter_map` and `copied` wrap an iterator in another one and do nothing until asked. A *consumer* such as `sum`, `count` or `collect` pulls every item through. `filter_map` keeps only the `Some` values a closure returns, which is exactly what `char::to_digit(10)` (an `Option<u32>`) needs.

```rust
let s = "a1b2c3";
let digits: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
println!("{digits:?}");                  // [1, 2, 3]
let total: u32 = digits.iter().sum();
println!("{total}");                     // 6

let xs = [3.0, f64::NAN, 1.0];
let clean: Vec<f64> = xs.iter().copied().filter(|x| !x.is_nan()).collect();
println!("{clean:?} {xs:?}");            // [3.0, 1.0] [3.0, NaN, 1.0]
```

▶ Run: `cargo run -p basics-02-types --example p02_iterator_pipeline`

Three details hide in that code:

- `xs.iter()` yields `&f64`, references into the slice. `copied()` turns them into `f64` values, which works because `f64` is `Copy`. The original slice is untouched, which the tests check.
- `filter` hands its closure a *reference* to each item, so `x` above is `&f64`. Calling a method (`x.is_nan()`) dereferences automatically, so you rarely notice.
- `sum` and `collect` can produce many types, so they need a target. It can come from an annotation (`let total: u32`), from the function's return type (as in `digit_sum`), or from a turbofish (`collect::<Vec<f64>>()`). This is the lesson's inference section in action.

**Closures.** `|c| c.to_digit(10)` is a closure: an anonymous function written inline, with parameters between the bars. Lesson 3 covers them properly; for now read it as "a function of `c`".

**Method paths as functions.** Instead of a closure you can pass a function by its path: `filter(u8::is_ascii_digit)` or `sort_by(f64::total_cmp)`. This works only when the function's signature fits what the adapter passes. `filter` passes `&Item`, and `u8::is_ascii_digit` takes `&self`, so it fits. `char::is_numeric` takes `self` by value, so it does not:

```rust
let s = "a1٣";
let a = s.chars().filter(|c| c.is_numeric()).count();     // closure: c is a &char
let b = s.chars().filter(char::is_ascii_digit).count();   // takes &self: fits filter
let c = s.bytes().filter(u8::is_ascii_digit).count();     // the same for bytes
println!("{a} {b} {c}");                                  // 2 1 1
println!("{:x?}", s.as_bytes());                          // [61, 31, d9, a3]
println!("{}", b'7' - b'0');                              // 7
```

▶ Run: `cargo run -p basics-02-types --example p03_method_paths`

```rust
fn main() {
    let digits = "a1".chars().filter(char::is_numeric);   // error[E0631]: type mismatch in function arguments
    let _ = digits;
}
```

▶ Must fail with E0631: [snippets/p04_method_path_takes_self.rs](snippets/p04_method_path_takes_self.rs)

That example also shows why `digit_sum` must not use `is_numeric`: it accepts the Arabic-Indic digit `٣`, and the tests say that character must not count. `to_digit(10)` and `is_ascii_digit` accept only `0` to `9`.

**Byte literals and ASCII arithmetic.** `b'0'` is the `u8` value 48, the ASCII code of the digit zero. Digits are consecutive in ASCII, so `b - b'0'` turns the byte for `'7'` into the number 7. In UTF-8, every byte of a multi-byte character is at least `0x80` (the `d9 a3` above), so a byte in `b'0'..=b'9'` is always a real ASCII digit. That is why the bytes version of the digit sum is correct.

**`Option`, `Result` and `?`.** `Option<T>` is either `Some(value)` or `None`; `Result<T, E>` is either `Ok(value)` or `Err(error)`. Inside a function that returns `Option`, writing `?` after an `Option` means "if this is `None`, return `None` now; otherwise unwrap the value". `Result::ok()` converts a `Result` into an `Option`, dropping the error. Together they make chains of checked steps read like straight-line code:

```rust
fn double_small(s: &str) -> Option<u8> {
    let n: u32 = s.parse().ok()?;        // Result -> Option, then ? returns None early
    let doubled = n.checked_mul(2)?;     // None on overflow
    u8::try_from(doubled).ok()           // None if it does not fit in a u8
}

fn main() {
    println!("{:?}", double_small("100"));   // Some(200)
    println!("{:?}", double_small("200"));   // None
    println!("{:?}", double_small("x"));     // None
}
```

▶ Run: `cargo run -p basics-02-types --example p05_question_mark_option`

`percent` has exactly this shape. Note that `checked_div` returns `None` for a zero divisor instead of panicking, which is what lets the same code work in debug and release.

**`TryFromIntError` and `use`.** `mixed_sum` returns `Result<u8, TryFromIntError>`, the error type of every failed integer `try_from`. It lives in `std::num`, hence `use std::num::TryFromIntError;` at the top of the file. The tests compare results with `assert_eq!(mixed_sum(200, 55), (255, Ok(255)))`, which works because the error type implements `PartialEq` and `Debug`.

**Sorting a copy.** `median` receives `&[f64]`, a shared borrow, so it may not reorder the caller's data. Collecting into a `Vec<f64>` gives you an owned, mutable copy. `v.sort_by(f64::total_cmp)` sorts it with the total order from the lesson's float section; after NaNs are filtered out it agrees with the usual `<`, except that it puts `-0.0` before `0.0`.

**Test helpers.** `d.is_err()` asks whether a `Result` is an `Err`. `assert!(cond, "... {d:?}")` takes an optional message in `format!` syntax, printed when the assertion fails. `&"9".repeat(100)` builds a 100-character `String` and passes it where a `&str` is expected; `&String` converts to `&str` automatically (deref coercion). The lesson's practice section also suggests `cargo test --release`, which runs the same tests with overflow checks off.

## Words to know

- **two's complement**: the encoding of signed integers in which the top bit has negative weight, so `11001000` as `i8` is -56.
- **overflow**: an arithmetic result outside the type's range.
- **widening / narrowing**: converting to a type that can hold every value (lossless), or to one that cannot (may fail or truncate).
- **IEEE 754**: the floating-point standard behind `f32` and `f64`, including infinities and NaN.
- **NaN**: "not a number", the result of operations like `0.0 / 0.0`; unequal to everything, itself included.
- **Unicode scalar value**: a code point that is not a surrogate; exactly what one `char` holds.
- **UTF-8**: the variable-width encoding Rust strings use, 1 to 4 bytes per character.
- **iterator adapter / consumer**: a lazy step that wraps an iterator, versus a call that drives it to the end.
- **`Option` / `Result`**: the standard enums for "maybe a value" and "a value or an error".
- **turbofish**: the `::<T>` syntax that supplies a generic type argument at a call, as in `parse::<u16>()`.

## Common misconceptions

- **"Release builds are just faster."** They also stop checking integer overflow by default, so `+` can wrap where it panicked in debug.
- **"`as` is the normal way to convert numbers."** It never fails and so it silently truncates, wraps, or saturates (float to int). Prefer `From` for widening and `TryFrom` for narrowing.
- **"A `char` is a byte."** A `char` is 4 bytes and holds any Unicode scalar value; in a string it takes 1 to 4 bytes.
- **"`is_numeric` checks for 0 to 9."** It accepts every Unicode numeric character. Use `is_ascii_digit` or `to_digit(10)` for decimal digits.
- **"Floats can't be sorted in Rust."** They can, with `sort_by(f64::total_cmp)`; only `sort`, which needs `Ord`, is refused.
- **"`x == f64::NAN` checks for NaN."** It is always false. Use `x.is_nan()`.
- **"Iterators do work when you call `map` or `filter`."** Adapters are lazy; nothing runs until a consumer such as `sum` or `collect` pulls the items.

## Where to go next

- [The Book, 3.2: Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [The Book, 13.2: Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [The Reference: Operator expressions (including `as` casts)](https://doc.rust-lang.org/reference/expressions/operator-expr.html)
- [std::primitive::f64](https://doc.rust-lang.org/std/primitive.f64.html)
