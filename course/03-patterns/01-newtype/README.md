*Rust Design Patterns · Deep dive 1 of 10*

# Newtype

A newtype is a struct with exactly one field, used to give an existing type a new identity. It costs nothing at runtime, yet it is the foundation for half the patterns in this tutorial: unit safety, distinct IDs, validated values, trait impls the orphan rule would otherwise forbid, and the phantom-typed tricks that typestate builds on. This page goes from the layout guarantees up to the API design questions (which traits to delegate, why `Deref` is usually wrong, how `derive` bites generic IDs). Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is a Cargo package, `patterns-01-newtype`, in this directory:

- `examples/`: every code block that compiles is a runnable example, named after its section (`s04_email_parse.rs`). Run one with `cargo run -p patterns-01-newtype --example <name>`. Examples with deterministic output carry an `// expect-stdout:` block that the checker compares with the real output.
- `snippets/`: every block that is meant to fail to compile (or to warn) is a standalone file whose header names the error code rustc must report. Try one with `rustc --edition 2024 snippets/<name>.rs`.
- `src/exercises.rs`: the four exercises of section 9, with `todo!()` bodies. Run `cargo test -p patterns-01-newtype`; reference solutions are in `src/solutions.rs` (`cargo test -p patterns-01-newtype --features solutions`).
- `cargo xtask check course/03-patterns/01-newtype` (from the repository root) checks all of the above.

Each code block is followed by a ▶ line naming the file behind it. For quizzes, that line sits inside the answer so it does not give the answer away.

