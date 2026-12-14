# Primer: Newtype

*This primer explains the idea behind newtypes (giving a value a new identity without changing its representation), how to picture the module as the wall that protects an invariant, and the conversion, formatting and trait-impl idioms the exercises use. The lesson follows.*

## The big picture

A `f64` can be a temperature, a distance, a price or a probability. A `u64` can be a user ID or an order ID. A `String` can be an email address, a URL slug or arbitrary text. The compiler cannot tell these apart, so it cannot stop you from passing a distance where a price was expected, or unchecked text where a validated slug was expected.

A newtype gives the value a name the compiler checks: `struct Celsius(f64)`. Rust's type system is **nominal**: two structs with identical contents are still different types, and nothing converts between them unless you write the conversion. So a one-field struct costs nothing at run time (the lesson's first section shows the sizes) and buys you three things:

1. **Identity.** `Celsius` and `Fahrenheit` cannot be mixed by accident.
2. **Invariants.** If the field is private, every `Slug` that exists went through your validation. Code that receives a `Slug` never checks again.
3. **A place for impls.** You can implement any trait for your own type, including foreign traits on wrapped foreign types (the lesson's section "Getting around the orphan rule").

## Mental model

Picture a newtype as a **costume with a guarded door**. Underneath it is exactly the inner value, byte for byte. From the outside it has no methods, no traits and no conversions except the ones you add, and the only way in is through the door you build:

```text
                 outside `mod slug`                      inside `mod slug`
                                                  +-------------------------------+
  "newtype-deep-dive" --parse() / try_from()----> |  check length, chars, dashes  |
                                                  |  then Slug(s.to_owned())      |
                                                  +---------------+---------------+
                                                                  |
  &str  <---- as_ref() / borrow() / Display  -------------- Slug(String)
            (read-only windows; no Deref, no pub field, no &mut String)
```

The wall around the value is the **module**, not the type. In Rust, privacy is decided per module: a private field is visible to every item in the module that defines the struct (and its child modules), and to nothing outside it. Outside, even the tuple-struct constructor `Slug(...)` is off limits once any field is private:

```rust
mod slug {
    pub struct Slug(String); // the type is public, the field is not

    impl Slug {
        pub fn parse(s: &str) -> Option<Slug> {
            let ok = !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            ok.then(|| Slug(s.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

fn main() {
    let forged = slug::Slug(String::from("NOT A SLUG")); // outside the module
    println!("{}", forged.as_str());
}
```

▶ Must fail with E0603: [snippets/p01_private_constructor_outside_module.rs](snippets/p01_private_constructor_outside_module.rs)

rustc says "tuple struct constructor `Slug` is private" and adds "a constructor is private if any of the fields is private". Inside the module, by contrast, any function can skip the checks, method or not:

```rust
mod slug {
    pub struct Slug(String);

    impl Slug {
        pub fn parse(s: &str) -> Option<Slug> {
            let ok = !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            ok.then(|| Slug(s.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    // Not a method, not an impl: just another item in the same module.
    // It can still build a Slug without checking anything.
    pub fn unchecked_for_tests(s: &str) -> Slug {
        Slug(s.to_owned())
    }
}

fn main() {
    println!("{:?}", slug::Slug::parse("hello-world").map(|s| s.as_str().len())); // Some(11)
    println!("{}", slug::Slug::parse("Hello").is_none()); // true
    println!("{}", slug::unchecked_for_tests("Hello").as_str()); // Hello
}
```

▶ Run: `cargo run -p patterns-01-newtype --example p02_module_is_the_boundary`

So the rule for an invariant-carrying newtype is: keep its module small, and audit every function in it. That is why each exercise in `src/exercises.rs` sits in its own module.

## Why Rust does it this way

Other languages offer pieces of this:

- **C's `typedef`** and **Rust's own `type` alias** create a new name for the same type; the compiler still accepts one where the other is expected (the lesson's section "Type alias or newtype?").
- **Go's defined types** (`type Celsius float64`) are distinct types with explicit conversions, close to a newtype, but the conversion `Celsius(x)` is available to any package that can name the type, so they cannot protect an invariant the way a private field can.
- **Java** wrapper classes give identity and encapsulation, but each wrapper is a heap object behind a reference, so wrapping every ID or measurement has a real cost.
- **TypeScript** is structurally typed, so people fake nominal types with "branded" intersections. **Python**'s `typing.NewType` exists only for the type checker and does nothing at run time.
- **Haskell's `newtype`**, where the name comes from, is the closest match: zero cost and a distinct type.

Rust gets both halves at once: the wrapper is erased at compile time (same size, same machine code), and module privacy plus explicit trait impls give it a real API boundary. The price is boilerplate: every trait and every conversion you want must be derived or written. The lesson's section "Boilerplate and delegation" is about paying that price selectively, and "The Deref temptation" about not paying it the wrong way.

## Before the exercises

**One validator, several doors (exercise 2).** `FromStr` powers `s.parse::<Slug>()`; `TryFrom<&str>` powers `Slug::try_from(s)` and `s.try_into()` (both traits are in the 2021 and 2024 preludes). Implement the check once and delegate. The header `impl TryFrom<&str> for Slug` uses lifetime elision in an impl header: it means `impl<'a> TryFrom<&'a str> for Slug`, so it works for a borrowed string of any lifetime.

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Even(u32);

impl FromStr for Even {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let n: u32 = s.parse().map_err(|_| format!("not a number: {s:?}"))?;
        if n % 2 == 0 { Ok(Even(n)) } else { Err(format!("{n} is odd")) }
    }
}

// `&str` in an impl header has an elided lifetime: impl<'a> TryFrom<&'a str>.
impl TryFrom<&str> for Even {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        s.parse() // delegate: one validator, several entry points
    }
}

