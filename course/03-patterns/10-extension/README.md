*Rust Design Patterns · Deep dive 10 of 13*

# Extension and sealed traits

Two small trait tricks carry a surprising share of the Rust ecosystem's API design. Extension traits let you add methods to types you don't own (`str`, `Option`, every `Iterator`), which is how itertools, futures' `StreamExt`, tokio's `AsyncReadExt` and anyhow's `Context` work. Sealed traits do the opposite: they let downstream code use a public trait while forbidding it to implement the trait, so you can keep evolving it. This page covers both, plus the method resolution rules that decide which method a call actually hits, the future-compatibility hazards, and preludes. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is a Cargo package, `patterns-10-extension`, in this directory.

- Every runnable code block is a program in [`examples/`](examples/). Each block is followed by a line like `▶ Run: cargo run -p patterns-10-extension --example s02_blanket_iter_ext`.
- Every block that is meant to fail to compile (or to compile with a warning) is in [`snippets/`](snippets/), with the error or warning it must produce in its header. Each such block is followed by a `▶ Must fail with ...` or `▶ Compiles with a warning` link.
- The exercises of section 9 are real code: write your answers in [`src/exercises.rs`](src/exercises.rs) and run `cargo test -p patterns-10-extension`. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p patterns-10-extension --features solutions`).
- `cargo xtask check course/03-patterns/10-extension` builds everything, runs every example and checks its output, checks that every snippet fails (or warns) as expected, and runs the tests against the solutions.

**Sections:** [1 · Extension traits](#s1) · [2 · Blanket over Iterator](#s2) · [3 · Method resolution](#s3) · [4 · Context on Result](#s4) · [5 · Sealed traits](#s5) · [6 · Sealed methods](#s6) · [7 · Preludes](#s7) · [8 · Design guidelines](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## Extension traits: methods on types you don't own

You can only write an inherent `impl` block for a type defined in your own crate. Try it on a primitive and rustc refuses, and its help line already names the pattern this page is about:

```rust
impl str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

fn main() {}
```

```text
error[E0390]: cannot define inherent `impl` for primitive types
 --> src/main.rs:1:1
  |
1 | impl str {
  | ^^^^^^^^
  |
  = help: consider using an extension trait instead
```

▶ Must fail with E0390: [snippets/s01_inherent_impl_on_str.rs](snippets/s01_inherent_impl_on_str.rs)

For a non-primitive foreign type such as `Vec<u8>` the code is E0116 ("cannot define inherent `impl` for a type outside of the crate where the type is defined") and the help suggests "defining a trait and implementing it for the type or using a newtype wrapper". The newtype deep dive covered the second option. The first is the extension trait: declare a trait in your crate, implement it for the foreign type, and callers get method syntax as if the type had grown new methods. The orphan rule allows this because the trait is local.

```rust
pub trait StrExt {
    fn shout(&self) -> String;
    fn word_count(&self) -> usize;
}

impl StrExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
}

pub trait VecExt<T> {
    /// Pushes `x` unless an equal element is already present.
    fn push_unique(&mut self, x: T) -> bool;
}

impl<T: PartialEq> VecExt<T> for Vec<T> {
    fn push_unique(&mut self, x: T) -> bool {
        if self.contains(&x) {
            false
        } else {
            self.push(x);
            true
        }
    }
}

pub trait OptionExt<T> {
    fn ok_or_msg(self, msg: &str) -> Result<T, String>;
}

impl<T> OptionExt<T> for Option<T> {
    fn ok_or_msg(self, msg: &str) -> Result<T, String> {
        self.ok_or_else(|| msg.to_string())
    }
}

pub trait ResultExt<T> {
    /// Prints the error and turns it into None.
    fn log_err(self) -> Option<T>;
}

impl<T, E: std::fmt::Display> ResultExt<T> for Result<T, E> {
    fn log_err(self) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(e) => {
                println!("error: {e}");
                None
            }
        }
    }
}

fn main() {
    println!("{}", "hello".shout()); // HELLO!
    let owned = String::from("two words");
    println!("{}", owned.word_count()); // 2: String auto-derefs to str
    let mut tags = vec!["rust"];
    println!("{}", tags.push_unique("rust")); // false
    println!("{}", tags.push_unique("wasm")); // true
    println!("{:?}", None::<u8>.ok_or_msg("empty")); // Err("empty")
    let n = "12x".parse::<i32>().log_err(); // error: invalid digit found in string
    println!("{n:?}"); // None
}
```

▶ Run: `cargo run -p patterns-10-extension --example s01_ext_traits_on_std_types`

Notice the targets. `impl StrExt for str` (the unsized type, not `&str`) means `"hello".shout()` works through auto-ref and `String` works through auto-deref, exactly like the inherent `str` methods. Generic targets like `Option<T>` and `Result<T, E>` put the type parameters on the trait (`OptionExt<T>`) so method signatures can mention them. Bounds that only some methods need can go on the `impl` (as with `T: PartialEq` above) or on individual methods.

### The naming convention

The convention, set down in RFC 445 and followed across the ecosystem, is `FooExt` for a trait that extends `Foo`: `std::os::unix::fs::PermissionsExt` extends `std::fs::Permissions` with Unix mode bits, `std::os::unix::process::CommandExt` adds `uid` and `exec` to `Command`, futures has `StreamExt` and `FutureExt`, tokio has `AsyncReadExt` and `AsyncWriteExt`, byteorder has `ReadBytesExt`. Itertools is the famous exception: its extension trait is just called `Itertools`. The suffix tells readers two things at the import site: this trait exists for its methods, and it is probably implemented for something you did not write.

### The trait must be in scope

Trait methods only participate in method-call syntax when the trait is in scope. That is the price of the pattern: forget the `use` and the method simply does not exist.

```rust
mod text {
    pub trait StrExt {
        fn shout(&self) -> String;
    }

    impl StrExt for str {
        fn shout(&self) -> String {
            format!("{}!", self.to_uppercase())
        }
    }
}

fn main() {
    println!("{}", "hi".shout());
}
```

```text
error[E0599]: no method named `shout` found for reference `&'static str` in the current scope
  --> src/main.rs:14:25
   |
14 |     println!("{}", "hi".shout());
   |                         ^^^^^ method not found in `&'static str`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `StrExt` which provides `shout` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::text::StrExt;
   |
```

▶ Must fail with E0599: [snippets/s01_trait_not_in_scope.rs](snippets/s01_trait_not_in_scope.rs)

The fix is `use crate::text::StrExt;`, or `use crate::text::StrExt as _;` if you only want the methods and not the name (more on that in the preludes section). Fully qualified calls such as `text::StrExt::shout("hi")` work without any import, because the path names the trait directly.

**Quiz:** This trait is implemented for `&str` instead of `str`. What happens?

```rust
trait StrExt {
    fn shout(&self) -> String;
}

impl StrExt for &str {
    fn shout(&self) -> String {
        self.to_uppercase()
    }
}

fn main() {
    println!("{}", "hi".shout());
    let owned = String::from("yo");
    println!("{}", owned.shout());
}
```

▶ Must fail with E0599: [snippets/quiz_s01_impl_for_ref_str.rs](snippets/quiz_s01_impl_for_ref_str.rs)

- **A.** It prints `HI` then `YO`
- **B.** E0599 on `owned.shout()`: no method named `shout` found for struct `String`
- **C.** E0599 on both calls

<details>
<summary>Answer</summary>

**B.** E0599 on `owned.shout()`: no method named `shout` found for struct `String`

Right. With `Self = &str` the method's receiver type is `&&str`. For `"hi"` (an `&str`) auto-ref produces `&&str`, so it works. A `String` auto-derefs to `str`, never to `&str`, so no candidate receiver matches. Implement for `str` and both calls work.

</details>

**Quiz:** The trait is imported with an underscore. Does the method call compile?

```rust
mod text {
    pub trait StrExt {
        fn shout(&self) -> String;
    }

    impl StrExt for str {
        fn shout(&self) -> String {
            format!("{}!", self.to_uppercase())
        }
    }
}

use text::StrExt as _;