**Sections:** [1 · What it is](#s1) · [2 · Type safety](#s2) · [3 · Orphan rule](#s3) · [4 · Invariants](#s4) · [5 · Delegation](#s5) · [6 · The Deref trap](#s6) · [7 · Phantom IDs](#s7) · [8 · In std](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## What a newtype is, and what it costs

The name comes from Haskell's `newtype` keyword. In Rust there is no keyword: a newtype is just a tuple struct with a single field. The wrapper is a brand-new nominal type. It shares the representation of the inner type and nothing else: no methods, no trait impls, no implicit conversions in either direction.

```rust
use std::mem::size_of;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

fn main() {
    let d = Meters(42.5);
    let Meters(raw) = d; // destructuring works like any tuple struct
    println!("{} {}", d.0, raw); // 42.5 42.5
    println!("{} {}", size_of::<Meters>(), size_of::<f64>()); // 8 8
    println!("{}", size_of::<Option<Meters>>() == size_of::<Option<f64>>()); // true
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s01_meters_zero_cost`

"Zero cost" here is concrete: same size, same alignment, and after optimisation the same machine code as working on a bare `f64`. The field access `d.0` and the constructor `Meters(x)` compile to nothing. The cost of a newtype is paid entirely in source code (conversions, trait impls), never at runtime.

A struct with one named field (`struct Meters { value: f64 }`) is also a newtype. The tuple form is the convention because the field rarely deserves a name. Zero-sized fields such as `PhantomData` can ride along without changing anything (section 7).

### What is not guaranteed: layout and ABI

Size equality is what you observe, not what the language promises. A plain struct uses the default `repr(Rust)`, whose layout is unspecified. In practice a one-field struct is laid out like its field, but you may not rely on that for `unsafe` casts, and it says nothing about the calling convention. When the wrapper crosses an FFI boundary, rustc's `improper_ctypes` lint tells you so:

```rust
#![allow(dead_code)]
use std::ffi::{c_char, CStr};

/// A borrowed pointer to a NUL-terminated C string.
struct CPtr(*const c_char);

unsafe extern "C" {
    fn strlen(s: CPtr) -> usize;
}

fn main() {
    let s: &CStr = c"newtype";
    let n = unsafe { strlen(CPtr(s.as_ptr())) };
    println!("{n}");
}
```

▶ Compiles with a warning: [snippets/s01_ffi_without_repr_warns.rs](snippets/s01_ffi_without_repr_warns.rs)

```text
warning: `extern` block uses type `CPtr`, which is not FFI-safe
 --> src/main.rs:8:18
  |
8 |     fn strlen(s: CPtr) -> usize;
  |                  ^^^^ not FFI-safe
  |
  = help: consider adding a `#[repr(C)]` or `#[repr(transparent)]` attribute to this struct
  = note: this struct has unspecified layout
```

`#[repr(transparent)]` is the fix. It guarantees that the struct has the same layout *and ABI* as its single non-zero-sized field, so the wrapper is passed in exactly the register or stack slot the inner type would use. `repr(C)` would fix the layout but not necessarily the ABI: on some targets a struct containing one `f64` is passed differently from a bare `f64`.

```rust
#![allow(dead_code)]
use std::ffi::{c_char, CStr};

#[repr(transparent)]
struct CPtr(*const c_char);

unsafe extern "C" {
    fn strlen(s: CPtr) -> usize;
}

fn main() {
    let s: &CStr = c"newtype";
    let n = unsafe { strlen(CPtr(s.as_ptr())) };
    println!("{n}"); // 7
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s01_ffi_repr_transparent`

The other place `repr(transparent)` matters is reinterpreting memory without copying. With the attribute, `[Meters]` and `[f64]` have identical layout, so a slice can be viewed as the other type with a pointer cast:

```rust
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
struct Meters(f64);

fn as_raw(xs: &[Meters]) -> &[f64] {
    // SAFETY: Meters is repr(transparent) over f64, so [Meters] and [f64]
    // have the same layout. Length and lifetime are carried over unchanged.
    unsafe { std::slice::from_raw_parts(xs.as_ptr().cast::<f64>(), xs.len()) }
}

fn main() {
    let legs = [Meters(1.5), Meters(2.0), Meters(0.5)];
    let raw = as_raw(&legs);
    println!("{raw:?}"); // [1.5, 2.0, 0.5]
    println!("{}", raw.iter().sum::<f64>()); // 4
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s01_slice_cast_transparent`

> Going the other way (`&[f64]` to `&[Meters]`) is equally sound for layout, but it skips any constructor. Only do it for newtypes that have no invariant. The `bytemuck` crate packages this pattern safely as its `TransparentWrapper` trait. Also note that `repr(transparent)` becomes part of your public contract: downstream unsafe code may rely on it, so removing it later is a breaking change.

**Quiz:** What does this print?

```rust
#![allow(dead_code)]
use std::marker::PhantomData;
use std::mem::size_of;

struct UserId(u64);
struct Tagged<T>(u64, PhantomData<T>);

fn main() {
    println!(
        "{} {} {}",
        size_of::<UserId>(),
        size_of::<Tagged<String>>(),
        size_of::<Option<UserId>>()
    );
}
```

- **A.** 8 32 8
- **B.** 8 8 16
- **C.** 8 8 8

<details>
<summary>Answer</summary>

**B.** 8 8 16

Right. `PhantomData<String>` is zero-sized no matter what `String` is, and `Option<UserId>` needs a separate tag because every `u64` bit pattern is a valid `UserId`: there is no niche to hide `None` in. Section 8 shows how `NonZero` gives you one.

▶ Run: `cargo run -p patterns-01-newtype --example s01_quiz_sizes_phantom_option`

</details>

**Quiz:** You store IDs as `Vec<UserId>` where `struct UserId(u64)`, and a hot path wants to pass them to a function taking `&[u64]` without copying. Which design is right?

- **A.** Nothing extra: a one-field struct is guaranteed to have its field's layout, so cast the pointer.
- **B.** Add `#[repr(transparent)]` to `UserId`, then do the cast inside a small, documented unsafe function.
- **C.** Implement `Deref<Target = u64>` for `UserId`; deref coercion turns `&[UserId]` into `&[u64]`.

<details>
<summary>Answer</summary>

**B.** Add `#[repr(transparent)]` to `UserId`, then do the cast inside a small, documented unsafe function.

Right. The default representation is unspecified, so the cast is only sound once `repr(transparent)` pins the layout. Deref coercion never applies element-wise inside a slice.

</details>

<a id="s2"></a>

## Type safety: units, IDs and argument mix-ups

The most common reason to write a newtype is to make the compiler track something that a primitive cannot: which unit a number is in, which table an integer indexes, which of two strings is the password. In September 1999 NASA lost the Mars Climate Orbiter because ground software from one team produced thruster impulse in pound-force seconds while the navigation software of another team read the numbers as newton-seconds. Both sides were "just `f64`". With newtypes, that bug is a type error.

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

fn set_altitude(target: Meters) -> String {
    format!("climbing to {:.1} m", target.0)
}

fn main() {
    let cruise = Feet(35_000.0);
    // The conversion is explicit and lives in exactly one place.
    println!("{}", set_altitude(cruise.into())); // climbing to 10668.0 m
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s02_feet_into_meters`

Forget the conversion and the program does not build:

```rust
#[derive(Debug, Clone, Copy)]
struct Meters(f64);
#[derive(Debug, Clone, Copy)]
struct Feet(f64);

fn set_altitude(target: Meters) -> String {
    format!("climbing to {:.1} m", target.0)
}

fn main() {
    let cruise = Feet(35_000.0);
    println!("{}", set_altitude(cruise));
}
```

▶ Must fail with E0308: [snippets/s02_forgot_conversion.rs](snippets/s02_forgot_conversion.rs)

```text
error[E0308]: mismatched types
  --> src/main.rs:12:33
   |
12 |     println!("{}", set_altitude(cruise));
   |                    ------------ ^^^^^^ expected `Meters`, found `Feet`
   |                    |
   |                    arguments to this function are incorrect
```

### Distinct IDs

Database keys are the second classic. A function taking `(u64, u64)` invites callers to swap them, and tests often miss it because small test IDs collide. Two newtypes make the swap a compile error, and rustc even suggests the fix:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct UserId(u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct OrderId(u64);

fn cancel_order(user: UserId, order: OrderId) {
    println!("{user:?} cancels {order:?}");
}

fn main() {
    let user = UserId(7);
    let order = OrderId(1001);
    cancel_order(order, user);
}
```

▶ Must fail with E0308: [snippets/s02_swapped_ids.rs](snippets/s02_swapped_ids.rs)

```text
error[E0308]: arguments to this function are incorrect
  --> src/main.rs:13:5
   |
13 |     cancel_order(order, user);
   |     ^^^^^^^^^^^^ -----  ---- expected `OrderId`, found `UserId`
   |                  |
   |                  expected `UserId`, found `OrderId`
   |
help: swap these arguments
   |
13 -     cancel_order(order, user);
13 +     cancel_order(user, order);
```

Notice what the newtypes do *not* give you: arithmetic. Nobody should add two `UserId`s, and since the wrapper has no `Add` impl, nobody can. A newtype starts with the empty API and you add back exactly the operations that make sense for the concept (section 5). That is the real design benefit; the mix-up protection is the visible part.

**Quiz:** This version uses type aliases instead of newtypes. What happens?

```rust
type UserId = u64;
type OrderId = u64;

fn describe(user: UserId, order: OrderId) -> String {
    format!("user {user} cancels order {order}")
}

fn main() {
    let user: UserId = 7;
    let order: OrderId = 1001;
    println!("{}", describe(order, user));
}
```

- **A.** Compile error E0308: expected `UserId`, found `OrderId`
- **B.** It compiles and prints `user 1001 cancels order 7`
- **C.** It compiles and prints `user 7 cancels order 1001`

<details>
<summary>Answer</summary>

**B.** It compiles and prints `user 1001 cancels order 7`

Right. A `type` alias is only another name for the same type. `UserId` and `OrderId` are both `u64`, so the swapped call is fine as far as the compiler is concerned, and the bug ships.

▶ Run: `cargo run -p patterns-01-newtype --example s02_quiz_type_alias_swap`

</details>

**Quiz:** Given `fn transfer(from: AccountId, to: AccountId, amount: Cents)` where both are newtypes over `u64`, which mistake can a caller still make without a compile error?

- **A.** Passing an amount where an account is expected
- **B.** Swapping `from` and `to`
- **C.** Passing a raw `u64` as the amount

<details>
<summary>Answer</summary>

**B.** Swapping `from` and `to`

Right. Newtypes distinguish concepts, not roles. Two parameters of the same type can still be swapped. Fixes: take a struct with named fields (`Transfer { from, to, amount }`), use a builder (next page), or introduce role types such as `Source(AccountId)` when the roles really are different.

</details>

<a id="s3"></a>

## Getting around the orphan rule

Coherence requires that for any trait and type there is at most one impl in the whole crate graph. The orphan rule enforces it locally: you may implement a trait only if the trait or the type (roughly) is defined in your crate. So you cannot implement `Display` for `Vec<String>`: both belong to std.

```rust
use std::fmt;

impl fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.join(", "))
    }
}
```

▶ Must fail with E0117: [snippets/s03_orphan_display_for_vec.rs](snippets/s03_orphan_display_for_vec.rs)

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> src/lib.rs:3:1
  |
3 | impl fmt::Display for Vec<String> {
  | ^^^^^^^^^^^^^^^^^^^^^^-----------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

The compiler's own last note is the pattern. Wrap the foreign type in a local newtype and the impl becomes legal:

```rust
use std::fmt;

struct CommaList(Vec<String>);

impl fmt::Display for CommaList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, item) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            f.write_str(item)?;
        }
        Ok(())
    }
}

fn main() {
    let tags = CommaList(vec!["rust".into(), "wasm".into(), "patterns".into()]);
    println!("tags: {tags}"); // tags: rust, wasm, patterns
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s03_comma_list_wrapper`

### Borrowed adapters: wrap a reference, not the value

Owning the data is often the wrong shape: callers already have a `Vec` or slice and just want to format it. Wrap a reference instead. The adapter is created on the fly, costs a pointer, and lives only as long as the borrow. std does exactly this: `Path` has no `Display` impl, and `path.display()` returns a small wrapper struct (`std::path::Display`) that does.

```rust
use std::fmt;

struct Joined<'a, T>(&'a [T], &'a str);

impl<T: fmt::Display> fmt::Display for Joined<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for item in self.0 {
            if !first {
                f.write_str(self.1)?;
            }
            first = false;
            write!(f, "{item}")?;
        }
        Ok(())
    }
}

// An extension trait (see the Extension traits deep dive) makes it read naturally.
trait JoinExt<T> {
    fn joined<'a>(&'a self, sep: &'a str) -> Joined<'a, T>;
}

impl<T> JoinExt<T> for [T] {
    fn joined<'a>(&'a self, sep: &'a str) -> Joined<'a, T> {
        Joined(self, sep)
    }
}

fn main() {
    let ports = [80u16, 443, 8080];
    println!("{}", ports.joined(" | ")); // 80 | 443 | 8080
    let s = format!("[{}]", ports.joined(","));
    assert_eq!(s, "[80,443,8080]"); // no intermediate String was built
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s03_joined_adapter`

The same move works for any foreign trait: a serialization trait from one crate on a type from another, a `tower` trait on a `hyper` type, and so on. The cost is that the wrapper does not have the inner type's API, which is exactly the delegation problem of section 5. (serde users sometimes reach for its "remote derive" feature instead, which generates the impl through a local mirror type; under the hood it is the same orphan-rule workaround.)

**Quiz:** In your own crate, does this compile?

```rust
struct Tag(&'static str);

impl From<Tag> for String {
    fn from(t: Tag) -> String {
        format!("#{}", t.0)
    }
}

fn main() {
    let s: String = Tag("rust").into();
    println!("{s}");
}
```

- **A.** No, E0117: both `From` and `String` are foreign
- **B.** Yes, it prints `#rust`
- **C.** No, it conflicts with the blanket `impl<T> From<T> for T`

<details>
<summary>Answer</summary>

**B.** Yes, it prints `#rust`

Right. The orphan rule looks at all the types in the impl header, including trait parameters. `From<Tag>` mentions the local `Tag`, so the impl is allowed, and the blanket `Into` impl then gives you `.into()` for free. This is how a newtype provides an exit conversion to its inner type.

▶ Run: `cargo run -p patterns-01-newtype --example s03_quiz_from_tag_for_string`

</details>

<a id="s4"></a>

## Invariants: parse, don't validate

A newtype with a private field is a type whose values can only be created by code you wrote. That turns it into a proof: if you hold an `Email`, it was checked. The slogan (from Alexis King's essay "Parse, don't validate") is to check input once, at the boundary, and return a more precise type, instead of passing raw strings around and re-validating them in every function that might be first to receive bad data.

```rust
mod email {
    use std::fmt;

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Email(String); // private field: the only way in is `parse`

    #[derive(Debug, PartialEq)]
    pub enum EmailError {
        Empty,
        MissingAt,
        BadDomain,
    }

    impl Email {
        pub fn parse(raw: &str) -> Result<Email, EmailError> {
            let s = raw.trim();
            if s.is_empty() {
                return Err(EmailError::Empty);
            }
            let (local, domain) = s.split_once('@').ok_or(EmailError::MissingAt)?;
            if local.is_empty() {
                return Err(EmailError::MissingAt);
            }
            if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
                return Err(EmailError::BadDomain);
            }
            // Normalise once, here; every holder of an Email benefits.
            Ok(Email(format!("{local}@{}", domain.to_ascii_lowercase())))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }

        pub fn domain(&self) -> &str {
            // Cannot fail: every Email contains '@' by construction.
            self.0.split_once('@').expect("invariant: contains '@'").1
        }

        pub fn into_inner(self) -> String {
            self.0
        }
    }

    impl TryFrom<&str> for Email {
        type Error = EmailError;
        fn try_from(s: &str) -> Result<Self, Self::Error> {
            Email::parse(s)
        }
    }

    impl fmt::Display for Email {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }
}

use email::{Email, EmailError};

// No Result, no re-checking: the type is the proof.
fn send_welcome(to: &Email) -> String {
    format!("welcome mail to {to} (domain {})", to.domain())
}

fn main() {
    let ok = Email::parse("  Ada@Example.COM ").unwrap();
    println!("{}", send_welcome(&ok)); // welcome mail to Ada@example.com (domain example.com)
    println!("{:?}", Email::try_from("ada.example.com")); // Err(MissingAt)
    assert_eq!(Email::parse("a@b"), Err(EmailError::BadDomain));
    assert_eq!(ok.as_str(), "Ada@example.com");
    assert_eq!(ok.into_inner(), "Ada@example.com");
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s04_email_parse`

The enforcement mechanism is module privacy, nothing else. Outside `mod email`, the tuple constructor is private, so this is rejected:

```rust
mod email {
    pub struct Email(String);
}

fn main() {
    let _forged = email::Email(String::from("not an email"));
}
```

▶ Must fail with E0603: [snippets/s04_private_constructor.rs](snippets/s04_private_constructor.rs)

```text
error[E0603]: tuple struct constructor `Email` is private
 --> src/main.rs:6:26
  |
2 |     pub struct Email(String);
  |                      ------ a constructor is private if any of the fields is private
...
6 |     let _forged = email::Email(String::from("not an email"));
  |                          ^^^^^ private tuple struct constructor
```

Two consequences follow. First, everything *inside* the module is trusted: any function there can build an `Email` from garbage. Keep the module small so the code that can break the invariant fits on one screen. Second, the field must stay private even for reading if the type hands out `&mut` access anywhere, because a `pub` field is also a writable field.

### TryFrom for numeric ranges

For values with a range, `TryFrom` is the idiomatic constructor, and it gives callers `try_into()` for free:

```rust
mod pct {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Percentage(u8); // invariant: 0..=100

    #[derive(Debug, PartialEq)]
    pub struct OutOfRange(pub u32);

    impl TryFrom<u32> for Percentage {
        type Error = OutOfRange;
        fn try_from(v: u32) -> Result<Self, OutOfRange> {
            if v <= 100 { Ok(Percentage(v as u8)) } else { Err(OutOfRange(v)) }
        }
    }

    impl Percentage {
        pub const fn get(self) -> u8 {
            self.0
        }
        pub fn of(self, amount: u64) -> u64 {
            amount * self.0 as u64 / 100 // no overflow check needed for the factor
        }
    }
}

use pct::{OutOfRange, Percentage};

fn main() {
    let tip = Percentage::try_from(15).unwrap();
    println!("{} {}", tip.get(), tip.of(2_000)); // 15 300
    let bad: Result<Percentage, _> = 140u32.try_into();
    assert_eq!(bad, Err(OutOfRange(140)));
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s04_percentage_try_from`

> Do not implement `From` for a fallible conversion and panic inside it. `From` promises an infallible conversion; callers (and `?`) rely on that. Fallible means `TryFrom` or `FromStr`.

- **Pitfall: derives that construct values.** A private field stops your users, not your derives. `#[derive(Default)]` builds the value from the field's default (an empty `String`), and serde's `#[derive(Deserialize)]` fills the field directly from input, skipping your constructor. For serde, route deserialization through the checked path with the container attribute `#[serde(try_from = "String")]`; for `Default`, write the impl by hand or leave it out.

**Quiz:** What does this print?

```rust
mod pct {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Percentage(u8);
    #[derive(Debug, PartialEq)]
    pub struct OutOfRange(pub u32);
    impl TryFrom<u32> for Percentage {
        type Error = OutOfRange;
        fn try_from(v: u32) -> Result<Self, OutOfRange> {
            if v <= 100 { Ok(Percentage(v as u8)) } else { Err(OutOfRange(v)) }
        }
    }
    impl Percentage {
        pub fn of(self, amount: u64) -> u64 { amount * self.0 as u64 / 100 }
    }
}
use pct::Percentage;

fn main() {
    let a = Percentage::try_from(40u32).map(|p| p.of(250));
    let b: Result<Percentage, _> = 250u32.try_into();
    println!("{a:?} {b:?}");
}
```

- **A.** `Ok(100) Err(OutOfRange(250))`
- **B.** `Ok(100) Ok(Percentage(250))`
- **C.** Compile error: `try_into` is not implemented for `u32`

<details>
<summary>Answer</summary>

**A.** `Ok(100) Err(OutOfRange(250))`

Right. 40% of 250 is 100, and 250 fails the range check. `try_into` comes from the blanket `impl<T, U: TryFrom<T>> TryInto<U> for T`, which is in the prelude (since edition 2021, so also in edition 2024).

▶ Run: `cargo run -p patterns-01-newtype --example s04_quiz_try_into`

</details>

**Quiz:** The constructor guards the invariant, but someone added a derive. What happens?

```rust
#![allow(dead_code)]
mod text {
    #[derive(Debug, Default)]
    pub struct NonEmptyString(String);

    impl NonEmptyString {
        pub fn new(s: String) -> Option<Self> {
            if s.is_empty() { None } else { Some(Self(s)) }
        }
        pub fn first_char(&self) -> char {
            self.0.chars().next().expect("non-empty by construction")
        }
    }
}

fn main() {
    let s = text::NonEmptyString::default();
    println!("{}", s.first_char());
}
```

- **A.** Compile error E0603: the field is private, so `default()` cannot build it
- **B.** It panics with `non-empty by construction`
- **C.** It prints an empty line

<details>
<summary>Answer</summary>

**B.** It panics with `non-empty by construction`

Right. The derived `Default` impl is generated inside the module, where the field is visible, and it produces `NonEmptyString(String::new())`. The "impossible" `expect` fires. Every derive and every function in the module is part of the trusted surface.

▶ Run: `cargo run -p patterns-01-newtype --example s04_quiz_derived_default_panics`

</details>

<a id="s5"></a>

## Boilerplate and delegation

The price of a newtype is that it starts with nothing. The craft is choosing what to give back. A reasonable order: derives first, then conversions, then borrowing traits, then formatting and parsing, then operators only where the algebra makes sense.

| Trait | Give it when | Notes |
|---|---|---|
| `Debug, Clone, PartialEq, Eq, Hash` | Almost always | Derive. `Copy` only if the inner type is `Copy` and copying is semantically fine. |
| `PartialOrd, Ord` | The concept has an order | IDs usually do (for `BTreeMap`), colours usually do not. |
| `From<Inner>` | No invariant | With an invariant use `TryFrom` / `FromStr`. |
| `From<Wrapper> for Inner`, `into_inner` | Callers need the raw value back | An exit is fine even with an invariant. |
| `AsRef<Inner>` | Cheap read-only view is useful | Lets your type flow into `impl AsRef<str>` APIs. |
| `Borrow<Inner>` | Used as a map or set key | Only if `Eq`, `Hash`, `Ord` agree with the inner type. |
| `Display, FromStr` | Has a canonical text form | Round-trip them: `s.parse::<T>()?.to_string() == s`. |
| `Add, Sub, Mul<f64>` | Quantities | Implement the dimensionally valid ones only. |

```rust
use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Username(String); // invariant: 3..=16 of [a-z0-9_]

#[derive(Debug, PartialEq)]
pub struct InvalidUsername;

impl FromStr for Username {
    type Err = InvalidUsername;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ok = (3..=16).contains(&s.len())
            && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if ok { Ok(Username(s.to_owned())) } else { Err(InvalidUsername) }
    }
}

impl AsRef<str> for Username {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

// Sound: the derived Eq/Hash/Ord of a one-field struct agree with String's,
// which agree with str's.
impl Borrow<str> for Username {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Username {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<Username> for String {
    fn from(u: Username) -> String {
        u.0
    }
}

fn shout(s: impl AsRef<str>) -> String {
    s.as_ref().to_uppercase()
}

fn main() {
    let alice: Username = "alice".parse().unwrap();
    let mut karma: HashMap<Username, u32> = HashMap::new();
    karma.insert(alice.clone(), 10);

    // Borrow<str> lets the map be queried with a plain &str: no allocation.
    println!("{:?}", karma.get("alice")); // Some(10)
    println!("{}", shout(&alice)); // ALICE
    println!("{:?}", "Alice!".parse::<Username>()); // Err(InvalidUsername)

    let raw: String = alice.into();
    assert_eq!(raw, "alice");
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s05_username_delegation`

### The Borrow contract

`AsRef` and `Borrow` have identical signatures, but `Borrow` carries a contract: `x.borrow() == y.borrow()` must give the same answer as `x == y`, and likewise for `Hash` and `Ord`. `HashMap::get` relies on it: it hashes the `&str` you pass, then compares it against `key.borrow()`. A newtype with custom equality that still implements `Borrow` to the inner type quietly breaks lookups. Breaking it is not undefined behaviour, just wrong results.

**Quiz:** This set uses case-insensitive equality, and also implements `Borrow<str>`. What does it print?

```rust
use std::borrow::Borrow;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

struct Caseless(String);

impl PartialEq for Caseless {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}
impl Eq for Caseless {}
impl Hash for Caseless {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.to_ascii_lowercase().hash(h)
    }
}
impl Borrow<str> for Caseless {
    fn borrow(&self) -> &str {
        &self.0
    }
}

fn main() {
    let mut set = HashSet::new();
    set.insert(Caseless("Alice".to_string()));
    let a = set.contains(&Caseless("ALICE".to_string()));
    let b = set.contains("alice");
    println!("{a} {b}");
}
```

- **A.** `true true`
- **B.** `true false`
- **C.** `false false`
- **D.** Compile error: `Caseless` cannot be borrowed as `str`

<details>
<summary>Answer</summary>

**B.** `true false`

Right. Looking up with a `Caseless` uses its own `Hash` and `Eq`, so it matches. Looking up with `"alice"` hashes the `str` (which happens to equal the stored lowercase hash), then compares `"Alice" == "alice"` with `str`'s case-sensitive equality and misses. Drop the `Borrow` impl or make the stored form canonical.

▶ Run: `cargo run -p patterns-01-newtype --example s05_quiz_borrow_contract`

</details>

### Operators for unit types

For quantities, implement the operations that are dimensionally valid and nothing else. Length plus length is length; length times a scalar is length; length times length is an area, a different type. Note that `impl Mul<Meters> for f64` is allowed by the orphan rule for the same reason as quiz 5: the local type appears as a trait parameter.

```rust
use std::iter::Sum;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct SquareMeters(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}
impl Sub for Meters {
    type Output = Meters;
    fn sub(self, o: Meters) -> Meters { Meters(self.0 - o.0) }
}
impl Mul<f64> for Meters {
    type Output = Meters;
    fn mul(self, k: f64) -> Meters { Meters(self.0 * k) }
}
impl Mul<Meters> for f64 {
    type Output = Meters;
    fn mul(self, m: Meters) -> Meters { Meters(self * m.0) }
}
impl Sum for Meters {
    fn sum<I: Iterator<Item = Meters>>(iter: I) -> Meters {
        iter.fold(Meters::default(), Add::add)
    }
}

// Deliberately no Mul<Meters> for Meters: the product is an area.
fn area(w: Meters, h: Meters) -> SquareMeters {
    SquareMeters(w.0 * h.0)
}

fn main() {
    let legs = [Meters(1.5), Meters(2.25), Meters(0.25)];
    let total: Meters = legs.iter().copied().sum();
    println!("{total:?}"); // Meters(4.0)
    println!("{:?}", 2.0 * total - Meters(1.0)); // Meters(7.0)
    println!("{:?}", area(Meters(3.0), Meters(4.0))); // SquareMeters(12.0)
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s05_meters_operators`

Asking for the forbidden product is a type error, which is the point:

```rust
#[derive(Debug, Clone, Copy)]
struct Meters(f64);

fn main() {
    let side = Meters(2.0);
    let _bad = side * side;
}
```

▶ Must fail with E0369: [snippets/s05_meters_times_meters.rs](snippets/s05_meters_times_meters.rs)

```text
error[E0369]: cannot multiply `Meters` by `Meters`
 --> src/main.rs:6:21
  |
6 |     let _bad = side * side;
  |                ---- ^ ---- Meters
  |                |
  |                Meters
  |
note: an implementation of `Mul` might be missing for `Meters`
```

If you need full dimensional analysis (velocity = length / time, and so on) a hand-written set of types does not scale; that is what crates like `uom` do with type-level dimensions. For a handful of units, hand-written impls are clearer. For the boilerplate itself, `derive_more` can derive `From`, `Into`, `Display`, `Add` and friends for newtypes; a ten-line `macro_rules!` (section 7) is often enough too.

**Quiz:** Same `Meters` type, with `Add` implemented but no `Sum` impl. What happens?

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Meters(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}

fn main() {
    let legs = [Meters(1.5), Meters(2.5)];
    let total: Meters = legs.iter().copied().sum();
    println!("{total:?}");
}
```

- **A.** Prints `Meters(4.0)`: `sum` is built on `Add`
- **B.** Compile error E0277: `Sum` is not implemented for `Meters`
- **C.** Compile error E0369: cannot add `Meters` to `Meters`

<details>
<summary>Answer</summary>

**B.** Compile error E0277: `Sum` is not implemented for `Meters`

Right. `Iterator::sum` requires `S: Sum<Self::Item>`, and there is no blanket impl from `Add` (it would also need a zero). rustc says: "a value of type `Meters` cannot be made by summing an iterator over elements of type `Meters`". Implement `Sum` (and often `Sum<&Meters>`) yourself.

▶ Must fail with E0277: [snippets/s05_quiz_sum_needs_impl.rs](snippets/s05_quiz_sum_needs_impl.rs)

</details>

<a id="s6"></a>

## The Deref temptation

Delegating twenty methods by hand is tedious, so the shortcut suggests itself: `impl Deref for Wrapper { type Target = Inner; }`, and every `&self` method of the inner type is callable on the wrapper through auto-deref. It works, and it is usually a mistake. The Rust API Guidelines put it bluntly (C-DEREF): only smart pointers implement `Deref`. The unofficial patterns book lists the general version, "Deref polymorphism", as an anti-pattern.

What goes wrong:

- **You leak the whole inner API.** Every public method of `String` becomes part of `Email`'s surface, including ones that make no sense for it. Switching the field to `Box<str>` later is a breaking change for anyone who called `.capacity()`.
- **`DerefMut` breaks invariants.** With `&mut Inner` available, callers can mutate the field past your checks. The type's guarantee is gone.
- **It is not inheritance.** Method calls auto-deref, but trait bounds do not. The wrapper does not implement `Display`, `IntoIterator` or `Hash` just because the target does, so generic code still rejects it, and the half-working API confuses users.
- **Method resolution gets subtle.** Inherent methods on the wrapper shadow methods of the target with the same name, silently changing behaviour.

**Quiz:** A non-empty vector with `Deref` and `DerefMut` to `Vec<T>`. What happens?

```rust
use std::ops::{Deref, DerefMut};

pub struct NonEmptyVec<T>(Vec<T>);

impl<T> NonEmptyVec<T> {
    pub fn new(first: T) -> Self {
        NonEmptyVec(vec![first])
    }
    pub fn first(&self) -> &T {
        &self.0[0] // "cannot fail"
    }
}

impl<T> Deref for NonEmptyVec<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> { &self.0 }
}
impl<T> DerefMut for NonEmptyVec<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> { &mut self.0 }
}

fn main() {
    let mut v = NonEmptyVec::new(1);
    v.push(2);
    v.clear();
    println!("{:?}", v.first());
}
```

- **A.** Prints `None`
- **B.** Panics: index out of bounds
- **C.** Compile error E0034: multiple applicable items named `first`

<details>
<summary>Answer</summary>

**B.** Panics: index out of bounds

Right. `push` and `clear` reach the inner `Vec` through `DerefMut`, emptying it. Then method lookup finds the inherent `NonEmptyVec::first` before it ever derefs to the slice method, so the "infallible" `self.0[0]` runs on an empty vector and panics.

▶ Run: `cargo run -p patterns-01-newtype --example s06_quiz_deref_mut_breaks_invariant`

</details>

**Quiz:** `Deref` to `Vec<u32>` makes `s.iter()` work. Does the `for` loop compile?

```rust
use std::ops::Deref;

struct Scores(Vec<u32>);

impl Deref for Scores {
    type Target = Vec<u32>;
    fn deref(&self) -> &Vec<u32> { &self.0 }
}

fn main() {
    let s = Scores(vec![1, 2, 3]);
    println!("{}", s.iter().sum::<u32>());
    for x in s {
        println!("{x}");
    }
}
```

- **A.** Yes, it prints 6 then 1, 2, 3
- **B.** No, E0277: `Scores` is not an iterator
- **C.** No, E0507: cannot move out of a dereference

<details>
<summary>Answer</summary>

**B.** No, E0277: `Scores` is not an iterator

Right. `for` requires `Scores: IntoIterator`, a trait bound, and trait bounds never go through `Deref`. Method calls auto-deref; trait resolution does not. If you want `for` loops, implement `IntoIterator` for `Scores` and `&Scores` explicitly.

▶ Must fail with E0277: [snippets/s06_quiz_for_loop_ignores_deref.rs](snippets/s06_quiz_for_loop_ignores_deref.rs)

</details>

### When Deref is fine

Implement `Deref` when the wrapper really is a pointer or a view of the target and users should think of it that way: `Box`, `Rc`, `MutexGuard`, `Cow`, `String` to `str`, `Vec<T>` to `[T]`. A useful middle ground is `Deref` without `DerefMut`, to a *read-only* view whose methods cannot violate your invariant. A sorted vector can expose the whole slice API for reading, because no `&self` method of `[T]` can unsort it:

```rust
use std::ops::Deref;

pub struct SortedVec<T: Ord>(Vec<T>);

impl<T: Ord> SortedVec<T> {
    pub fn from_vec(mut v: Vec<T>) -> Self {
        v.sort();
        SortedVec(v)
    }
    pub fn insert(&mut self, x: T) {
        let i = self.0.partition_point(|y| y <= &x);
        self.0.insert(i, x);
    }
    // Shadows the slice's linear `contains` with an O(log n) version.
    pub fn contains(&self, x: &T) -> bool {
        self.0.binary_search(x).is_ok()
    }
}

impl<T: Ord> Deref for SortedVec<T> {
    type Target = [T]; // a slice, not Vec: no capacity or allocation details leak
    fn deref(&self) -> &[T] {
        &self.0
    }
}

fn main() {
    let mut s = SortedVec::from_vec(vec![5, 1, 4]);
    s.insert(3);
    println!("{:?} {} {:?} {}", &s[..], s.contains(&4), s.first(), s.len());
    // [1, 3, 4, 5] true Some(1) 4
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s06_sorted_vec_read_only_deref`

Even here, think about whether three explicit methods (`as_slice`, `iter`, `len`) would be the better contract. Explicit delegation is boring, but it is the API you chose, and it survives refactoring of the field.

<a id="s7"></a>

## Phantom-typed IDs

With fifteen entity types, fifteen ID newtypes is a lot of identical code. One generic newtype does the job: `Id<T>`, where `T` is the entity it points to. `T` is never stored, so a `PhantomData` marker tells the compiler the parameter is used. `Id<User>` and `Id<Order>` are distinct types sharing one implementation.

### The derive pitfall

The obvious version derives everything:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id<T>(u64, PhantomData<T>);
```

▶ Run: `cargo run -p patterns-01-newtype --example s07_derived_id` (adds the `PhantomData` import and a `main`)

But `derive` is syntactic: for a generic struct it adds a `T: Trait` bound for every type parameter, whether or not a field of type `T` exists. The derived `Clone` is `impl<T: Clone> Clone for Id<T>`. Your entity types are rarely `Copy` (a `User` with a `String` name never is), so `Id<User>` silently is not `Copy` either:

```rust
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy)]
struct Id<T>(u64, PhantomData<T>);

struct User {
    name: String,
}

fn main() {
    let a: Id<User> = Id(1, PhantomData);
    let b = a;
    println!("{} {}", a.0, b.0);
}
```

▶ Must fail with E0382: [snippets/s07_derived_copy_bound.rs](snippets/s07_derived_copy_bound.rs)

```text
error[E0382]: borrow of moved value: `a`
  --> src/main.rs:13:23
   |
11 |     let a: Id<User> = Id(1, PhantomData);
   |         - move occurs because `a` has type `Id<User>`, which does not implement the `Copy` trait
12 |     let b = a;
   |             - value moved here
13 |     println!("{} {}", a.0, b.0);
   |                       ^^^ value borrowed here after move
   |
note: if all bounds were met, you could clone the value
...
   = help: consider manually implementing `Clone` to avoid undesired bounds
```

rustc's help line is the fix: write the impls by hand, with no bound on `T`. It is a dozen lines, written once:

```rust
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

pub struct Id<T> {
    raw: u64,
    _entity: PhantomData<fn() -> T>, // why fn() -> T: see below
}

impl<T> Id<T> {
    pub const fn new(raw: u64) -> Self {
        Id { raw, _entity: PhantomData }
    }
    pub const fn get(self) -> u64 {
        self.raw
    }
}

// Manual impls: no `T: Trait` bounds.
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self { *self }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool { self.raw == other.raw }
}
impl<T> Eq for Id<T> {}
impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, h: &mut H) { self.raw.hash(h) }
}
impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // type_name's exact output is unspecified; keep only the last segment.
        let name = std::any::type_name::<T>().rsplit("::").next().unwrap_or("?");
        write!(f, "Id<{name}>({})", self.raw)
    }
}

pub struct User {
    pub name: String,
}
pub struct Order {
    pub owner: Id<User>,
}

pub struct Repo<T> {
    rows: HashMap<Id<T>, T>,
    next: u64,
}

impl<T> Repo<T> {
    pub fn new() -> Self {
        Repo { rows: HashMap::new(), next: 1 }
    }
    pub fn insert(&mut self, row: T) -> Id<T> {
        let id = Id::new(self.next);
        self.next += 1;
        self.rows.insert(id, row);
        id
    }
    pub fn get(&self, id: Id<T>) -> Option<&T> {
        self.rows.get(&id)
    }
}

fn main() {
    let mut users = Repo::new();
    let mut orders = Repo::new();
    let ada = users.insert(User { name: "Ada".into() });
    let o = orders.insert(Order { owner: ada });

    let owner = orders.get(o).unwrap().owner; // Copy, even though User is not
    println!("{:?} {:?}", o, owner); // Id<Order>(1) Id<User>(1)
    println!("{}", users.get(owner).unwrap().name); // Ada
    // users.get(o) would be E0308: expected `Id<User>`, found `Id<Order>`
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s07_phantom_id_repo`

Both IDs have raw value 1, and the compiler still keeps them apart. Note that `HashMap<Id<User>, User>` works even though `User` is neither `Hash` nor `Eq`, thanks to the manual impls.

**Quiz:** What happens with the derived version?

```rust
use std::collections::HashSet;
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id<T>(u64, PhantomData<T>);

struct User;

fn main() {
    let mut seen = HashSet::new();
    seen.insert(Id::<User>(1, PhantomData));
    println!("{}", seen.len());
}
```

- **A.** Prints `1`: `PhantomData<T>` is `Eq` and `Hash` for every `T`
- **B.** Compile error E0277: the trait bound `User: Eq` is not satisfied
- **C.** Compile error E0392: parameter `T` is never used

<details>
<summary>Answer</summary>

**B.** Compile error E0277: the trait bound `User: Eq` is not satisfied

Right. `PhantomData<T>` itself is `Eq` and `Hash` for any `T`, but the derive adds `T: Eq` and `T: Hash` to the impl anyway, so `Id<User>` does not satisfy `HashSet::insert`'s bounds. rustc even notes "consider manually implementing `Eq` to avoid undesired bounds".

▶ Must fail with E0277: [snippets/s07_quiz_derived_hash_bound.rs](snippets/s07_quiz_derived_hash_bound.rs)

</details>

### Which PhantomData?

`PhantomData<X>` makes the compiler treat your type as if it contained an `X`, for three purposes: variance, auto traits (`Send`, `Sync`, `Unpin`...), and drop checking. For an ID, you want none of the "contains" semantics: an `Id<T>` is a number, not a `T`. If `T` holds an `Rc`, `PhantomData<T>` makes your ID `!Send`, which is absurd for a `u64`:

```rust
use std::marker::PhantomData;
use std::rc::Rc;

struct Id<T>(u64, PhantomData<T>);

struct Node {
    parent: Option<Rc<Node>>,
}

fn need_send<S: Send>(_: S) {}

fn main() {
    let id: Id<Node> = Id(1, PhantomData);
    need_send(id);
}
```

▶ Must fail with E0277: [snippets/s07_phantom_t_not_send.rs](snippets/s07_phantom_t_not_send.rs)

```text
error[E0277]: `Rc<Node>` cannot be sent between threads safely
  --> src/main.rs:14:15
   |
14 |     need_send(id);
   |     --------- ^^ `Rc<Node>` cannot be sent between threads safely
   |     |
   |     required by a bound introduced by this call
   |
   = help: within `Id<Node>`, the trait `Send` is not implemented for `Rc<Node>`
```

| Marker | Variance in T | Auto traits and drop check |
|---|---|---|
| `PhantomData<T>` | covariant | Send/Sync only if `T` is; drop check treats `T` as owned. Right for containers that logically own a `T`. |
| `PhantomData<fn() -> T>` | covariant | Always Send and Sync; owns nothing. Right for IDs, handles, typed keys. |
| `PhantomData<fn(T)>` | contravariant | Always Send and Sync. Rare: things that consume a `T`. |
| `PhantomData<*const T>` | covariant | Neither Send nor Sync. Used to opt out of auto traits on purpose. |
| `PhantomData<fn(T) -> T>` | invariant | Always Send and Sync. Used for type-level brands that must not be widened. |

**Quiz:** Now the marker is `PhantomData<fn() -> T>` and `T` is `Rc<String>`. What happens?

```rust
use std::marker::PhantomData;
use std::rc::Rc;
use std::thread;

struct Id<T>(u64, PhantomData<fn() -> T>);

fn main() {
    let id: Id<Rc<String>> = Id(42, PhantomData);
    let h = thread::spawn(move || id.0 + 1);
    println!("{}", h.join().unwrap());
}
```

- **A.** It compiles and prints `43`
- **B.** E0277: `Rc<String>` cannot be sent between threads safely
- **C.** E0277: `fn() -> Rc<String>` is not `Send`

<details>
<summary>Answer</summary>

**A.** It compiles and prints `43`

Right. Function pointers are `Send` and `Sync` regardless of their signature, so `PhantomData<fn() -> T>` never constrains auto traits. The ID is just a `u64` as far as threads are concerned.

▶ Run: `cargo run -p patterns-01-newtype --example s07_quiz_fn_marker_is_send`

</details>

### Or: a macro per ID

The phantom approach shines when generic code is involved (`Repo<T>` above returns `Id<T>` for any `T`). When IDs differ in their inner types or need per-type methods, a tiny macro producing plain newtypes is simpler and has no derive pitfall, since there is no type parameter:

```rust
macro_rules! id_type {
    ($($name:ident),* $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(u64);

        impl $name {
            pub const fn new(raw: u64) -> Self { Self(raw) }
            pub const fn get(self) -> u64 { self.0 }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}#{}", stringify!($name), self.0)
            }
        }
    )*};
}

id_type!(UserId, OrderId, InvoiceId);

fn main() {
    let u = UserId::new(7);
    let i = InvoiceId::new(7);
    println!("{u} {i}"); // UserId#7 InvoiceId#7
    assert_eq!(u.get(), i.get()); // same raw value, different types
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s07_id_macro`

<a id="s8"></a>

## Newtypes in std and the ecosystem

std is full of newtypes, and each one illustrates a different motivation.

- **Changing trait behaviour:** `std::num::Wrapping<T>` and `Saturating<T>` wrap integers so that `+` wraps or saturates instead of panicking in debug builds. `std::cmp::Reverse<T>` flips `Ord`. These have a `pub` field (`pub struct Reverse<T>(pub T)`) because there is no invariant to protect; the wrapper only selects different trait impls.
- **Adding a niche:** `NonZero<u32>` promises the value is never zero, so `Option<NonZero<u32>>` uses zero as `None` and stays 4 bytes. Your own newtype over a `NonZero` inherits the niche.
- **Carrying an invariant:** `String` is a struct around a `Vec<u8>` with the invariant "valid UTF-8". Look at its API through this page's lens: `String::from_utf8(Vec<u8>)` is the smart constructor returning `Result`; `into_bytes` is `into_inner`; `from_utf8_unchecked` and `as_mut_vec` are `unsafe` precisely because they bypass the invariant; and `String: Deref<Target = str>`, not `Vec<u8>`, so the inner bytes are never exposed mutably.
- **Adding semantics to a representation:** `PathBuf` wraps an `OsString` and adds path operations (`join`, `extension`, `parent`). `Path` is the unsized counterpart over `OsStr`. Neither implements `Display`, because paths need not be valid Unicode; `path.display()` returns the adapter newtype from section 3.

```rust
use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::mem::size_of;
use std::num::{NonZero, Saturating, Wrapping};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UserId(NonZero<u64>);

fn main() {
    let w = Wrapping(250u8) + Wrapping(10);
    let s = Saturating(250u8) + Saturating(10);
    println!("{w} {s}"); // 4 255

    println!("{:?} {:?}", NonZero::new(0u32), NonZero::new(5u32)); // None Some(5)
    println!("{} {}", size_of::<Option<u32>>(), size_of::<Option<NonZero<u32>>>()); // 8 4
    println!("{}", size_of::<Option<UserId>>()); // 8: the niche passes through

    let bytes = vec![0x68, 0x69, 0xff];
    println!("{:?}", String::from_utf8(bytes).is_err()); // true

    // Reverse turns the max-heap into a min-heap without a custom Ord impl.
    let mut heap = BinaryHeap::from([Reverse(5), Reverse(1), Reverse(3)]);
    let Reverse(smallest) = heap.pop().unwrap();
    println!("{smallest}"); // 1
}
```

▶ Run: `cargo run -p patterns-01-newtype --example s08_std_newtypes`

In the ecosystem the pattern is everywhere too. serde has first-class support: `#[serde(transparent)]` serializes a newtype exactly as its field, and `#[serde(try_from = "...")]` (section 4) keeps deserialization behind your constructor. Database layers commonly map a newtype column straight to the inner SQL type, and HTTP crates use newtypes such as header names and status codes to carry validated strings and numbers.

**Quiz:** What does this print on a 64-bit target?

```rust
#![allow(dead_code)]
use std::mem::size_of;
use std::num::NonZero;

struct Port(NonZero<u16>);
struct Handle(u32);

fn main() {
    println!(
        "{} {} {}",
        size_of::<Option<Port>>(),
        size_of::<Option<Handle>>(),
        size_of::<Option<Box<Port>>>()
    );
}
```

- **A.** `4 8 16`
- **B.** `2 8 8`
- **C.** `2 4 8`

<details>
<summary>Answer</summary>

**B.** `2 8 8`

Right. `Port` inherits the zero niche of `NonZero<u16>`, so the `Option` stays 2 bytes. `Handle` wraps a plain `u32` with no niche, so the tag needs space and alignment pads it to 8. `Box` is non-null, so `Option<Box<_>>` is pointer-sized.

▶ Run: `cargo run -p patterns-01-newtype --example s08_quiz_niche_sizes`

</details>

**Quiz:** What does this print?

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut heap = BinaryHeap::new();
    for (prio, task) in [(2, "write"), (9, "deploy"), (5, "test")] {
        heap.push(Reverse((prio, task)));
    }
    let order: Vec<&str> = std::iter::from_fn(|| heap.pop().map(|Reverse((_, t))| t)).collect();
    println!("{order:?}");
}
```

- **A.** `["deploy", "test", "write"]`
- **B.** `["write", "test", "deploy"]`
- **C.** `["write", "deploy", "test"]`

<details>
<summary>Answer</summary>

**B.** `["write", "test", "deploy"]`

Right. `BinaryHeap` pops the greatest element, and `Reverse` inverts the ordering of the tuple, so the smallest priority comes out first: 2, 5, 9. A one-line newtype replaced a custom `Ord` impl.

▶ Run: `cargo run -p patterns-01-newtype --example s08_quiz_reverse_heap`

</details>

### Type alias or newtype?

A `type` alias is the right tool when you only want a shorter name and the two names must stay interchangeable: `io::Result<T>`, `type Callback = Box<dyn Fn(Event) + Send>`, or naming a long generic type. Reach for a newtype when any of these is true:

- Values of the same representation must not be mixed (units, IDs, roles like "already HTML-escaped").
- There is an invariant worth checking once and trusting afterwards.
- You need a trait impl the orphan rule forbids, or different behaviour for a trait (`Reverse`, `Wrapping`).
- You want to control the API: hide the representation so it can change, or expose fewer operations than the inner type has.

And when not to: a private helper where a good variable name says everything, a prototype whose types are still moving, or data that is genuinely just a number with all of the number's operations. Each newtype costs conversion noise at every boundary, and a crate with a newtype for every field is as hard to read as one with none.

<a id="s9"></a>

## Exercises

The four exercises are real code in this crate. Work in [src/exercises.rs](src/exercises.rs): each exercise is a module there (`temperature`, `slug`, `store`, `non_empty`) with the types and signatures given and `todo!()` bodies. Check your work with `cargo test -p patterns-01-newtype`. The reference solutions are in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-01-newtype --features solutions` runs the same tests against them. The solutions shown below are those modules.

### 1. Temperatures that cannot be mixed [Level 1]

Define `Celsius(f64)` and `Fahrenheit(f64)` newtypes. Implement `From` in both directions (F = C × 9/5 + 32) and a function `is_freezing(t: Celsius) -> bool`. Calling it with a `Fahrenheit` must require an explicit `.into()`.

<details>
<summary>Hint</summary>

Derive `Debug, Clone, Copy, PartialEq, PartialOrd`. Two `impl From` blocks; `Into` comes for free. Compare against exactly representable values in the asserts (212 F is 100 C).

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 1 [Level 1]: temperatures that cannot be mixed.
pub mod temperature {
    /// A temperature in degrees Celsius.
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    pub struct Celsius(pub f64);

    /// A temperature in degrees Fahrenheit.
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    pub struct Fahrenheit(pub f64);

    /// F = C × 9/5 + 32.
    impl From<Celsius> for Fahrenheit {
        fn from(c: Celsius) -> Self {
            Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
        }
    }

    /// C = (F − 32) × 5/9.
    impl From<Fahrenheit> for Celsius {
        fn from(f: Fahrenheit) -> Self {
            Celsius((f.0 - 32.0) * 5.0 / 9.0)
        }
    }

    /// True at or below 0 °C. A `Fahrenheit` needs an explicit `.into()`.
    pub fn is_freezing(t: Celsius) -> bool {
        t <= Celsius(0.0)
    }
}
```

▶ Checked by `cargo test -p patterns-01-newtype --features solutions`: this is module `temperature` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

The conversion formula exists in exactly one place per direction, and `is_freezing` cannot be called with a raw `f64` or the wrong unit. This is the Mars Climate Orbiter fix in miniature.

</details>

### 2. A validated slug used as a map key [Level 2]

Write a `Slug` newtype in its own module: 1 to 40 bytes, only `a-z`, `0-9` and `-`, not starting or ending with `-`, no `--`. Provide `FromStr`, `TryFrom<&str>`, `Display`, `AsRef<str>` and `Borrow<str>` so that a `HashMap<Slug, u32>` can be queried with a `&str`. Code outside the module must not be able to build an invalid `Slug`.

<details>
<summary>Hint</summary>

Do all checks in `from_str` and have `try_from` call `s.parse()`. Derived `PartialEq, Eq, Hash` on a one-field struct agree with `str`'s, so the `Borrow` impl is sound.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 2 [Level 2]: a validated slug used as a map key.
pub mod slug {
    use std::borrow::Borrow;
    use std::fmt;
    use std::str::FromStr;

    /// 1 to 40 bytes of `a-z`, `0-9` and `-`, not starting or ending with `-`,
    /// and with no `--`. The field is private: code outside this module cannot
    /// build a `Slug` without going through `FromStr` / `TryFrom`.
    ///
    /// ```compile_fail,E0603
    /// use patterns_01_newtype::exercises::slug::Slug;
    /// let forged = Slug(String::from("NOT A SLUG")); // private constructor
    /// ```
    #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct Slug(String);

    /// Why a string is not a valid slug. Checked in this order: length, then
    /// characters (reporting the first bad one), then dashes.
    #[derive(Debug, PartialEq)]
    pub enum SlugError {
        Length,
        BadChar(char),
        Dashes,
    }

    impl FromStr for Slug {
        type Err = SlugError;
        fn from_str(s: &str) -> Result<Self, SlugError> {
            if s.is_empty() || s.len() > 40 {
                return Err(SlugError::Length);
            }
            if let Some(c) = s
                .chars()
                .find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-'))
            {
                return Err(SlugError::BadChar(c));
            }
            if s.starts_with('-') || s.ends_with('-') || s.contains("--") {
                return Err(SlugError::Dashes);
            }
            Ok(Slug(s.to_owned()))
        }
    }

    impl TryFrom<&str> for Slug {
        type Error = SlugError;
        fn try_from(s: &str) -> Result<Self, SlugError> {
            s.parse()
        }
    }

    impl fmt::Display for Slug {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl AsRef<str> for Slug {
        fn as_ref(&self) -> &str {
            &self.0
        }
    }

    // Sound: the derived Eq/Hash/Ord of a one-field struct agree with str's.
    impl Borrow<str> for Slug {
        fn borrow(&self) -> &str {
            &self.0
        }
    }
}
```

▶ Checked by `cargo test -p patterns-01-newtype --features solutions`: this is module `slug` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

The only constructor visible outside `mod slug` is `from_str` (and `try_from`, which delegates to it), so every `Slug` in the program is valid. `Borrow<str>` turns lookups into zero-allocation `&str` queries.

</details>

### 3. A typed repository with phantom IDs [Level 3]

Write `Id<T>` with a `PhantomData<fn() -> T>` marker and manual `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord` impls with no bounds on `T`. Then a `Store<T>` backed by a `BTreeMap<Id<T>, T>` with `insert`, `get`, `remove` and `ids()` (in ascending order). Give `Store<T>` a `Default` impl too, written by hand for the same reason. The tests check that `Id<Book>` is `Copy`, `Send` and usable as a `BTreeMap` key even though `Book` holds an `Rc` and implements nothing.

<details>
<summary>Hint</summary>

`Ord::cmp` compares the raw values; `PartialOrd::partial_cmp` returns `Some(self.cmp(other))`. A generic `fn assert_send<S: Send>() {}` called as `assert_send::<Id<Book>>()` proves the auto trait at compile time.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 3 [Level 3]: a typed repository with phantom IDs.
pub mod store {
    use std::cmp::Ordering;
    use std::collections::BTreeMap;
    use std::hash::{Hash, Hasher};
    use std::marker::PhantomData;

    /// An ID for rows of type `T`. `T` is never stored: the `fn() -> T` marker
    /// keeps `Id<T>` `Send + Sync` and owning nothing, whatever `T` is.
    pub struct Id<T> {
        raw: u64,
        _p: PhantomData<fn() -> T>,
    }

    impl<T> Id<T> {
        fn new(raw: u64) -> Self {
            Id {
                raw,
                _p: PhantomData,
            }
        }

        /// The raw number behind the ID.
        pub fn get(self) -> u64 {
            self.raw
        }
    }

    // Manual impls: no `T: Trait` bounds, unlike what `derive` would generate.
    impl<T> Clone for Id<T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> Copy for Id<T> {}
    impl<T> PartialEq for Id<T> {
        fn eq(&self, o: &Self) -> bool {
            self.raw == o.raw
        }
    }
    impl<T> Eq for Id<T> {}
    impl<T> Hash for Id<T> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            self.raw.hash(h)
        }
    }
    impl<T> PartialOrd for Id<T> {
        fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
            Some(self.cmp(o))
        }
    }
    impl<T> Ord for Id<T> {
        fn cmp(&self, o: &Self) -> Ordering {
            self.raw.cmp(&o.raw)
        }
    }

    /// Rows of type `T`, keyed by `Id<T>`. IDs start at 1 and are never reused.
    pub struct Store<T> {
        rows: BTreeMap<Id<T>, T>,
        next: u64,
    }

    impl<T> Store<T> {
        pub fn new() -> Self {
            Store {
                rows: BTreeMap::new(),
                next: 1,
            }
        }

        /// Stores `row` and returns its new ID.
        pub fn insert(&mut self, row: T) -> Id<T> {
            let id = Id::new(self.next);
            self.next += 1;
            self.rows.insert(id, row);
            id
        }

        pub fn get(&self, id: Id<T>) -> Option<&T> {
            self.rows.get(&id)
        }

        pub fn remove(&mut self, id: Id<T>) -> Option<T> {
            self.rows.remove(&id)
        }

        /// The IDs currently stored, in ascending order.
        pub fn ids(&self) -> Vec<Id<T>> {
            self.rows.keys().copied().collect()
        }
    }

    // Written by hand for the same reason as the impls above:
    // `#[derive(Default)]` would require `T: Default`.
    impl<T> Default for Store<T> {
        fn default() -> Self {
            Store::new()
        }
    }
}
```

▶ Checked by `cargo test -p patterns-01-newtype --features solutions`: this is module `store` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

Every impl is bound-free, so the capabilities of `Id<T>` are independent of `T`. The `fn() -> T` marker keeps the ID `Send` even though `Book` contains an `Rc`; with `PhantomData<T>` the `assert_send_sync::<Id<Book>>()` check in the tests would fail with E0277.

</details>

### 4. NonEmptyVec without Deref [Level 4]

Build `NonEmptyVec<T>` whose invariant cannot be broken from outside its module, and which does **not** implement `Deref`. Required API: `new(first)`, `TryFrom<Vec<T>>` (giving the vector back on failure), `push`, `pop` (returns `None` instead of removing the last element), infallible `first` and `last`, `len`, `as_slice`, `iter`, `IntoIterator` for both `NonEmptyVec<T>` and `&NonEmptyVec<T>`, and `into_vec`. Also a `max` method that returns `&T` (not `Option`) when `T: Ord`.

<details>
<summary>Hint</summary>

Store a `Vec<T>` and keep `len() >= 1` as the invariant. `first` can use `&self.0[0]` safely because no public method can empty the vector. For `IntoIterator for &'a NonEmptyVec<T>`, the item type is `&'a T` and the iterator is `std::slice::Iter<'a, T>`. A non-empty `max` can `expect` on `iter().max()` with a message naming the invariant.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 4 [Level 4]: `NonEmptyVec` without `Deref`.
pub mod non_empty {
    /// A vector that always holds at least one element. It does not implement
    /// `Deref`, so `clear`, `truncate` and `drain` are not reachable:
    ///
    /// ```compile_fail,E0599
    /// use patterns_01_newtype::exercises::non_empty::NonEmptyVec;
    /// let mut v = NonEmptyVec::new(1);
    /// v.clear(); // no method named `clear`
    /// ```
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NonEmptyVec<T>(Vec<T>); // invariant: len() >= 1

    impl<T> NonEmptyVec<T> {
        pub fn new(first: T) -> Self {
            NonEmptyVec(vec![first])
        }

        pub fn push(&mut self, x: T) {
            self.0.push(x);
        }

        /// Removes and returns the last element, but never the only one:
        /// returns `None` when one element is left.
        pub fn pop(&mut self) -> Option<T> {
            if self.0.len() > 1 { self.0.pop() } else { None }
        }

        pub fn first(&self) -> &T {
            &self.0[0]
        }

        pub fn last(&self) -> &T {
            &self.0[self.0.len() - 1]
        }

        // No `is_empty`: it would always return false.
        #[allow(clippy::len_without_is_empty)]
        pub fn len(&self) -> usize {
            self.0.len()
        }

        pub fn as_slice(&self) -> &[T] {
            &self.0
        }

        pub fn iter(&self) -> std::slice::Iter<'_, T> {
            self.0.iter()
        }

        pub fn into_vec(self) -> Vec<T> {
            self.0
        }
    }

    impl<T: Ord> NonEmptyVec<T> {
        /// The largest element. No `Option`: the vector is never empty.
        pub fn max(&self) -> &T {
            self.0.iter().max().expect("invariant: non-empty")
        }
    }

    impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
        /// The (empty) input vector, handed back.
        type Error = Vec<T>;
        fn try_from(v: Vec<T>) -> Result<Self, Vec<T>> {
            if v.is_empty() {
                Err(v)
            } else {
                Ok(NonEmptyVec(v))
            }
        }
    }

    impl<T> IntoIterator for NonEmptyVec<T> {
        type Item = T;
        type IntoIter = std::vec::IntoIter<T>;
        fn into_iter(self) -> Self::IntoIter {
            self.0.into_iter()
        }
    }

    impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
        type Item = &'a T;
        type IntoIter = std::slice::Iter<'a, T>;
        fn into_iter(self) -> Self::IntoIter {
            self.0.iter()
        }
    }
}
```

▶ Checked by `cargo test -p patterns-01-newtype --features solutions`: this is module `non_empty` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

Each delegated method was chosen on purpose, and none of them can empty the vector, so `first`, `last` and `max` can return plain references. The two `IntoIterator` impls give back what `Deref` would have pretended to give (`for` loops), without leaking `clear`, `truncate` or `drain`. Returning the input vector as the `TryFrom` error is the std convention (compare `String::from_utf8` giving back the bytes).

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Definition:** a one-field struct that gives an existing representation a new nominal type. Zero runtime cost; all costs are in source code.
- **Layout:** default layout is unspecified. Use `#[repr(transparent)]` for FFI and for pointer casts between `&[Wrapper]` and `&[Inner]`.
- **Type safety:** newtypes separate concepts (units, IDs), not roles. Same-typed parameters can still be swapped; name them with a struct or builder.
- **Orphan rule:** wrap a foreign type to implement a foreign trait. Prefer borrowed adapters (`Joined<'a, T>`, `path.display()`) for formatting.
- **Invariants:** private field + constructor returning `Result` (or `TryFrom`/`FromStr`). The module is the trust boundary; derives like `Default` and `Deserialize` are inside it.
- **Delegation:** start from nothing and add back derives, conversions, `AsRef`, `Borrow` (only if Eq/Hash/Ord agree), `Display`/`FromStr`, and dimensionally valid operators.
- **Deref:** only for smart pointers or read-only views that cannot break the invariant. Never `DerefMut` on a type with an invariant. Trait bounds do not follow `Deref`.
- **Phantom IDs:** `Id<T>` with `PhantomData<fn() -> T>` and hand-written impls, because derive bounds every type parameter.