fn main() {
    println!("{:?}", "42".parse::<Even>()); // Ok(Even(42))
    println!("{:?}", Even::try_from("7")); // Err("7 is odd")
    let e: Result<Even, _> = "x".try_into();
    println!("{e:?}"); // Err("not a number: \"x\"")
}
```

▶ Run: `cargo run -p patterns-01-newtype --example p03_three_doors_one_check`

For the checks themselves, `str::len` counts bytes (so `"café"` is 5), `chars().find(...)` returns the first offending `char`, and `char::is_ascii_lowercase` and `is_ascii_digit` reject non-ASCII letters such as `é`.

**`Display` that respects the caller's flags (exercise 2).** `f.write_str(&self.0)` writes the text and ignores width and alignment. Forwarding the formatter to the inner value's `Display` honours them. The tests only use plain `{}`, so either passes, but the difference shows up the first time someone prints a table:

```rust
use std::fmt;

struct Raw(String);
struct Delegating(String);

impl fmt::Display for Raw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0) // writes the bytes, ignores width and alignment
    }
}

impl fmt::Display for Delegating {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f) // passes the formatter, flags included, to str
    }
}

fn main() {
    println!("[{:>6}]", Raw("ab".into())); // [ab]
    println!("[{:>6}]", Delegating("ab".into())); // [    ab]
}
```

▶ Run: `cargo run -p patterns-01-newtype --example p05_display_padding`

**Looking up a `HashMap<Slug, _>` with a `&str` (exercise 2).** `HashMap::get` is generic: `fn get<Q: ?Sized>(&self, k: &Q) where K: Borrow<Q>, Q: Hash + Eq`. With `impl Borrow<str> for Slug`, `Q` can be `str`, so `views.get("newtype-deep-dive")` works without building a `Slug`. The contract that makes this sound (equal hashes and equality for the owned and borrowed forms) is in the lesson's section "The Borrow contract".

**Comparing float newtypes (exercise 1).** Derived `PartialEq` and `PartialOrd` on a one-field struct compare the field, so `t <= Celsius(0.0)` reads naturally. `f64` has no `Eq` or `Ord` because of `NaN`, which is why `Celsius` derives only the partial traits. Conversions through `* 9.0 / 5.0` round, which is why the tests compare round trips with a tolerance:

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);

fn main() {
    let f = 20.1_f64 * 9.0 / 5.0 + 32.0;
    let back = (f - 32.0) * 5.0 / 9.0;
    println!("{f} {back}"); // 68.18 20.100000000000005
    println!("{}", back == 20.1); // false: a round trip is not exact
    println!("{}", (back - 20.1).abs() < 1e-9); // true: compare with a tolerance

    // Derived PartialOrd compares the field, so newtypes compare like their contents.
    println!("{}", Celsius(-0.1) <= Celsius(0.0)); // true
    println!("{:?}", Celsius(f64::NAN).partial_cmp(&Celsius(0.0))); // None
}
```

▶ Run: `cargo run -p patterns-01-newtype --example p04_float_newtype_compare`