fn main() {
    println!("{}", "quiet".shout());
}
```

▶ Run: `cargo run -p patterns-10-extension --example quiz_s01_underscore_import`

- **A.** Yes, it prints `QUIET!`
- **B.** No, E0599: `as _` imports nothing usable
- **C.** No, E0412: cannot find trait `_`

<details>
<summary>Answer</summary>

**A.** Yes, it prints `QUIET!`

Right. An underscore import brings the trait into scope for method resolution without binding its name. That is the idiomatic way to import a trait you only want for its methods, and it avoids clashes with other items called `StrExt`.

</details>

<a id="s2"></a>

## Blanket extension traits over a trait

The most powerful form extends not one type but every implementor of a trait. Make the base trait a supertrait, give every method a default body, and add a single blanket impl. This is the itertools shape: `Itertools: Iterator` plus `impl<T: Iterator + ?Sized> Itertools for T {}`.

```rust
use std::collections::BTreeMap;

/// Adapter returned by `every_nth`, like std's Map or Filter.
pub struct EveryNth<I> {
    iter: I,
    n: usize,
    first: bool,
}

impl<I: Iterator> Iterator for EveryNth<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        if self.first {
            self.first = false;
            self.iter.next()
        } else {
            self.iter.nth(self.n - 1)
        }
    }
}

pub trait IterExt: Iterator {
    fn every_nth(self, n: usize) -> EveryNth<Self>
    where
        Self: Sized,
    {
        assert!(n > 0, "every_nth(0) makes no sense");
        EveryNth { iter: self, n, first: true }
    }