| Situation | Reach for | Why |
|---|---|---|
| Numbers in different units | `struct Meters(f64)` + `From` between units | Conversion lives in one place; mixing is E0308. |
| Many entity ID types | `Id<T>` with `PhantomData<fn() -> T>`, manual impls | One implementation, distinct types, no bogus bounds or auto-trait loss. |
| Input that must be valid | Private field, `parse`/`TryFrom` returning `Result` | Validate once; the type is the proof afterwards. |
| Foreign trait on foreign type | Local wrapper or borrowed adapter | Satisfies the orphan rule. |
| Map key looked up by `&str` | `Borrow<str>` | Zero-allocation lookups, if Eq/Hash agree with `str`. |
| Pass across FFI or cast slices | `#[repr(transparent)]` | Guarantees layout and ABI of the inner field. |
| Different trait behaviour | `Reverse`, `Wrapping`, `Saturating` (pub field) | No invariant, just different impls. |
| `Option` of an ID without extra bytes | Wrap `NonZero<u64>` | The niche passes through the newtype. |
| Just a shorter name | `type` alias | Interchangeable by design; no new type. |

**Quiz:** Last one: `f64` is `Copy`. What happens here?

```rust
struct Meters(f64);

fn main() {
    let a = Meters(1.0);
    let b = a;
    println!("{} {}", a.0, b.0);
}
```

