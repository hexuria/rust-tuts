# Primer: Extension and sealed traits

*This primer explains the question every public trait answers (who may call it, and who may implement it), how method calls find trait methods, and the smaller APIs the exercises lean on. The lesson follows.*

## The big picture

A trait in Rust is two promises at once. To callers it promises a set of methods. To implementors it promises a fixed list of what they must write. Most of the time you want both doors open. The two patterns in this lesson each adjust one door:

- An **extension trait** opens the calling door wider. You cannot add an inherent method to `str`, `Vec<T>` or `Option<T>`, because those types live in another crate. You can define a trait in your crate and implement it for them, and method syntax then finds your methods as long as the trait is imported.
- A **sealed trait** closes the implementing door. Everyone can still call it, name it in bounds and use `dyn Trait`, but nobody outside your crate can write `impl YourTrait for TheirType`. That frees you to add methods later without breaking anyone.

Both are built from rules you already know: the orphan rule (from the newtype lesson), trait scoping, and module privacy. Nothing here is a special language feature. That is why the lesson spends most of its time on method resolution, preludes and visibility paths: the patterns are only as reliable as those rules.

## Mental model

Picture a method call as a search with two filters. The compiler walks the receiver's candidate types one step at a time, and at each step it looks only at inherent methods and at methods of traits that are **in scope** in the current module.

```text
owned.shout()             owned: String, and StrExt is implemented for str

step  candidate receiver   inherent method?   in-scope trait method?
 1    String               no                 no
 2    &String              no                 no
 3    &mut String          no                 no
 4    str      (deref)     no                 no
 5    &str     (auto-ref)  no                 StrExt::shout   <- first hit wins
```

For `"hi".shout()` the receiver is already `&str`, so the first step matches. The table leaves out details (the README's section "Method resolution and name conflicts" has the exact order), but it captures the two things that matter: the search is local to the module's imports, and it stops at the first step with a match. An extension method is invisible without its `use`, and an inherent method with the same name at an earlier step silently wins.

A sealed trait is best pictured as a lock whose key lives in a room you cannot enter:

```text
mod codec                       (public)
 |-- trait Codec: private::Sealed   pub, anyone can name and call it
 |-- mod private                    private: outside paths stop here
 |    |-- trait Sealed              the key: pub, but unreachable
 |    `-- struct Token              a second key, for single methods
 `-- impl Sealed for Upper, Rot13   only code inside `codec` can write these
```

To implement `Codec` you must also implement `Sealed`, and to implement `Sealed` you must be able to write its path. Visibility is checked along the whole path, so the private module blocks you even though `Sealed` itself is `pub`.

## Why Rust does it this way

Other languages solve "add methods to a type I don't own" in looser ways. Ruby and JavaScript let you patch a class or prototype at run time, which changes the method for every caller in the program. C# extension methods and Kotlin extension functions are closer to Rust: they are static functions that the compiler rewrites into method syntax when a namespace or package is imported. Rust's version adds two things. Extension methods can be generic over a whole trait (one blanket impl gives every `Iterator` a new method), and coherence guarantees there is at most one impl of a given trait for a given type in the whole program, so two crates can never disagree about what `x.method()` means for the same trait.

Sealing has a cousin in Java's `sealed` interfaces with a `permits` list, and in C++ or Java `final`. Rust has no keyword for it. Instead it reuses privacy: a supertrait you cannot name is a supertrait you cannot implement. The cost is that the seal is invisible in rustdoc unless you mention it, which is why the lesson insists on documenting it.

## Before the exercises

The exercise stubs and tests use a handful of APIs and idioms that the README only touches in passing.

**Exercise 1: closures as parameters.** `count_where<F: Fn(&T) -> bool>` takes any closure that can be called repeatedly through a shared reference. `Fn`, `FnMut` and `FnOnce` describe how a closure uses what it captured. `Fn` is the strictest of the three for the caller, but it is what `&self` code needs: the predicate is called once per element, through a shared reference, and any closure that only reads its captures qualifies. `slice::get(1)` returns `Option<&T>` instead of panicking, which is exactly `second`. One trap: `self.iter()` yields `&T`, and `filter` hands its closure a reference to each item, so the closure sees `&&T`. Writing `.filter(|x| pred(x))` works because a function argument is a coercion site and `&&T` deref-coerces to `&T`. Passing `pred` directly does not: rustc 1.97 reports ``error[E0277]: expected a `FnMut(&&T)` closure, found `F` ``.

**Exercise 2: `?` on `Option`, and proving laziness.** Inside a function that returns `Option`, `let a = self.iter.next()?;` returns `None` early when the inner iterator is done. That is the whole of `Pairs::next`. The test `is_lazy` checks that `pairs()` pulls nothing until `next` is called, using two tools worth knowing: `Iterator::inspect`, which runs a closure on each item as it passes, and `std::cell::Cell`, which lets that closure bump a counter through a shared reference. Exercise 1's tests use `std::ptr::eq` in the same spirit, to prove that `second` returns a reference into the slice rather than a copy:

```rust
use std::cell::Cell;

fn main() {
    // A counter that the closure can bump through a shared reference.
    let pulled = Cell::new(0);
    let src = (1..=6).inspect(|_| pulled.set(pulled.get() + 1));

    // Building an adapter chain pulls nothing.
    let mut evens = src.filter(|n| n % 2 == 0);
    println!("{}", pulled.get()); // 0

    // Each next() pulls only as many items as it needs.
    println!("{:?}", evens.next()); // Some(2)
    println!("{}", pulled.get()); // 2

    // ptr::eq compares addresses, not values: proof that no copy was made.
    let names = vec![String::from("ann"), String::from("bob")];
    let second: &String = names.get(1).unwrap();
    println!("{}", std::ptr::eq(second, &names[1])); // true
    let copy = names[1].clone();
    println!("{}", std::ptr::eq(&copy, &names[1])); // false
}
```

▶ Run: `cargo run -p patterns-10-extension --example p01_laziness_probe`

The tests also call `std::iter::empty()` and `std::iter::once(x)`, which build iterators of zero and one items.

**Exercise 3: the `Error` trait's `source` method.** Beyond its `Debug` and `Display` supertraits, `std::error::Error` has no required methods; `source` has a default body returning `None`. You override it to link one error to the error that caused it. Its return type, `Option<&(dyn Error + 'static)>`, needs two remarks. The parentheses are required: without them rustc rejects the type with "ambiguous `+` in a type". The `'static` says the cause holds no borrowed data shorter than `'static`, and it is what lets callers later ask "is this a `ParseIntError`?" with `is` or `downcast_ref`, which are defined on `dyn Error + 'static` (and its `+ Send` and `+ Send + Sync` variants), not on shorter-lived trait objects. Returning `Some(&self.cause)` works because `&ParseIntError` unsize-coerces to `&dyn Error`. For a boxed cause, `source.as_ref()` turns `&Box<ConfigError>` into `&ConfigError` first.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct Wrapped {
    msg: &'static str,
    cause: ParseIntError,
}