    fn counts(self) -> BTreeMap<Self::Item, usize>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        let mut map = BTreeMap::new();
        for item in self {
            *map.entry(item).or_insert(0) += 1;
        }
        map
    }

    // Takes &mut self, so it needs no Sized bound and works on dyn Iterator.
    fn next_two(&mut self) -> Option<(Self::Item, Self::Item)> {
        let a = self.next()?;
        let b = self.next()?;
        Some((a, b))
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

fn main() {
    let v: Vec<u32> = (1..=10).every_nth(3).collect();
    println!("{v:?}"); // [1, 4, 7, 10]

    let c = "mississippi".chars().counts();
    println!("{c:?}"); // {'i': 4, 'm': 1, 'p': 2, 's': 4}

    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(5..9);
    println!("{:?}", boxed.next_two()); // Some((5, 6))
    let dynref: &mut dyn Iterator<Item = u32> = &mut boxed;
    println!("{:?}", dynref.next_two()); // Some((7, 8))
}
```

▶ Run: `cargo run -p patterns-10-extension --example s02_blanket_iter_ext`

Three details make this work well:

- **Adapter structs.** Lazy combinators return a named struct that implements `Iterator` itself, just as std's `map` returns `Map<Self, F>`. Returning `impl Iterator` from a trait method also works on current Rust, but a named type can be stored in fields, gets its own `Clone`/`Debug`/`DoubleEndedIterator` impls, and shows up in docs.
- **`where Self: Sized` on by-value methods.** A method that takes `self` or returns `EveryNth<Self>` needs `Self` to be sized. Putting the bound on the method rather than the trait keeps the trait usable with unsized implementors such as `dyn Iterator`, and exempts those methods from the dyn-compatibility rules. This is exactly how `Iterator::map` is declared.
- **`?Sized` on the blanket impl.** It makes `dyn Iterator<Item = u32>` itself an `IterExt`, which is why `dynref.next_two()` resolves directly. The by-value methods still work on `Box<dyn Iterator>` because the box is a sized iterator.

**Quiz:** The `where Self: Sized` bound was left off. What happens?

```rust
pub struct EveryNth<I> {
    iter: I,
    n: usize,
}

pub trait IterExt: Iterator {
    fn every_nth(self, n: usize) -> EveryNth<Self> {
        EveryNth { iter: self, n }
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

fn main() {}
```

▶ Must fail with E0277: [snippets/quiz_s02_missing_self_sized.rs](snippets/quiz_s02_missing_self_sized.rs)

- **A.** It compiles; `Sized` is implied for `Self` in traits
- **B.** E0277: the size for values of type `Self` cannot be known at compilation time
- **C.** E0038: the trait `IterExt` is not dyn compatible

<details>
<summary>Answer</summary>

**B.** E0277: the size for values of type `Self` cannot be known at compilation time

Right. `Self` is the one type parameter that is *not* implicitly `Sized` inside a trait. `EveryNth<Self>` needs a sized parameter and the default body moves `self` by value, so rustc reports E0277 and suggests adding `where Self: Sized`.

</details>

### Splitting a trait into a core and an Ext

The same move works on your own traits. Keep the base trait minimal (the one or two methods an implementor must write), and put every convenience combinator into an `Ext` trait with a blanket impl. futures splits `Stream` from `StreamExt`, tower splits `Service` from `ServiceExt`.

```rust
pub trait Handler {
    fn handle(&self, req: &str) -> String;
}

pub struct Prefixed<H> {
    inner: H,
    prefix: &'static str,
}

impl<H: Handler> Handler for Prefixed<H> {
    fn handle(&self, req: &str) -> String {
        format!("{}{}", self.prefix, self.inner.handle(req))
    }
}

pub trait HandlerExt: Handler {
    fn prefixed(self, prefix: &'static str) -> Prefixed<Self>
    where
        Self: Sized,
    {
        Prefixed { inner: self, prefix }
    }
}

impl<H: Handler + ?Sized> HandlerExt for H {}

struct Echo;

impl Handler for Echo {
    fn handle(&self, req: &str) -> String {
        req.to_string()
    }
}

fn main() {
    let h = Echo.prefixed("[a] ").prefixed("[b] ");
    println!("{}", h.handle("hi")); // [b] [a] hi

    let all: Vec<Box<dyn Handler>> = vec![Box::new(Echo), Box::new(Echo.prefixed("> "))];
    for x in &all {
        println!("{}", x.handle("ping")); // ping, then > ping
    }
}
```

▶ Run: `cargo run -p patterns-10-extension --example s02_handler_ext_split`

The split buys three things. The base trait stays trivially implementable and dyn-compatible no matter how many generic combinators you add. Implementors cannot override the combinators, so every `Handler` behaves the same under `prefixed`. And adding a combinator to the `Ext` trait is a non-event for implementors, because nobody else implements it.

**Quiz:** An implementor tries to provide its own, faster `tally`. What happens?

```rust
trait IterExt: Iterator {
    fn tally(self) -> usize
    where
        Self: Sized,
    {
        self.count()
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

struct Countdown(usize);

impl Iterator for Countdown {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl IterExt for Countdown {
    fn tally(self) -> usize {
        self.0
    }
}

fn main() {}
```

▶ Must fail with E0119: [snippets/quiz_s02_override_blanket_method.rs](snippets/quiz_s02_override_blanket_method.rs)

- **A.** It compiles; the specific impl overrides the blanket one
- **B.** E0119: conflicting implementations of trait `IterExt` for type `Countdown`
- **C.** E0117: only traits defined in the current crate can be implemented

<details>
<summary>Answer</summary>

**B.** E0119: conflicting implementations of trait `IterExt` for type `Countdown`

Right. The blanket impl already covers `Countdown` because it is an `Iterator`, and stable Rust has no specialization, so a second impl overlaps. That is a feature of the pattern: blanket Ext methods are not customization points. If implementors should be able to override something, put it in the base trait with a default body (like `Iterator::size_hint`).

</details>

<a id="s3"></a>

## Method resolution and name conflicts

An extension trait only adds methods if the call actually resolves to them. The rule for `recv.method()` is: build the deref chain of the receiver's type (`T`, `*T`, `**T`, and finally an unsizing step for arrays). For each type `U` in that chain, try the receiver types `U`, `&U`, `&mut U` in that order. At each candidate receiver type, inherent methods are checked first, then methods of traits in scope. The first candidate receiver type that finds anything wins; two trait methods found at the same step is an ambiguity error.

The everyday consequence: an inherent method beats a trait method with the same name and receiver. You can still reach the trait's version with a path call.

```rust
struct Meters(f64);

impl Meters {
    fn describe(&self) -> String {
        format!("inherent {}", self.0)
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for Meters {
    fn describe(&self) -> String {
        format!("trait {}", self.0)
    }
}

fn main() {
    let m = Meters(1.5);
    println!("{}", m.describe()); // inherent 1.5
    println!("{}", Describe::describe(&m)); // trait 1.5
    println!("{}", <Meters as Describe>::describe(&m)); // trait 1.5
}
```

▶ Run: `cargo run -p patterns-10-extension --example s03_inherent_beats_trait`

`Trait::method(&x)` names the trait and lets inference pick the impl; `<Type as Trait>::method(&x)` names both and is the fully qualified form you need when the type can't be inferred (associated functions without `self`, for example).

**Quiz:** Same name, but the trait method takes `self` by value while the inherent one takes `&self`. What does this print?

```rust
#[derive(Clone, Copy)]
struct Meters(f64);

impl Meters {
    fn label(&self) -> String {
        format!("inherent {}", self.0)
    }
}

trait Label {
    fn label(self) -> String;
}

impl Label for Meters {
    fn label(self) -> String {
        format!("trait {}", self.0)
    }
}

fn main() {
    let m = Meters(2.5);
    println!("{}", m.label());
    println!("{}", (&m).label());
}
```

▶ Run: `cargo run -p patterns-10-extension --example quiz_s03_by_value_trait_method_first`

- **A.** `inherent 2.5` twice: inherent methods always win
- **B.** `trait 2.5` then `inherent 2.5`
- **C.** E0034: multiple applicable items in scope

<details>
<summary>Answer</summary>

**B.** `trait 2.5` then `inherent 2.5`

Right. "Inherent first" only applies within one candidate receiver type. For `m.label()` the first candidate is `Meters` by value, and only the trait method takes `Meters`, so it wins before auto-ref ever produces `&Meters`. For `(&m).label()` the first candidate is `&Meters`, where the inherent method matches.

</details>

### Two traits, one name: E0034

When two traits in scope both provide a method of the same name for the same receiver step, rustc refuses to guess:

```rust
trait Json {
    fn render(&self) -> String;
}

trait Yaml {
    fn render(&self) -> String;
}

struct Point;

impl Json for Point {
    fn render(&self) -> String {
        "{}".into()
    }
}

impl Yaml for Point {
    fn render(&self) -> String {
        "---".into()
    }
}

fn main() {
    let p = Point;
    println!("{}", p.render());
}
```

```text
error[E0034]: multiple applicable items in scope
  --> src/main.rs:25:22
   |
25 |     println!("{}", p.render());
   |                      ^^^^^^ multiple `render` found
   |
note: candidate #1 is defined in an impl of the trait `Json` for the type `Point`
...
help: disambiguate the method for candidate #1
   |
25 -     println!("{}", p.render());
25 +     println!("{}", Json::render(&p));
   |
```

▶ Must fail with E0034: [snippets/s03_two_traits_one_name.rs](snippets/s03_two_traits_one_name.rs)

The fix at the call site is a path call (`Json::render(&p)`), or narrowing imports so only one of the traits is in scope in that module. Note what this means for library authors: *you* did nothing wrong by naming a method `render`, but a user who imports your extension trait next to someone else's gets an error that neither crate can fix.

### The future-std hazard

The nastiest conflicts appear when std adds a method that your extension trait already provides. The standard case study is `intersperse`. Itertools has offered `Itertools::intersperse` for years. Std then added an unstable `Iterator::intersperse`; an attempt to stabilize it was reverted because it would have broken the many crates calling the itertools method, and as of rustc 1.97 it is still unstable. While a std method is unstable, rustc picks your trait's method on stable and emits a future-compatibility lint:

```rust
trait IterExt: Iterator {
    fn intersperse(self, sep: Self::Item) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Clone,
    {
        let mut out = Vec::new();
        for (i, x) in self.enumerate() {
            if i > 0 {
                out.push(sep.clone());
            }
            out.push(x);
        }
        out
    }
}

impl<I: Iterator> IterExt for I {}

fn main() {
    let v = [1, 2, 3].into_iter().intersperse(0);
    println!("{v:?}"); // [1, 0, 2, 0, 3]
}
```

```text
warning: a method with this name may be added to the standard library in the future
  --> src/main.rs:21:35
   |
21 |     let v = [1, 2, 3].into_iter().intersperse(0);
   |                                   ^^^^^^^^^^^
   |
   = help: call with fully qualified syntax `IterExt::intersperse(...)` to keep using the current method
   = warning: once this associated item is added to the standard library, the ambiguity may cause an error or change in behavior!
   = note: for more information, see issue #48919 <https://github.com/rust-lang/rust/issues/48919>
   = note: `#[warn(unstable_name_collisions)]` (part of `#[warn(future_incompatible)]`) on by default
```

▶ Run: `cargo run -p patterns-10-extension --example s03_unstable_name_collision`

▶ Compiles with a warning: [snippets/s03_unstable_name_collision_warning.rs](snippets/s03_unstable_name_collision_warning.rs)

Once such a method becomes stable, both `Iterator` (always in scope through the prelude) and your trait offer it at the same step, and every by-method call in downstream code becomes E0034. Work on "supertrait item shadowing" aims to make the subtrait's method win in exactly this `IterExt: Iterator` situation, but on stable rustc 1.97 the ambiguity is still an error, as the next quiz shows. If std adds an *inherent* method instead, there is no error at all: the inherent method silently wins.

**Quiz:** Std later gained an inherent `str::trim_ascii`. An older extension trait provides a method with the same name. What does this print?

```rust
trait StrExt {
    fn trim_ascii(&self) -> String;
}

impl StrExt for str {
    fn trim_ascii(&self) -> String {
        format!("[{}]", self.trim())
    }
}

fn main() {
    println!("{:?}", "  hi  ".trim_ascii());
}
```

▶ Run: `cargo run -p patterns-10-extension --example quiz_s03_new_inherent_std_method`

▶ Compiles with a warning: [snippets/quiz_s03_new_inherent_std_method_warning.rs](snippets/quiz_s03_new_inherent_std_method_warning.rs)

- **A.** `"[hi]"`
- **B.** `"hi"`, with a warning that trait `StrExt` is never used
- **C.** E0034: multiple applicable items in scope

<details>
<summary>Answer</summary>

**B.** `"hi"`, with a warning that trait `StrExt` is never used

Right. The inherent `str::trim_ascii` is found first, returns `&str`, and the extension method is never called. The only hint is the dead-code warning, and in a library where the trait is `pub` you would not even get that. Behaviour changed with a toolchain upgrade and nothing failed to compile.

</details>

**Quiz:** This extension trait re-implements a method that std's `Iterator` already has. What happens?

```rust
trait MyIter: Iterator {
    fn count(self) -> usize
    where
        Self: Sized,
    {
        42
    }
}

impl<I: Iterator> MyIter for I {}

fn main() {
    println!("{}", [1, 2].iter().count());
}
```

▶ Must fail with E0034: [snippets/quiz_s03_shadow_iterator_count.rs](snippets/quiz_s03_shadow_iterator_count.rs)

- **A.** Prints `42`: the subtrait's method shadows the supertrait's
- **B.** Prints `2`: std's method always wins
- **C.** E0034: multiple applicable items in scope

<details>
<summary>Answer</summary>

**C.** E0034: multiple applicable items in scope

Right. Both `Iterator::count` and `MyIter::count` take `self` by value at the same step, so rustc reports E0034 and suggests `MyIter::count(...)` or `Iterator::count(...)`. This is what every itertools user would see on `.intersperse()` if `Iterator::intersperse` were stabilized today.

</details>

Practical defences: give extension methods distinctive names (itertools uses names like `collect_vec` and `sorted_by_key` that std is unlikely to take); avoid generic names on very common types; inside your own library, call your extension methods with path syntax where a future collision would be costly; and treat `unstable_name_collisions` warnings as a to-do item, not noise.

<a id="s4"></a>

## Extension traits on Result and Option: adding context

The most widely used extension trait in application code is anyhow's `Context`, which adds `.context(...)` and `.with_context(|| ...)` to `Result` and `Option`. You can build the same ergonomics on your own error type with std only. The pieces are an error type that carries a message and an optional source, an extension trait implemented for `Result<T, E>` and `Option<T>`, and targeted `From` impls so plain `?` still works.

```rust
use std::collections::HashMap;
use std::error::Error as StdError;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
pub struct AppError {
    msg: String,
    source: Option<Box<dyn StdError + Send + Sync + 'static>>,
}

impl AppError {
    pub fn msg(msg: impl Into<String>) -> Self {
        AppError { msg: msg.into(), source: None }
    }

    /// The whole chain on one line: "outer: inner: root".
    pub fn report(&self) -> String {
        let mut out = self.msg.clone();
        let mut cur = StdError::source(self);
        while let Some(e) = cur {
            out.push_str(": ");
            out.push_str(&e.to_string());
            cur = e.source();
        }
        out
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg) // only this layer; source() exposes the rest
    }
}

impl StdError for AppError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_deref().map(|e| e as &(dyn StdError + 'static))
    }
}

// Plain `?` on a ParseIntError still works, with a generic message.
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError { msg: "invalid number".into(), source: Some(Box::new(e)) }
    }
}

pub trait Context<T> {
    fn context(self, msg: &str) -> Result<T, AppError>;
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, AppError>;
}

impl<T, E> Context<T> for Result<T, E>
where
    E: StdError + Send + Sync + 'static,
{
    fn context(self, msg: &str) -> Result<T, AppError> {
        self.map_err(|e| AppError { msg: msg.to_string(), source: Some(Box::new(e)) })
    }
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, AppError> {
        self.map_err(|e| AppError { msg: f(), source: Some(Box::new(e)) })
    }
}

impl<T> Context<T> for Option<T> {
    fn context(self, msg: &str) -> Result<T, AppError> {
        self.ok_or_else(|| AppError::msg(msg))
    }
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, AppError> {
        self.ok_or_else(|| AppError::msg(f()))
    }
}

fn parse_port(raw: &str) -> Result<u16, AppError> {
    let port: u16 = raw.trim().parse()?; // uses From<ParseIntError>
    if port == 0 {
        return Err(AppError::msg("port 0 is reserved"));
    }
    Ok(port)
}

fn port_from(env: &HashMap<&str, &str>, key: &str) -> Result<u16, AppError> {
    let raw = env.get(key).with_context(|| format!("{key} is not set"))?;
    parse_port(raw).with_context(|| format!("reading {key}"))
}

fn main() {
    let env = HashMap::from([("PORT", "80x"), ("ADMIN_PORT", "9000"), ("ZERO", "0")]);
    for key in ["ADMIN_PORT", "PORT", "DEBUG_PORT", "ZERO"] {
        match port_from(&env, key) {
            Ok(p) => println!("{key} = {p}"),
            Err(e) => println!("{}", e.report()),
        }
    }
}
```

```text
ADMIN_PORT = 9000
reading PORT: invalid number: invalid digit found in string
DEBUG_PORT is not set
reading ZERO: port 0 is reserved
```

▶ Run: `cargo run -p patterns-10-extension --example s04_context_extension`

Points worth noticing:

- **One trait, two impls, no overlap.** `Result<T, E>` and `Option<T>` are different type constructors, so coherence is happy. Because `AppError` itself implements `Error + Send + Sync`, the `Result` impl also covers `Result<T, AppError>`, which is why `parse_port(raw).with_context(...)` nests contexts for free.
- **`with_context` takes a closure** so the `format!` only runs on the error path, the same reason std has both `ok_or` and `ok_or_else`.
- **Display shows one layer.** The common convention for error types is that `Display` describes only this layer and `source()` exposes the cause, so a reporter that walks the chain does not print the same text twice.
- **Context and `From` are complementary.** `From` impls make bare `?` work for the conversions you anticipated; `.context()` covers everything else and adds the "what was I doing" message that `From` cannot know.

**Quiz:** `AppError` only has `From<ParseIntError>`. What happens here?

```rust
use std::num::ParseIntError;

#[derive(Debug)]
struct AppError(String);

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError(e.to_string())
    }
}

fn load(path: &str) -> Result<u16, AppError> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.trim().parse()?)
}

fn main() {
    let _ = load("port.txt");
}
```

▶ Must fail with E0277: [snippets/quiz_s04_question_mark_no_from.rs](snippets/quiz_s04_question_mark_no_from.rs)

- **A.** It compiles; `?` boxes unknown errors automatically
- **B.** E0277: `?` couldn't convert the error to `AppError`
- **C.** E0308: mismatched types

<details>
<summary>Answer</summary>

**B.** E0277: `?` couldn't convert the error to `AppError`

Right. `?` calls `From::from` on the error, and there is no `From<std::io::Error> for AppError`. rustc says "the trait `From<std::io::Error>` is not implemented for `AppError`" and points out that `From<ParseIntError>` is. Either add that impl or write `read_to_string(path).context("reading port file")?` with a context extension.

</details>

**Quiz:** To avoid writing one `From` per error type, you try a blanket impl. What happens?

```rust
use std::fmt;

#[derive(Debug)]
struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl<E: std::error::Error> From<E> for Error {
    fn from(e: E) -> Self {
        Error(e.to_string())
    }
}

fn main() {}
```

▶ Must fail with E0119: [snippets/quiz_s04_blanket_from_conflict.rs](snippets/quiz_s04_blanket_from_conflict.rs)

- **A.** E0119: conflicting implementations of trait `From<Error>` for type `Error`
- **B.** E0210: type parameter `E` must be used as the type parameter for some local type
- **C.** It compiles, and every error now converts with `?`

<details>
<summary>Answer</summary>

**A.** E0119: conflicting implementations of trait `From<Error>` for type `Error`

Right. Because `Error` implements `std::error::Error`, the blanket impl includes `From<Error> for Error`, which collides with core's reflexive `impl<T> From<T> for T`. This is precisely why `anyhow::Error` does *not* implement `std::error::Error`: that choice is what lets it have a blanket `From`. With your own type you must pick one: implement `Error` (and use targeted `From` impls plus a context extension), or have the blanket `From`.

</details>

<a id="s5"></a>

## Sealed traits: usable, not implementable

A public trait is a promise in two directions. Callers rely on its methods existing, and implementors rely on its set of required methods staying the same. The second promise is the expensive one: adding a required method breaks every downstream impl, and even adding a defaulted method can create the E0034 ambiguities from section 3. If a trait exists to describe a closed set of types that *you* provide (formats, backends, marker types for a typestate API), you can make it impossible for anyone else to implement. That is a sealed trait:

```rust
pub mod formats {
    mod private {
        pub trait Sealed {}
    }

    /// An output format. This trait is sealed: it cannot be implemented
    /// outside this module (in a real crate: outside this crate).
    pub trait Format: private::Sealed {
        fn extension(&self) -> &'static str;
        fn render(&self, rows: &[(&str, i64)]) -> String;
    }

    pub struct Json;
    pub struct Csv;

    impl private::Sealed for Json {}
    impl private::Sealed for Csv {}

    impl Format for Json {
        fn extension(&self) -> &'static str {
            "json"
        }
        fn render(&self, rows: &[(&str, i64)]) -> String {
            let body: Vec<String> = rows.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
            format!("{{{}}}", body.join(","))
        }
    }

    impl Format for Csv {
        fn extension(&self) -> &'static str {
            "csv"
        }
        fn render(&self, rows: &[(&str, i64)]) -> String {
            let lines: Vec<String> = rows.iter().map(|(k, v)| format!("{k},{v}")).collect();
            lines.join(";")
        }
    }
}