**Trait impls with no bounds (exercise 3).** The impl headers are written for you as `impl<T> Clone for Id<T>`, without `T: Clone`, which is the whole point (the lesson's section "The derive pitfall"). Two bodies have a canonical form that Clippy checks for: when a type is `Copy`, `clone` should be `*self` (`clippy::non_canonical_clone_impl`), and when it is `Ord`, `partial_cmp` should be `Some(self.cmp(other))` (`clippy::non_canonical_partial_ord_impl`), so the two orderings can never disagree. The stub file allows both lints only because its `todo!()` bodies would trip them.

**Compile-time assertions in the tests (exercise 3).** `fn assert_send_sync<S: Send + Sync>() {}` has an empty body; calling `assert_send_sync::<Id<Book>>()` does nothing at run time, but the call only compiles if the bound holds. It is the standard way to test an auto-trait property. The test also moves an `Id<Book>` into `std::thread::spawn`, which requires `Send + 'static`; `Book` holds an `Rc`, so this compiles only because the marker is `PhantomData<fn() -> T>` (the lesson's table in "Which PhantomData?").

**Giving the input back, and infallible accessors (exercise 4).** `TryFrom<Vec<T>>` uses `type Error = Vec<T>`: on failure the caller gets their vector back instead of losing it, a common pattern for conversions that consume their input. Because the invariant guarantees one element, `first`, `last` and `max` return `&T`, not `Option<&T>`. Inside, `self.0[0]` or `.expect("invariant: non-empty")` is fine: the panic can only fire if the module itself broke the invariant, and the message says so. Clippy's `len_without_is_empty` lint is allowed because an `is_empty` that always returns `false` would be noise.

**`IntoIterator` for the value and for a reference (exercise 4).** A `for` loop calls `IntoIterator::into_iter` on whatever follows `in`, and it never goes through `Deref`. Implementing it for `NonEmptyVec<T>` (yielding `T`) makes `for x in w` work; implementing it for `&'a NonEmptyVec<T>` (yielding `&'a T`) makes `for x in &w` work. Both just forward to the inner `Vec`. Returning `std::slice::Iter<'_, T>` from `iter()` names the concrete iterator type, which is what the second impl's `IntoIter` needs.

**`compile_fail` doctests.** The doc comments on `Slug` and `NonEmptyVec` contain code blocks marked `compile_fail,E0603` and `compile_fail,E0599`. `cargo test` runs them as doctests, and they pass only if the code fails to compile. They pin down what must stay impossible: forging a `Slug` and calling `clear` on a `NonEmptyVec`.

## Words to know

- **newtype**: a struct with one field, used to give an existing type a new identity.
- **nominal typing**: types are distinguished by name, not by structure.
- **invariant**: a property every value of a type satisfies, such as "non-empty" or "only `a-z`, `0-9` and `-`".
- **smart constructor**: the one function (`parse`, `try_from`, `new`) allowed to create values, which checks the invariant.
- **privacy boundary**: the module; private items are visible inside it and its children only.
- **delegation**: implementing a trait or method on the wrapper by forwarding to the inner value.
- **orphan rule**: a trait impl is allowed only if the trait or the type is defined in your crate.
- **`PhantomData`**: a zero-sized marker that makes the compiler treat a type as if it used `T`.
- **auto trait**: a trait such as `Send` or `Sync` that the compiler implements automatically based on a type's fields.
- **doctest**: a code block in a doc comment that `cargo test` compiles (and usually runs).

## Common misconceptions

- **"A private field protects the invariant from other code in my module."** Privacy is per module, not per type or per `impl`. Every function in the module is trusted.
- **"`type UserId = u64;` is a newtype."** It is an alias; a `u64` and a `UserId` are interchangeable.
- **"A newtype has some runtime cost."** It has the same size and, after optimization, the same code. Layout is still unspecified without `#[repr(transparent)]`, which matters only for `unsafe` casts and FFI.
- **"Implementing `Deref` is the easy way to get the inner methods."** It also exposes every `&self` method, and `DerefMut` every `&mut self` method, including ones that break your invariant (the lesson's section "The Deref temptation").
- **"`#[derive(Clone)]` on `Id<T>` only needs `u64: Clone`."** `derive` adds a bound on every type parameter, so it needs `T: Clone` too.
- **"`TryFrom` and `FromStr` are redundant."** They serve different call sites (`parse` versus `try_from` and `try_into`); implement one in terms of the other.

## Where to go next

- [The Book: Using the newtype pattern to implement external traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
- [The Rust Reference: Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
- [std::str::FromStr](https://doc.rust-lang.org/std/str/trait.FromStr.html)
- [std::borrow::Borrow](https://doc.rust-lang.org/std/borrow/trait.Borrow.html)
- [std::marker::PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