impl fmt::Display for Wrapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.msg)
    }
}

impl Error for Wrapped {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // `&self.cause` is a `&ParseIntError`; it coerces to `&dyn Error`.
        Some(&self.cause)
    }
}

fn main() {
    let cause = "x1".parse::<u8>().unwrap_err();
    let e = Wrapped { msg: "reading level", cause };

    let mut cur: Option<&dyn Error> = Some(&e);
    while let Some(layer) = cur {
        println!("{layer}"); // "reading level", then "invalid digit found in string"
        cur = layer.source();
    }

    // The `'static` in the signature is what makes downcasting possible.
    let inner = e.source().unwrap();
    println!("{}", inner.is::<ParseIntError>()); // true
}
```

▶ Run: `cargo run -p patterns-10-extension --example p02_source_chain`

The `while let` loop is the shape of `report`. Two more pieces finish the exercise. `From` and `Into` are mirror images: std has `impl<T, U: From<T>> Into<U> for T`, so every `From<ParseIntError> for ConfigError` gives you `ParseIntError: Into<ConfigError>` for free, and core's reflexive `impl<T> From<T> for T` makes `ConfigError: Into<ConfigError>` true as well. That is why a bound `E: Into<ConfigError>` accepts both. `Result::map_err` transforms only the error side, and `Option::ok_or_else` turns `None` into an `Err` built by a closure. In the tests, `matches!(value, Pattern if guard)` is a boolean pattern test, and `HashMap::from([(k, v), ...])` builds a map from an array of pairs. Note that `cfg.get("width")` on a `HashMap<&str, &str>` returns `Option<&&str>`; method calls such as `.parse()` auto-deref through both references.

**Exercise 4: forwarding through `Box`, tokens, and bytes.** The `Token` struct has no fields, so it is a **zero-sized type**: passing it costs nothing at run time, and it exists only so that a signature mentions a type outsiders cannot name. The forwarding impl `impl<C: Codec + ?Sized> Codec for Box<C>` lets `encode(&boxed, ...)` work with `C = Box<dyn Codec>`. Inside it you must reach the value in the box explicitly:

```rust
trait Codec {
    fn name(&self) -> &'static str;
}

struct Upper;

impl Codec for Upper {
    fn name(&self) -> &'static str {
        "upper"
    }
}

// Inside this impl, `self` is `&Box<C>`. `*self` is the `Box<C>` and
// `**self` is the `C` inside it, so `(**self).name()` calls C's method.
impl<C: Codec + ?Sized> Codec for Box<C> {
    fn name(&self) -> &'static str {
        (**self).name()
    }
}

fn describe<C: Codec + ?Sized>(c: &C) -> String {
    format!("codec {}", c.name())
}

fn main() {
    let plain = Upper;
    let boxed: Box<dyn Codec> = Box::new(Upper);
    println!("{}", describe(&plain)); // codec upper
    println!("{}", describe(&boxed)); // codec upper (C = Box<dyn Codec>)
    println!("{}", describe(&*boxed)); // codec upper (C = dyn Codec)
}
```

▶ Run: `cargo run -p patterns-10-extension --example p03_box_forwarding`

Write `self.name()` instead and method resolution finds `Box<C>: Codec` at the very first step, so the method calls itself forever. rustc only warns:

```rust
trait Codec {
    fn name(&self) -> &'static str;
}