// "Downstream" code: it may use the trait freely.
use formats::{Csv, Format, Json};

fn save<F: Format + ?Sized>(f: &F, name: &str, rows: &[(&str, i64)]) -> String {
    format!("{name}.{} <- {}", f.extension(), f.render(rows))
}

fn main() {
    let rows = [("a", 1), ("b", 2)];
    let all: Vec<Box<dyn Format>> = vec![Box::new(Json), Box::new(Csv)];
    for f in &all {
        println!("{}", save(f.as_ref(), "out", &rows));
    }
}
```

```text
out.json <- {"a":1,"b":2}
out.csv <- a,1;b,2
```

▶ Run: `cargo run -p patterns-10-extension --example s05_sealed_format`

The trick has three parts. `Sealed` is declared `pub`, so it is allowed to appear as a supertrait of the public `Format` without a private-bounds warning. It lives in a private module, so no path from outside can name it. And `Format: private::Sealed` makes implementing `Sealed` a precondition of implementing `Format`. Downstream code can call methods, write `F: Format` bounds, use `dyn Format`, and even write blanket impls over `T: Format`. It just can't add a new format:

```rust
mod formats {
    mod private {
        pub trait Sealed {}
    }
    pub trait Format: private::Sealed {
        fn extension(&self) -> &'static str;
    }
    pub struct Json;
    impl private::Sealed for Json {}
    impl Format for Json {
        fn extension(&self) -> &'static str {
            "json"
        }
    }
}

struct Yaml;

impl formats::Format for Yaml {
    fn extension(&self) -> &'static str {
        "yaml"
    }
}

fn main() {}
```

```text
error[E0277]: the trait bound `Yaml: Sealed` is not satisfied
  --> src/main.rs:19:26
   |
