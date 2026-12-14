# Primer: Option, Result and error handling

*This primer gives you a picture of how values flow through `Option` and `Result`, the reasons Rust treats errors as ordinary return values, and the iterator, closure, trait and parsing details the exercises lean on without the lesson teaching them. The lesson itself follows.*

## The big picture

Every program has to deal with two kinds of "it did not work out": a value that might be missing (a user who is not found, a list with no first element) and an operation that might fail (a string that is not a number, a file that cannot be read). Most languages handle the first with `null` and the second with exceptions. Both are invisible in the function's signature, so you learn about them when something crashes.

Rust puts both into the type system. A function that might not have an answer returns `Option<T>`; a function that might fail returns `Result<T, E>`, and `E` says *how* it can fail. These are ordinary enums, the kind you built in lesson 7, so everything you know about `match` applies. On top of them sit a few dozen helper methods and one operator, `?`, which together make the explicit version almost as short as the hidden one.

A third mechanism, `panic!`, is for bugs: situations the program was not designed to handle at all. The lesson section "panic! vs Result, unwrap/expect, and the ecosystem" draws the line.

## Mental model

Picture a function that returns `Result` as a railway with two tracks. Values start on the `Ok` track. Each step either keeps the value on the `Ok` track or switches it to the `Err` track, and once a value is on the `Err` track the remaining `Ok` steps are skipped:

```text
          parse          check range        build
 Ok  ──●────────●──────────●─────────────────●──────▶ Ok(value)
        \        \          \
         \        \          \  ? (on Err, leave now)
 Err  ────●────────●──────────●───────────────────────▶ Err(error)
```

The helper methods are named after which track they touch:

- `map`, `and_then`, `filter` work on the success track (`Some` / `Ok`) and pass the other one through untouched.
- `map_err`, `or_else`, `unwrap_or` work on the failure track (`None` / `Err`).
- `ok_or` and `ok_or_else` turn an `Option` into a `Result` by saying which error `None` should become.
- `?` is the switch at the end of each step: on the success track it unwraps the value and carries on; on the failure track it returns from the whole function, converting the error with `From` on the way out.

`Option` is the same railway, except the failure track carries no information: it is just `None`.

## Why Rust does it this way