- **A.** Prints `1 1`: a newtype over a `Copy` type is `Copy`
- **B.** Compile error E0382: borrow of moved value `a`
- **C.** Compile error E0599: no field `0` on moved value

<details>
<summary>Answer</summary>

**B.** Compile error E0382: borrow of moved value `a`

Right. A newtype inherits nothing from its field, not even `Copy`. `let b = a` moves, and reading `a.0` afterwards is E0382. Add `#[derive(Clone, Copy)]` if copying is meant to be part of the type's contract.

▶ Must fail with E0382: [snippets/s10_quiz_newtype_is_not_copy.rs](snippets/s10_quiz_newtype_is_not_copy.rs)

</details>

---

Further reading: [Rust Design Patterns book](https://rust-unofficial.github.io/patterns/) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) · [Reference: type layout and repr(transparent)](https://doc.rust-lang.org/reference/type-layout.html) · [Rustonomicon: alternative representations](https://doc.rust-lang.org/nomicon/other-reprs.html) · [Rustonomicon: PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html) · [std::borrow::Borrow](https://doc.rust-lang.org/std/borrow/trait.Borrow.html) · [std::num::NonZero](https://doc.rust-lang.org/std/num/struct.NonZero.html) · [Reference: orphan rules](https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Builder](../02-builder/README.md)