19 | impl formats::Format for Yaml {
   |                          ^^^^ unsatisfied trait bound
   |
...
   = note: `Format` is a "sealed trait", because to implement it you also need to implement `formats::private::Sealed`, which is not accessible; this is usually done to force you to use one of the provided types that already implement it
   = help: the following type implements the trait:
             formats::Json
```

▶ Must fail with E0277: [snippets/s05_outside_impl_rejected.rs](snippets/s05_outside_impl_rejected.rs)

rustc recognizes the pattern and says so in the note. Across a real crate boundary the error is the same: the downstream crate cannot name `yourcrate::private::Sealed`, so it cannot satisfy the supertrait. Here a module boundary plays the role of the crate boundary, which is enough to show the mechanics; inside the defining crate, anything that can see `private` can still implement it.

### Why seal

- **Evolution.** Since nobody else implements the trait, you can add methods (even required ones) in a minor release. The API Guidelines list this as C-SEALED: "Sealed traits protect against downstream implementations".
- **Invariants.** Generic code inside your crate can rely on knowing every implementor, including for `unsafe` code that trusts a method's result. A trait implementable by anyone cannot be trusted that way.
- **Std does it.** The Unix extension traits such as `std::os::unix::process::CommandExt` are sealed, so std can keep adding platform methods to them. Their documentation says so explicitly, which is the other half of the pattern: rustdoc does not show the private supertrait, so state "this trait is sealed" in the trait's docs.

Semver note: removing a seal later is backwards compatible (it only permits more). Adding a seal to a trait that was previously implementable is a breaking change.

**Quiz:** Downstream code tries to implement the sealing trait itself. What happens?

```rust
mod formats {
    mod private {
        pub trait Sealed {}
    }
    pub trait Format: private::Sealed {}
}

struct Yaml;

impl formats::private::Sealed for Yaml {}
impl formats::Format for Yaml {}

fn main() {}
```

▶ Must fail with E0603: [snippets/quiz_s05_implement_sealed_directly.rs](snippets/quiz_s05_implement_sealed_directly.rs)

- **A.** It compiles, because `Sealed` is declared `pub`
- **B.** E0603: module `private` is private
- **C.** E0277: the trait bound `Yaml: Sealed` is not satisfied

<details>
<summary>Answer</summary>

**B.** E0603: module `private` is private

Right. Visibility is checked along the whole path: `Sealed` is `pub`, but the module containing it is private to `formats`, so the path `formats::private::Sealed` is rejected with E0603 (rustc adds that the trait "is not publicly re-exported"). Never re-export `Sealed` from a public module, or the seal is gone.

</details>

**Quiz:** Downstream code writes its own blanket impl over the sealed trait. What happens?

```rust
mod formats {
    mod private {
        pub trait Sealed {}
    }
    pub trait Format: private::Sealed {
        fn extension(&self) -> &'static str;
    }
    pub struct Csv;
    impl private::Sealed for Csv {}
    impl Format for Csv {
        fn extension(&self) -> &'static str {
            "csv"
        }
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl<T: formats::Format> Describe for T {
    fn describe(&self) -> String {
        format!("format .{}", self.extension())
    }
}

fn main() {
    println!("{}", formats::Csv.describe());
}
```

▶ Run: `cargo run -p patterns-10-extension --example quiz_s05_blanket_impl_over_sealed`

- **A.** Prints `format .csv`
- **B.** E0277: sealed traits cannot be used as bounds outside their crate
- **C.** E0603: `Sealed` is private, so `Format` cannot be named

<details>
<summary>Answer</summary>

**A.** Prints `format .csv`

Right. Sealing only blocks *implementing* `Format`. Naming it, using it as a bound, calling its methods (including supertrait-provided ones) and building blanket impls of your own traits over it are all fine.

</details>

### Pitfall: a crate-private supertrait

The obvious-looking alternative, a `pub(crate)` supertrait, triggers the `private_bounds` lint (before Rust 1.74 it was the hard error E0445, in every edition). Use a `pub` trait in a private module instead.

```rust
pub(crate) trait Sealed {}

pub trait Format: Sealed {}
```

```text
warning: trait `Sealed` is more private than the item `Format`
 --> src/lib.rs:3:1
  |
3 | pub trait Format: Sealed {}
  | ^^^^^^^^^^^^^^^^^^^^^^^^ trait `Format` is reachable at visibility `pub`
  |
note: but trait `Sealed` is only usable at visibility `pub(crate)`
 --> src/lib.rs:1:1
  |
1 | pub(crate) trait Sealed {}
  | ^^^^^^^^^^^^^^^^^^^^^^^
  = note: `#[warn(private_bounds)]` on by default
```

▶ Compiles with a warning: [snippets/s05_crate_private_supertrait.rs](snippets/s05_crate_private_supertrait.rs)

<a id="s6"></a>

## Partially sealed traits and sealed methods

Sometimes you want the opposite split: anyone may implement the trait, but one method is yours alone. Downstream should neither override it (it enforces an invariant) nor call it (it is an internal hook). Seal the *method* by giving it a parameter whose type downstream cannot name:

```rust
pub mod storage {
    mod private {
        pub struct Token;
    }

    pub trait Backend {
        fn name(&self) -> String;
        fn get(&self, key: &str) -> Option<String>;

        /// Sealed method: outside this module it can be neither called
        /// nor overridden, because `private::Token` cannot be named there.
        fn audit_line(&self, key: &str, _: private::Token) -> String {
            format!("[{}] get {key}", self.name())
        }
    }

    pub fn fetch<B: Backend + ?Sized>(b: &B, key: &str, log: &mut Vec<String>) -> Option<String> {
        log.push(b.audit_line(key, private::Token));
        b.get(key)
    }
}

use std::collections::HashMap;
use storage::Backend;

struct Memory(HashMap<String, String>);

impl Backend for Memory {
    fn name(&self) -> String {
        "memory".into()
    }
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
}

fn main() {
    let db = Memory(HashMap::from([("k".to_string(), "v".to_string())]));
    let mut log = Vec::new();
    println!("{:?}", storage::fetch(&db, "k", &mut log)); // Some("v")
    println!("{:?}", storage::fetch(&db, "nope", &mut log)); // None
    println!("{log:?}"); // ["[memory] get k", "[memory] get nope"]
}
```

▶ Run: `cargo run -p patterns-10-extension --example s06_sealed_method_token`

Downstream implemented `Backend` without mentioning `audit_line` at all. A call such as `db.audit_line("k", storage::private::Token)` from outside fails with E0603 (module `private` is private, with the note that the unit struct `Token` "is not publicly re-exported"), and so does an attempt to override the method, as the quiz below shows.

Keep the token unconstructible from outside: no `Default`, no public constructor, no public function that returns one. It is a zero-sized type, so passing it costs nothing at runtime.

### Supertrait sealing versus method sealing

| Technique | Who can implement / call | What you can change later |
|---|---|---|
| Supertrait seal (`Trait: private::Sealed`) | Only you implement; everyone calls every method | Add required or defaulted methods freely |
| Method seal (token parameter) | Everyone implements; only you call (or override) the sealed methods | Change sealed methods freely; add new defaulted token-taking methods. A new required public method is still breaking |
| Both | Only you implement; some methods are internal hooks | Everything, while exposing a minimal callable surface |

One caveat applies to both: adding any method, even to a sealed trait, can make a downstream call ambiguous if the caller has another trait with a same-named method in scope (section 3). Cargo's SemVer guide discusses exactly this case: adding a defaulted trait item is usually safe, but it can cause this kind of ambiguity error downstream. Sealing removes the implementor half of the problem, not the method-name half.

**Quiz:** An implementor tries to override the sealed method. What happens?

```rust
mod storage {
    mod private {
        pub struct Token;
    }
    pub trait Backend {
        fn name(&self) -> String;
        fn audit_line(&self, key: &str, _: private::Token) -> String {
            format!("[{}] get {key}", self.name())
        }
    }
}

struct Quiet;

impl storage::Backend for Quiet {
    fn name(&self) -> String {
        "quiet".into()
    }
    fn audit_line(&self, _key: &str, _: storage::private::Token) -> String {
        String::new()
    }
}

fn main() {}
```

▶ Must fail with E0603: [snippets/quiz_s06_override_sealed_method.rs](snippets/quiz_s06_override_sealed_method.rs)

- **A.** It compiles; overriding a default method is always allowed
- **B.** E0603: module `private` is private
- **C.** E0407: method `audit_line` is not a member of trait `Backend`

<details>
<summary>Answer</summary>

**B.** E0603: module `private` is private

Right. An impl must spell out the full signature, and the signature contains a type the implementor cannot name. Leaving the method out is the only option, so your default body always runs.

</details>

<a id="s7"></a>

## Preludes: putting extension traits in scope

Because extension methods need their trait in scope, crates with several of them usually ship a `prelude` module meant for glob import: `use itertools::Itertools;` is a single trait, but `use rayon::prelude::*;`, `use futures::prelude::*;` and `use std::io::prelude::*;` each pull in a bundle of traits at once.

```rust
mod mylib {
    pub mod ext {
        pub trait StrExt {
            fn shout(&self) -> String;
        }
        impl StrExt for str {
            fn shout(&self) -> String {
                format!("{}!", self.to_uppercase())
            }
        }

        pub trait SliceExt<T> {
            fn second(&self) -> Option<&T>;
        }
        impl<T> SliceExt<T> for [T] {
            fn second(&self) -> Option<&T> {
                self.get(1)
            }
        }
    }

    pub mod prelude {
        // `as _`: methods come into scope, names do not.
        pub use super::ext::SliceExt as _;
        pub use super::ext::StrExt as _;
    }
}

use mylib::prelude::*;

fn main() {
    println!("{}", "hey".shout()); // HEY!
    println!("{:?}", [1, 2, 3].second()); // Some(2)
}
```

▶ Run: `cargo run -p patterns-10-extension --example s07_prelude_as_underscore`

Re-exporting with `as _` is a deliberate choice: the glob brings the traits' methods into scope but no names, so it cannot clash with the user's own items. Users who need the trait name (to write a bound, or to call `StrExt::shout`) import it from `mylib::ext`. The next quiz shows what goes wrong with named re-exports.

**Quiz:** Two crates both ship a prelude exporting a trait named `Ext`. What happens?

```rust
mod a {
    pub mod prelude {
        pub use super::Ext;
    }
    pub trait Ext {
        fn alpha(&self) -> &'static str {
            "alpha"
        }
    }
    impl Ext for str {}
}

mod b {
    pub mod prelude {
        pub use super::Ext;
    }
    pub trait Ext {
        fn beta(&self) -> &'static str {
            "beta"
        }
    }
    impl Ext for str {}
}