struct Upper;

impl Codec for Upper {
    fn name(&self) -> &'static str {
        "upper"
    }
}

impl<C: Codec + ?Sized> Codec for Box<C> {
    fn name(&self) -> &'static str {
        // `self` is `&Box<C>`, and `Box<C>: Codec` matches first:
        // this calls the very method it is in.
        self.name()
    }
}

fn main() {
    let boxed: Box<dyn Codec> = Box::new(Upper);
    let _ = boxed.name();
}
```

▶ Compiles with a warning: [snippets/p04_forwarding_recursion.rs](snippets/p04_forwarding_recursion.rs)

Rot13 works on ASCII letters only. For an ASCII `char`, `c as u8` is its code, `b'a'` is a byte literal (the `u8` value 97), and `as char` converts a `u8` back. Do the arithmetic in `u8` after subtracting the base so nothing overflows, and match on `'a'..='z'` and `'A'..='Z'` so other characters pass through untouched. `as` never fails: on a non-ASCII `char` it keeps only the low 8 bits, which is why the range check comes first. `str::to_uppercase` is Unicode-aware and returns a new `String`.

```rust
fn rot13(c: char) -> char {
    match c {
        // `c as u8` is the ASCII code; `b'a'` is the byte 97.
        'a'..='z' => ((c as u8 - b'a' + 13) % 26 + b'a') as char,
        'A'..='Z' => ((c as u8 - b'A' + 13) % 26 + b'A') as char,
        _ => c,
    }
}

fn main() {
    println!("{}", 'n' as u8); // 110
    println!("{}", 'é' as u8); // 233: `as` truncates, it does not check
    let s: String = "Hi, zoé!".chars().map(rot13).collect();
    println!("{s}"); // Uv, mbé!
    println!("{}", "straße".to_uppercase()); // STRASSE
}
```

▶ Run: `cargo run -p patterns-10-extension --example p05_rot13_bytes`

Finally, the doc comments in `ex4` contain `compile_fail` doctests. `cargo test` compiles each one and the test passes only if compilation fails. They are how a library proves, in its own test suite, that a seal holds. The third doctest assigns `codec::all` to a variable of type `fn() -> Vec<Box<dyn codec::Codec>>`: a function pointer type, used here just to check the signature.

## Words to know

- **Extension trait**: a local trait implemented for foreign types so their values gain methods; named `FooExt` by convention.
- **Blanket impl**: an impl over a type parameter, such as `impl<I: Iterator + ?Sized> PairsExt for I {}`, covering every type that meets the bounds.
- **Coherence**: the guarantee that each trait has at most one impl for a given type in the whole program. The orphan rule enforces it.
- **Orphan rule**: you may write `impl Trait for Type` only if the trait or the type is local to your crate (with some refinements for generics).
- **In scope**: imported in the current module (by name or `as _`), or in a prelude. Only in-scope traits take part in method-call syntax.
- **Auto-ref and auto-deref**: the receiver adjustments method calls make: adding `&` or `&mut`, following `Deref`, and unsizing arrays to slices.
- **Sealed trait**: a public trait with a supertrait that outside code cannot name, so only the defining crate can implement it.
- **Sealed method**: a trait method with a parameter of an unnameable type, so outsiders can neither call nor override it.
- **Zero-sized type (ZST)**: a type with no data, such as a unit struct; it occupies no memory.
- **Error source chain**: the linked list formed by `Error::source`, from the outermost error to the root cause.

## Common misconceptions

- **"An extension trait modifies the type."** It does not. The type is unchanged; your methods exist only in modules that import the trait. Two modules can see different method sets on the same `String`.
- **"`pub` on `Sealed` makes it implementable."** Visibility is checked for the whole path. A `pub` item in a private module is unreachable from outside, and that is the entire trick.
- **"A sealed trait cannot be used outside its crate."** Outside code can call its methods, write `T: Format` bounds, use `dyn Format`, and blanket-impl its own traits over it. Only implementing is blocked.
- **"Inherent methods always beat trait methods."** Only at the same receiver step. A trait method taking `self` by value can win over an inherent `&self` method, as a quiz in section 3 shows.
- **"`Self` is `Sized` like every other type parameter."** In a trait, `Self` is the one parameter without an implicit `Sized` bound, which is why by-value default methods need `where Self: Sized`.
- **"Implementing for `Vec<T>` covers slices."** It covers only `Vec<T>`. Implement for `[T]` and method lookup reaches it from `Vec<T>`, arrays and slices alike.

## Where to go next

- The Reference on [method call expressions](https://doc.rust-lang.org/reference/expressions/method-call-expr.html): the exact lookup order.
- The Reference on [implementations and the orphan rule](https://doc.rust-lang.org/reference/items/implementations.html).
- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html): `source`, `is` and `downcast_ref`.
- [`std::prelude`](https://doc.rust-lang.org/std/prelude/index.html): which traits every module already has in scope, per edition.
- The Book, [Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html).