- **C** reports errors through return codes and `errno`. Nothing forces the caller to check, and the success value and the error code often share one integer.
- **Java and Python** throw exceptions. Any call might throw, the signature (outside Java's checked exceptions) does not say so, and control can jump out of the middle of a function without any visible sign.
- **Go** returns `(value, err)` pairs and asks you to write `if err != nil`. That is explicit, like Rust, but the value and the error are both always present, so nothing stops you from using the value when `err` is set.
- **Rust** returns *either* a value *or* an error, never both, and the compiler warns if you ignore a `Result` (it is marked `#[must_use]`). `?` keeps the explicitness of Go while cutting the boilerplate to one character, and every place where control can leave early is marked by a visible `?`.

The cost: error types appear in signatures, and you sometimes write conversions (`map_err`, `From` impls) to make different errors fit together. Libraries such as `thiserror` and `anyhow`, which the lesson mentions, exist to make that cheaper. There is no run-time cost compared with return codes: `Result` is a plain value and `?` is a `match`.

## Before the exercises

The exercises use several things that the lesson only uses in passing. Here they are, roughly in exercise order.

**Pulling from an iterator by hand.** `str::split_whitespace` does not return a `Vec`; it returns an **iterator**, a value that produces the next item each time you call `.next()`. `next()` returns `Option<Item>`: `Some(item)` while there are items, `None` at the end. That makes it a natural partner for `?` in a function that returns `Option`, which is exactly how the reference solution to exercise 1 counts "exactly three words" without building a vector. The iterator has to be `mut`, because `next` advances it.

```rust
let mut words = "  a   b\tc  ".split_whitespace();
println!("{:?}", words.next()); // Some("a")
println!("{:?}", words.next()); // Some("b")
println!("{:?}", words.next()); // Some("c")
println!("{:?}", words.next()); // None
println!("{:?}", words.next()); // None again
```

▶ Run: `cargo run -p basics-08-errors --example p01_iterator_next`

**Closures.** `` ok_or_else(|| format!("no `=` in {line:?}")) `` and `map_err(|e| format!("bad value for {key}: {e}"))` take **closures**: small anonymous functions written `|params| body`. A closure can use variables from the surrounding function (`line`, `key`), which is why it can build a message that names the key. `ok_or_else` only calls its closure when the value is `None`, so the `format!` costs nothing on the happy path; `ok_or(value)` builds its argument every time. In exercise 4, `|(i, l)| ...` destructures the `(index, line)` tuple right in the parameter list, the same way a `let` pattern would.

**Parsing integers, and their error messages.** `str::parse::<i32>()` returns `Result<i32, ParseIntError>`, and `u8::from_str_radix(s, 16)` does the same for a given base. The tests compare against the exact text of the error, so it helps to know what the standard library prints:

```rust
println!("{:?}", "-7".parse::<i32>());          // Ok(-7)
println!("{:?}", " 5".parse::<i32>().is_err()); // true: parse does not trim
let e = "x1".parse::<i32>().unwrap_err();
println!("{e}");                                // invalid digit found in string
println!("{e:?}");                              // ParseIntError { kind: InvalidDigit }
println!("{}", "".parse::<i32>().unwrap_err()); // cannot parse integer from empty string
println!("{}", "99999999999".parse::<i32>().unwrap_err()); // number too large to fit in target type
println!("{:?}", u8::from_str_radix("fF", 16)); // Ok(255)
```

▶ Run: `cargo run -p basics-08-errors --example p02_parse_int_errors`

Three things follow. Whitespace makes parsing fail, so trim first (exercises 2 and 4 say so). Hex digits are accepted in either case, which is why the test `"#FFffFF"` must parse. And `{e}` (Display) is the human message while `{e:?}` (Debug) shows the structure; the exercise 4 test expects `line 2: invalid digit found in string`, which is Display.

**`unwrap_err` and `matches!` in the tests.** `unwrap_err()` is the mirror of `unwrap()`: it returns the error from an `Err` and panics on `Ok`. The tests use it to get at the message. `matches!(value, pattern)` from lesson 7 is how they check the variant without caring what is inside `BadHex(_)`, and without needing `PartialEq` on `ColorError`, which the given type does not derive.

**`to_string()` comes from `Display`.** Every type that implements `Display` gets a `to_string()` method for free, through a blanket implementation of the `ToString` trait. The tests call `wrong.to_string()` on your `ColorError` and `sum_lines(...).unwrap_err().to_string()` on a `Box<dyn Error>`, so whatever your `fmt` writes is what they see. Inside `fmt`, `write!(f, "...", args)` works like `format!` but writes into the formatter and returns `fmt::Result`, which is why it can be the last expression of the method.

**Trait objects: `dyn Error`.** `dyn Error` means "some type that implements `Error`, decided at run time". Such a value has no fixed size, so it always sits behind a pointer: `Box<dyn Error>` owns one, `&dyn Error` borrows one. Lesson 10 introduces traits, and the advanced part of the course covers trait objects. For now, three facts are enough:

- In `Option<&(dyn Error + 'static)>`, the parentheses are required: `+ 'static` belongs to the object type, and without them rustc stops with "ambiguous `+` in a type". `'static` means the error owns its data (it borrows nothing short-lived), which a `ParseIntError` does.
- Returning `Some(e)` where `e: &ParseIntError` just works: the compiler converts a reference to a concrete error into a reference to `dyn Error` automatically.
- `?` turns a `String` into a `Box<dyn Error>` through a standard `From` impl, which is how exercise 4 can collect into `Result<Vec<i64>, String>` and still return `Box<dyn Error>`.

**Trait methods need the trait in scope.** `source()` is a method of the `Error` trait, not of your type. You can only call it where the trait is imported, which is why `tests/exercises.rs` starts with `use std::error::Error;`. Without the import:

```rust
#[derive(Debug)]
struct Oops;

impl std::fmt::Display for Oops {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "oops")
    }
}

impl std::error::Error for Oops {}

fn main() {
    let e = Oops;
    println!("{}", e.source().is_none()); // error[E0599]: no method named `source` found
}
```

▶ Must fail with E0599: [snippets/p03_error_trait_not_in_scope.rs](snippets/p03_error_trait_not_in_scope.rs)

The compiler's help line says the trait "is implemented but not in scope" and suggests `use std::error::Error;`.

**Numbering lines.** `str::lines()` yields each line without its line ending (it handles both `\n` and `\r\n`, and a final newline does not produce an extra empty line). `.enumerate()` pairs each item with its index, starting at **0**, so the human line number is `i + 1`. Calling `enumerate` *before* `filter` keeps the original numbers even when blank lines are skipped.

```rust
let text = "1\n\n x \n";
for (i, line) in text.lines().enumerate() {
    println!("line {}: {:?}", i + 1, line.trim()); // line 1: "1", line 2: "", line 3: "x"
}
```

▶ Run: `cargo run -p basics-08-errors --example p04_lines_enumerate`

**Bytes versus characters.** In exercise 3, `str::len()` counts bytes and `chars().count()` counts characters. `"ééé"` is 6 bytes but 3 characters, and slicing it at byte 2 would panic. That is why the solution checks `is_ascii()` before slicing, and why `WrongLength` holds the character count (lesson 6, section "Slices, deref coercion and auto-ref in method calls", has the byte-offset rule).

## Words to know

- **`Option<T>`**: `Some(T)` or `None`; the type of a value that may be absent.
- **`Result<T, E>`**: `Ok(T)` or `Err(E)`; the type of an operation that may fail.
- **combinator**: a method like `map`, `and_then` or `map_err` that transforms an `Option` or `Result` without a `match`.
- **`?` operator**: unwraps a success value or returns early with the failure, converting the error with `From`.
- **error type**: the `E` in `Result<T, E>`; ideally an enum that implements `Debug`, `Display` and `Error`.
- **source**: the lower-level error that caused this one, exposed through `Error::source`.
- **trait object** (`dyn Trait`): a value of some type that implements the trait, chosen at run time, used behind a pointer.
- **iterator**: a value that produces items one at a time through `next()`, which returns `Option`.
- **closure**: an anonymous function, `|args| body`, that can use variables from where it is written.
- **panic**: an unrecoverable failure that unwinds the thread; for bugs, not for expected errors.

## Common misconceptions

- **"`?` is like `try`/`catch`."** It is closer to an early `return`. Nothing is caught; the caller gets a normal `Err` value and decides what to do.
- **"`?` works on any `Result` in any function."** The function must itself return a compatible type: `Result` for `Result`, `Option` for `Option`. Mixing them needs `ok_or` or `.ok()`, as the lesson's "Mixing the two: convert explicitly" shows.
- **"`unwrap` is always wrong."** It is a statement that failure here is a bug. In tests, examples and truly impossible cases it is fine; `expect("why")` documents the reason.
- **"`Box<dyn Error>` is the error type to use everywhere."** It is convenient for applications and `main`, but callers cannot `match` on it. Libraries usually return a specific enum like `ColorError`.
- **"`Option` costs an extra word."** For references, `Box` and the `NonZero` integers it does not: `None` uses the value that the inner type can never hold.
- **"Error messages should include their cause."** By convention a `Display` message describes only its own level; the cause is reached through `source()`. That is why `BadHex` prints "invalid hex digit" and leaves "invalid digit found in string" to its source.

## Where to go next

- [The Book: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [std: `Option`](https://doc.rust-lang.org/std/option/enum.Option.html)
- [std: `Result`](https://doc.rust-lang.org/std/result/enum.Result.html)
- [std: the `Error` trait](https://doc.rust-lang.org/std/error/trait.Error.html)
- [The Book: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