use a::prelude::*;
use b::prelude::*;

fn main() {
    println!("{} {}", "x".alpha(), "x".beta());
}
```

▶ Must fail with E0599: [snippets/quiz_s07_two_preludes_same_name.rs](snippets/quiz_s07_two_preludes_same_name.rs) (it also emits the `ambiguous_glob_imported_traits` warning described in the answer)

- **A.** Prints `alpha beta`: both traits are in scope
- **B.** E0599 on `beta`, plus a future-incompatibility warning about the ambiguously glob-imported trait `Ext`
- **C.** E0659: `Ext` is ambiguous

<details>
<summary>Answer</summary>

**B.** E0599 on `beta`, plus a future-incompatibility warning about the ambiguously glob-imported trait `Ext`

Right. The two globs both provide the name `Ext`, and rustc 1.97 only puts one of them in scope for method resolution: `alpha` resolves with an `ambiguous_glob_imported_traits` warning ("this was previously accepted by the compiler but is being phased out"), and `beta` is E0599 with a suggestion to import `crate::b::Ext`. Change both re-exports to `pub use super::Ext as _;` and the program prints `alpha beta`.

</details>

### The std prelude and edition preludes

Std's prelude is the same pattern at language scale: the reason `.clone()`, `.into()`, `.to_string()` and `.iter().map()` work without imports is that `Clone`, `Into`, `ToString` and `Iterator` are in `std::prelude`, which every module glob-imports implicitly. The prelude is versioned by edition. Rust 2021 added `TryFrom`, `TryInto` and `FromIterator`; Rust 2024 added `Future` and `IntoFuture`. On edition 2024, all of this needs no `use`:

```rust
fn answer() -> impl Future<Output = u32> {
    async { 42 }
}

fn main() {
    let small = u8::try_from(200u32).unwrap(); // TryFrom, 2021+
    let r: Result<u8, _> = 300u32.try_into(); // TryInto, 2021+
    let v = Vec::<char>::from_iter("abc".chars()); // FromIterator, 2021+
    let _fut = answer().into_future(); // IntoFuture, 2024
    println!("{small} {} {v:?}", r.is_err()); // 200 true ['a', 'b', 'c']
}
```

▶ Run: `cargo run -p patterns-10-extension --example s07_edition_2024_prelude`

Why only at edition boundaries? Because adding a trait to the prelude is exactly the hazard from section 3, applied to every crate at once. Any crate whose own extension trait has a method called `try_into` or `poll` could suddenly get ambiguous calls. The `rust_2021_prelude_collisions` and `rust_2024_prelude_collisions` lints (part of the edition compatibility groups that `cargo fix --edition` uses) detect those calls and rewrite them to path syntax before the migration. Some traits stay out of the prelude for related reasons: `std::io::Write` and `std::fmt::Write` share both a name and the `write_fmt` method, so you import whichever one you mean.

**Quiz:** What happens when you `write!` into a `String` with no imports?

```rust
fn main() {
    let mut s = String::new();
    write!(s, "{}-{}", 1, 2).unwrap();
    println!("{s}");
}
```

▶ Must fail with E0599: [snippets/quiz_s07_write_into_string.rs](snippets/quiz_s07_write_into_string.rs)

- **A.** Prints `1-2`
- **B.** E0599: cannot write into `String`, with a suggestion to import `std::fmt::Write`
- **C.** E0277: `String` doesn't implement `std::io::Write`

<details>
<summary>Answer</summary>

**B.** E0599: cannot write into `String`, with a suggestion to import `std::fmt::Write`

Right. `write!` expands to a `write_fmt` method call, and `String` gets that method from `std::fmt::Write`, which is not in the prelude. rustc says the trait "is implemented but not in scope" and suggests `use std::fmt::Write;`. Std's own extension-style traits obey the same scope rule as yours.

</details>

<a id="s8"></a>

## Design guidelines

### Extension trait, free function, or newtype?

All three let you "add behaviour" to a foreign type. They differ in what they cost the caller.

- **Free function** (`fn shout(s: &str) -> String`): no import ceremony beyond the function itself, no name-collision risk with future std methods, easy to find in module docs. Prefer it for one-off helpers, operations that don't read naturally as "a method of this value", and anything used in only a few places.
- **Extension trait**: method syntax and chaining, one definition that covers a whole family through a blanket impl, and it composes with generic code (`T: IterExt`). Prefer it for fluent combinator APIs (itertools, StreamExt) and for operations used pervasively enough that the import pays for itself.
- **Newtype**: the only option when you need to implement a *foreign* trait for a foreign type, enforce an invariant, or change existing behaviour (a different `Display`, a different `Ord`). It costs wrapping and unwrapping at the boundaries.

### The orphan rule draws the line

Extension traits are possible because coherence allows a local trait on any type. The reverse, a foreign trait on a foreign type, is E0117, and wrapping your type in a foreign generic does not make the result local:

```rust
use std::fmt;

struct Point(i32, i32);

impl fmt::Display for Vec<Point> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} points", self.len())
    }
}

fn main() {}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> src/main.rs:5:1
  |
5 | impl fmt::Display for Vec<Point> {
  | ^^^^^^^^^^^^^^^^^^^^^^----------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

▶ Must fail with E0117: [snippets/s08_orphan_rule_foreign_trait.rs](snippets/s08_orphan_rule_foreign_trait.rs)

A blanket impl of a foreign trait (`impl<T: Shape> Display for T`) is E0210 for the same reason. The fix is either a newtype (`struct Points(Vec<Point>)`) or, if you only need the behaviour and not the trait, an extension trait with its own method (`trait PointsExt { fn summary(&self) -> String; }`).

**Quiz:** You want `Vec<Point>` to print nicely, and you own `Point`. Which design compiles and fits?

- **A.** `impl Display for Vec<Point>`, since `Point` is local
- **B.** A newtype `Points(Vec<Point>)` implementing `Display`, or a local `PointsExt` trait with a `summary()` method on `[Point]`
- **C.** `impl<T: Into<Point>> Display for Vec<T>`

<details>
<summary>Answer</summary>

**B.** A newtype `Points(Vec<Point>)` implementing `Display`, or a local `PointsExt` trait with a `summary()` method on `[Point]`

Right. A type parameter inside a foreign type is "covered" and doesn't make the impl local, so the first option is E0117 (shown above) and the third is E0210. The newtype gives you a real `Display` usable with `{}`; the extension trait gives you a method without wrapping. Pick based on whether callers need the trait or just the behaviour.

</details>

### Checklist for extension traits

- **Name it `FooExt`** and document which type or trait it extends at the top of its docs.
- **Blanket over the trait, not a list of types,** when the methods only need the trait's behaviour; add `?Sized` and put `where Self: Sized` on by-value methods.
- **Return named adapter structs** for lazy combinators, and implement the std traits on them that make sense (`Clone`, `Debug`, `FusedIterator`, `DoubleEndedIterator`).
- **Choose names std is unlikely to use.** A crisp, specific name is a cheap insurance policy against the section 3 hazards.
- **Don't extend everything.** `impl<T: Debug> DebugExt for T` puts your method on nearly every type in every scope that imports it. Narrow blanket impls are kinder.
- **Mind discoverability.** An extension method does not appear on the foreign type's own doc page; rustdoc lists your impls under "Implementations on Foreign Types" on *your trait's* page. IDEs only complete the method once the trait is imported (rust-analyzer can offer the import). Document the import in your crate-level docs or provide a prelude.
- **Don't hide side effects.** `.log_err()` from section 1 is fine because its name says what it does; an innocent-looking extension method that performs I/O is a surprise at every call site.

### Checklist for sealed traits

- **Seal when the set of implementors is genuinely yours:** formats you support, marker types for a typestate builder, platform-specific extension traits, traits whose methods `unsafe` code trusts.
- **Don't seal what users legitimately need to implement.** Serialization traits, I/O traits and middleware traits are extension points; sealing them forces users into newtype gymnastics or forks.
- **Document the seal**, since rustdoc hides the private supertrait. A one-line "This trait is sealed and cannot be implemented outside this crate" saves users from the E0277 above.
- **Prefer method sealing** when only one or two methods need protecting and the rest of the trait is a real extension point.

### The series in three sentences

The ten patterns in this tutorial share one idea: encode as much of the design as possible in types the compiler checks. Newtype, builder, typestate and RAII use ownership and the type system to make invalid values, invalid call orders and leaked resources unrepresentable; strategy, state, command, observer and visitor show how Rust's enums, traits, closures and generics replace class hierarchies with explicit choices between closed and open sets, static and dynamic dispatch. Extension and sealed traits close the loop at the API boundary, letting you add behaviour to types you don't own and decide exactly which parts of your own traits the rest of the world may extend.

<a id="s9"></a>

## Exercises

Each exercise is a module (`ex1` to `ex4`) in [`src/exercises.rs`](src/exercises.rs), with the types and signatures already written and `todo!()` where your code goes. Check your work with `cargo test -p patterns-10-extension` (the tests are in [`tests/exercises.rs`](tests/exercises.rs)). The reference solutions are the same modules in [`src/solutions.rs`](src/solutions.rs); `cargo test -p patterns-10-extension --features solutions` runs the tests against them.

### 1. A slice extension [Level 1]

Write a trait `SliceExt<T>` with two methods, `second(&self) -> Option<&T>` and `count_where(&self, pred) -> usize` (how many elements satisfy a predicate). Implement it once so that it works on `Vec`, arrays and slices alike.

<details>
<summary>Hint</summary>

Implement it for `[T]`, the unsized slice type. Method lookup auto-derefs `Vec<T>` to `[T]` and unsizes arrays to `[T]`, just as it does for std's own slice methods. Put the closure's type parameter on the method: `fn count_where<F: Fn(&T) -> bool>(&self, pred: F) -> usize`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
/// Extra methods for every slice, `Vec` and array.
pub trait SliceExt<T> {
    /// The second element, if there is one.
    fn second(&self) -> Option<&T>;
    /// How many elements satisfy `pred`.
    fn count_where<F: Fn(&T) -> bool>(&self, pred: F) -> usize;
}

impl<T> SliceExt<T> for [T] {
    fn second(&self) -> Option<&T> {
        self.get(1)
    }
    fn count_where<F: Fn(&T) -> bool>(&self, pred: F) -> usize {
        self.iter().filter(|x| pred(x)).count()
    }
}
```

This is module `ex1` in [`src/solutions.rs`](src/solutions.rs).

One impl on `[T]` covers every contiguous container, because the receiver adjustment in method resolution (deref for `Vec`, unsizing for arrays) reaches `[T]` before giving up. Implementing for `Vec<T>` instead would leave arrays and slices out.

</details>

### 2. An iterator adapter with a blanket impl [Level 2]

Add a `pairs()` method to every iterator. It yields consecutive non-overlapping pairs `(a, b)` and drops a leftover last element: `(1..=5).pairs()` yields `(1, 2), (3, 4)`. It must be lazy (return an adapter struct), chain with std adapters, and work on `Box<dyn Iterator>`. A test checks the laziness: calling `pairs()` must not pull any item, and each pair pulls exactly two.

<details>
<summary>Hint</summary>

Define `struct Pairs<I> { iter: I }` with `impl<I: Iterator> Iterator for Pairs<I>` and `type Item = (I::Item, I::Item)`; the `?` operator on `Option` keeps `next` to three lines. Then `trait PairsExt: Iterator` with a default method that needs `where Self: Sized`, and `impl<I: Iterator + ?Sized> PairsExt for I {}`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
/// Adapter returned by `pairs`: consecutive non-overlapping pairs.
pub struct Pairs<I> {
    iter: I,
}

impl<I: Iterator> Iterator for Pairs<I> {
    type Item = (I::Item, I::Item);
    fn next(&mut self) -> Option<Self::Item> {
        let a = self.iter.next()?;
        let b = self.iter.next()?;
        Some((a, b))
    }
}

pub trait PairsExt: Iterator {
    /// `(1..=5).pairs()` yields `(1, 2), (3, 4)`; a leftover last element is dropped.
    fn pairs(self) -> Pairs<Self>
    where
        Self: Sized,
    {
        Pairs { iter: self }
    }
}

impl<I: Iterator + ?Sized> PairsExt for I {}
```

This is module `ex2` in [`src/solutions.rs`](src/solutions.rs).

`Box<dyn Iterator>` is itself a sized `Iterator`, so the by-value `pairs` is available on it. The `?Sized` on the blanket impl additionally makes `dyn Iterator` an implementor, which matters for any `&mut self` methods you add later.

</details>

### 3. Context for your own error enum [Level 3]

Given an error enum `ConfigError` with variants `Parse(ParseIntError)`, `Missing(String)` and `Context { msg, source: Box<ConfigError> }`, write a `Context` extension trait for `Result` and `Option` so that a config loader can write `cfg.get("width").context("width")?` and `w.parse().context("reading width")?`. Requirements: a missing key becomes `Missing`; a failed `Result` is wrapped in `Context`, converting its error through `From`; plain `?` on a `ParseIntError` still works; and contexts nest, so `Err(Missing("x")).context("inner").context("outer")` reports `outer: inner: x is missing`. In `ex3` the enum, its `Display`, the `From` impl and the `size` loader are given; write `Error::source`, `report` and the two `Context` impls.

<details>
<summary>Hint</summary>

Bound the `Result` impl on `E: Into<ConfigError>` instead of `E: Error`. Your `From<ParseIntError>` covers parse errors, and core's reflexive `From<T> for T` covers `ConfigError` itself, which is what makes nesting work. Implement `Error::source` so a small `report` function can walk the chain.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Parse(e) => Some(e),
            ConfigError::Missing(_) => None,
            ConfigError::Context { source, .. } => Some(source.as_ref()),
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Parse(e)
    }
}

/// The whole chain on one line: `"outer: inner: root"`.
pub fn report(e: &dyn Error) -> String {
    let mut out = e.to_string();
    let mut cur = e.source();
    while let Some(inner) = cur {
        out += ": ";
        out += &inner.to_string();
        cur = inner.source();
    }
    out
}

pub trait Context<T> {
    /// On `Result`: wrap the error in `ConfigError::Context`.
    /// On `Option`: turn `None` into `ConfigError::Missing(msg)`.
    fn context(self, msg: &str) -> Result<T, ConfigError>;
}

impl<T, E: Into<ConfigError>> Context<T> for Result<T, E> {
    fn context(self, msg: &str) -> Result<T, ConfigError> {
        self.map_err(|e| ConfigError::Context {
            msg: msg.to_string(),
            source: Box::new(e.into()),
        })
    }
}

impl<T> Context<T> for Option<T> {
    fn context(self, msg: &str) -> Result<T, ConfigError> {
        self.ok_or_else(|| ConfigError::Missing(msg.to_string()))
    }
}
```

This is the part of module `ex3` in [`src/solutions.rs`](src/solutions.rs) that you write; the enum, `Display`, `From<ParseIntError>` and the `size` loader (the config loader the exercise describes) are next to it. For example, `size` reports `reading width: invalid number: invalid digit found in string` for a width of `"8O"`, `height is missing` without a height, and `invalid number: cannot parse integer from empty string` for an empty height (plain `?`, no context).

The `Into<ConfigError>` bound reuses every `From` impl you already have, so the extension trait and `?` agree on how errors convert. `Display` prints one layer and `source()` links to the next, so `report` never repeats a message.

</details>

### 4. A sealed codec with a sealed hook [Level 4]

Build a module `codec` with a trait `Codec` that is sealed (only `Upper` and `Rot13` implement it) and whose method `encode_raw` is also sealed with a token, so outside code can only encode through `codec::encode(&c, input)`, which prefixes the codec's name (`"rot13:Uryyb"`). Also provide `codec::all() -> Vec<Box<dyn Codec>>`, and make `Box<C>` a `Codec` whenever `C` is, so a boxed codec can be passed to `encode` directly. In `ex4` the module layout, the seal and the token are given; fill in the codec bodies, the forwarding impl, `encode` and `all`. The trait's doc comment has `compile_fail` doctests (run by `cargo test`) that check outside code can neither implement `Codec` nor call `encode_raw`.

<details>
<summary>Hint</summary>

Put both `Sealed` and `Token` in one private module. The forwarding `impl<C: Codec + ?Sized> Codec for Box<C>` needs a matching `impl Sealed for Box<C>`, and it must forward the sealed method too. Only code inside `codec` can write that impl, which is the point. Make `encode` generic over `C: Codec + ?Sized`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
pub mod codec {
    mod private {
        pub trait Sealed {}
        pub struct Token;
    }

    pub trait Codec: private::Sealed {
        fn name(&self) -> &'static str;
        fn encode_raw(&self, input: &str, _: private::Token) -> String;
    }

    pub struct Upper;
    pub struct Rot13;

    impl private::Sealed for Upper {}
    impl private::Sealed for Rot13 {}
    impl<C: Codec + ?Sized> private::Sealed for Box<C> {}

    impl Codec for Upper {
        fn name(&self) -> &'static str {
            "upper"
        }
        fn encode_raw(&self, input: &str, _: private::Token) -> String {
            input.to_uppercase()
        }
    }

    impl Codec for Rot13 {
        fn name(&self) -> &'static str {
            "rot13"
        }
        fn encode_raw(&self, input: &str, _: private::Token) -> String {
            input
                .chars()
                .map(|c| match c {
                    'a'..='z' => (((c as u8 - b'a') + 13) % 26 + b'a') as char,
                    'A'..='Z' => (((c as u8 - b'A') + 13) % 26 + b'A') as char,
                    _ => c,
                })
                .collect()
        }
    }

    // Forwarding impl: only this module can write it, because it names Token.
    impl<C: Codec + ?Sized> Codec for Box<C> {
        fn name(&self) -> &'static str {
            (**self).name()
        }
        fn encode_raw(&self, input: &str, t: private::Token) -> String {
            (**self).encode_raw(input, t)
        }
    }

    pub fn encode<C: Codec + ?Sized>(c: &C, input: &str) -> String {
        format!("{}:{}", c.name(), c.encode_raw(input, private::Token))
    }

    pub fn all() -> Vec<Box<dyn Codec>> {
        vec![Box::new(Upper), Box::new(Rot13)]
    }
}
```

This is module `ex4` in [`src/solutions.rs`](src/solutions.rs) with its doc comments left out (they hold the `compile_fail` doctests).

The supertrait seal fixes the set of codecs, and the token keeps `encode_raw` callable only from inside the module, so `encode` is the single entry point and the name prefix can't be bypassed. A token-taking method is still dyn-compatible, which is why `Box<dyn Codec>` works. Downstream code can use every codec, box them and pass them around, but can't add one or call the raw hook.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Extension trait:** a local trait implemented for a foreign type (`str`, `[T]`, `Option<T>`, `Result<T, E>`) to get method syntax. Name it `FooExt`; implement for `str`/`[T]`, not references.
- **Scope:** trait methods only resolve when the trait is in scope. `use path::Trait as _;` imports the methods without the name.
- **Blanket Ext:** `trait IterExt: Iterator` with default methods plus `impl<I: Iterator + ?Sized> IterExt for I {}`. Use `where Self: Sized` on by-value methods and return named adapter structs. Implementors cannot override (E0119).
- **Resolution:** per receiver step (`T`, `&T`, `&mut T`, then deref), inherent before trait. Two traits at one step: E0034, fix with `Trait::m(&x)` or `<T as Trait>::m(&x)`.
- **Future hazards:** an unstable std method with your name gives `unstable_name_collisions`; once stable on a trait it becomes E0034; a new inherent std method silently wins.
- **Context extension:** one trait implemented for `Result<T, E>` and `Option<T>`, plus targeted `From` impls. A blanket `From<E: Error>` conflicts with `From<T> for T` if your error implements `Error`.
- **Sealed trait:** `pub trait Format: private::Sealed` with `pub trait Sealed` inside a private module. Usable everywhere, implementable only by you. C-SEALED.
- **Sealed method:** a parameter of type `private::Token`; downstream can implement the trait but can neither call nor override that method.
- **Preludes:** bundle extension traits in `prelude` with `pub use ... as _;`. Std's prelude grows only at editions (2021: `TryFrom`, `TryInto`, `FromIterator`; 2024: `Future`, `IntoFuture`).

| Situation | Reach for | Why |
|---|---|---|
| Helper used in two places on a foreign type | Free function | No import ceremony, no future name collisions |
| Fluent combinators for every implementor of a trait | Blanket `FooExt: Foo` with default methods | One impl covers all; base trait stays minimal and dyn-compatible |
| Foreign trait needed on a foreign type | Newtype | Orphan rule: E0117 / E0210 otherwise |
| Ergonomic error context in an app | `Context` trait on `Result` and `Option` | Adds "what was I doing" on top of `From` conversions |
| Closed set of implementors you want to evolve | Supertrait seal | Add methods in minor releases; trust implementors |
| Open trait with an internal hook | Token-sealed method | Implementors can't call or override it |
| Many extension traits in one crate | `prelude` module with `as _` re-exports | One glob import, no name clashes |
| Ambiguous method call | `Trait::m(&x)` or `<T as Trait>::m(&x)` | Paths bypass method resolution |

**Quiz:** Your crate publishes `pub trait Codec: private::Sealed`, implemented for three of your own types. In version 1.1 you add a *required* method `fn id(&self) -> u32` and implement it for all three. What is the effect on downstream crates?

- **A.** Breaking: every downstream `impl Codec` now fails to compile
- **B.** No downstream impls can exist, so implementors are unaffected; the only possible fallout is a method-name ambiguity for callers that also have another trait with an `id` method in scope
- **C.** It doesn't compile: sealed traits can't gain required methods
- **D.** Nothing at all can change downstream, because sealed traits are invisible there

<details>
<summary>Answer</summary>

**B.** No downstream impls can exist, so implementors are unaffected; the only possible fallout is a method-name ambiguity for callers that also have another trait with an `id` method in scope

Right. That is the payoff of sealing: the only implementations are yours, so a new required method is a minor change. Sealing does not hide the trait, though, so the general method-resolution caveat from section 3 still applies to callers.

</details>

---

Further reading: [Rust API Guidelines: Future proofing (C-SEALED)](https://rust-lang.github.io/api-guidelines/future-proofing.html) · [Rust Design Patterns book](https://rust-unofficial.github.io/patterns/) · [Reference: method call expressions](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) · [Reference: orphan rules](https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules) · [std::prelude](https://doc.rust-lang.org/std/prelude/index.html) · [Edition Guide: Rust 2024 prelude additions](https://doc.rust-lang.org/edition-guide/rust-2024/prelude.html) · [Cargo SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) · [itertools::Itertools](https://docs.rs/itertools/latest/itertools/trait.Itertools.html) · [anyhow::Context](https://docs.rs/anyhow/latest/anyhow/trait.Context.html)

[Back to the Rust Design Patterns overview](../README.md) · [Next: Error handling patterns](../11-errors/README.md)
