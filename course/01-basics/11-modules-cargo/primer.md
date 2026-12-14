# Primer: Modules, crates and Cargo

*This primer gives you the picture behind Rust's module system and Cargo, and the string and iterator tools the exercises lean on. The lesson follows it.*

## The big picture

Every language that grows past one file has to answer three questions. How do I split code into named parts? Who may use which part? How do I pull in code that someone else wrote and keep it working when they release a new version?

Rust answers each question with a separate layer:

- **Modules** split one crate into named scopes and decide visibility. They exist for the compiler and cost nothing at run time.
- **Crates** are what rustc compiles, one at a time. A crate is also a boundary for several rules you will meet later: `pub(crate)`, the orphan rule for trait impls, and where generic code gets instantiated.
- **Cargo** turns a directory of crates (a package) plus a list of version requirements into one exact, reproducible build.

The lesson walks through each layer's rules. This primer is about how the layers fit together, why they look the way they do, and what you need to know to solve the exercises, which are mostly small string-processing programs that imitate what rustc and Cargo do internally.

## Mental model

### Paths are like a file system

The module tree of a crate behaves much like a directory tree, and paths behave like shell paths:

```text
crate                       path from inside crate::shop::cart
├── shop                    ---------------------------------------
│   ├── cart   <- you       self::helper     like ./helper
│   │   └── helper          super::pricing   like ../pricing
│   └── pricing             crate::util      like /util
└── util                    helper           like ./helper (bare name)
```

Two differences matter. First, there is no search: a bare name is looked up only in the current module (plus the prelude and external crate names), never in the enclosing modules. Second, the tree is declared by `mod` lines, not discovered from the disk. A file that no `mod` reaches does not exist as far as rustc is concerned. Exercise 3 asks you to implement exactly this walk.

### Visibility is a subtree

Every visibility, from private to `pub`, names one module, the **scope**, and the item is visible everywhere in that module's subtree:

```text
item declared in crate::a::b

  private / pub(self)   scope = crate::a::b     crate
  pub(super)            scope = crate::a          └── a        <- pub(super) subtree
  pub(in crate::a)      scope = crate::a              ├── b    <- private subtree
  pub(crate), pub       scope = crate                 └── c
```

`pub` differs from `pub(crate)` only in that other crates can see it too, if every module on the path to it is visible. Exercise 4 is this picture as a function: compute the scope, then ask whether `from` is inside it.

### Privacy belongs to the module, not the type

Programmers coming from C++, Java or C# expect `private` to mean "only this class's methods". In Rust a private field is private to the *module*. Any code in that module, or in its child modules, may read it, write it and build the struct with a literal, whichever type's `impl` it sits in:

```rust
mod bank {
    pub struct Account {
        balance: u64, // private to the module `bank`, not to the type
    }

    pub struct Auditor;

    impl Auditor {
        // Another type in the same module may read and even build Account.
        pub fn open_with(cents: u64) -> Account {
            Account { balance: cents }
        }

        pub fn inspect(a: &Account) -> u64 {
            a.balance
        }
    }
}

fn main() {
    let a = bank::Auditor::open_with(60);
    println!("{}", bank::Auditor::inspect(&a)); // 60
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example p01_privacy_is_per_module`

That is why exercise 1 puts `Account` in its own small module `bank`: the module wall, not the `impl` block, is what protects the balance. If you want a type to guard its fields even from neighbours, give it a module of its own.

## Why Rust does it this way

**Explicit tree, enforced privacy.** C has no modules at all: `#include` pastes text, and `static` hides a function inside one file. Python and JavaScript make every file a module automatically; Python's privacy is a naming convention (`_name`) that nothing enforces. Go uses one package per directory and exports names that start with a capital letter. Java ties packages to directories and defaults to package-private. Rust decouples the tree from the disk just enough to stay flexible (inline `mod` blocks, `#[path]`) while keeping a default file layout, and it makes privacy a compile error rather than a convention. Private by default means a library's public API is exactly what its author chose, so changing anything private can never break a user.

**Cycles inside a crate, a strict graph between crates.** Modules of one crate may refer to each other in any direction, because rustc sees the whole crate at once:

```rust
mod ping {
    pub fn ping(n: u32) -> String {
        if n == 0 { "done".to_string() } else { format!("ping {n} -> {}", crate::pong::pong(n - 1)) }
    }
}

mod pong {
    pub fn pong(n: u32) -> String {
        if n == 0 { "pong 0 -> done".to_string() } else { format!("pong {n} -> {}", super::ping::ping(n - 1)) }
    }
}

fn main() {
    println!("{}", ping::ping(3)); // ping 3 -> pong 2 -> ping 1 -> pong 0 -> done
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example p02_modules_may_form_cycles`

Crates are different: each one is compiled separately, after its dependencies, so the dependency graph between crates may have no cycles, and Cargo rejects one. The practical rule: split into modules for readability, split into crates when you need a separate compilation unit (faster parallel builds, a reusable library, a proc-macro crate).

**Semantic versioning built into the resolver.** Cargo reads `"1.2"` as "any version compatible with 1.2", because almost every crate on crates.io follows semver. That lets the whole dependency graph share one copy of `serde 1.x` even when ten crates asked for slightly different minimums. When two crates need *incompatible* versions (say `rand 0.7` and `rand 0.8`), Cargo builds both. They are then two different crates, and a `rand 0.7` type is not the same type as the `rand 0.8` one, which explains the baffling type mismatches in big projects where both types print with the same name. `Cargo.lock` records the result so every build picks the same versions.

## Before the exercises

The exercises imitate what the compiler and Cargo do with strings. The lesson teaches the rules; here are the tools the stubs, solutions and tests use that it does not.

**How the tests see your code.** `tests/exercises.rs` is a separate crate that starts with `use basics_11_modules_cargo::exercises::*;`. A glob import pulls in only what is public from there, so the tests can reach `Account` and `BankError` (through the `pub use`) but not the module `bank` or its fields. `src/lib.rs` swaps `exercises.rs` for `solutions.rs` with `#[cfg(feature = "solutions")]` and `#[path = "solutions.rs"]`: two declarations of the same module, only one of which survives `cfg`.

**Why `BankError` derives `PartialEq`.** A test like `assert_eq!(a.deposit(0), Err(BankError::ZeroAmount))` compares two `Result<u64, BankError>` values, which needs `PartialEq` (and `Debug` to print them on failure) for both type parameters. That is why the stub derives them; keep the derives.

**The `compile_fail` doc test.** The code block in `Account`'s doc comment is compiled by `cargo test` as a doc test, and it passes only if it fails to compile. On stable Rust it passes for *any* compile error; the `E0616` in the comment is there for human readers. Lesson 12 covers doc tests.

**`let _ = owner;` in the stubs.** It marks the parameter as used, so the stub compiles without "unused variable" warnings. Delete it when you write the body.

**Tuples compare like version numbers.** Tuples of comparable values implement `PartialOrd` and `Ord` lexicographically: the first fields decide, and later fields only break ties. Strings compare character by character, which gets versions wrong:

```rust
// Strings compare character by character, so "1.10.0" sorts before "1.9.0".
println!("{}", "1.10.0" < "1.9.0"); // true
// Tuples compare field by field, left to right: version order.
println!("{}", (1, 10, 0) < (1, 9, 0)); // false
// A requirement is a half-open range low <= v < high.
let (low, high) = ((1, 2, 3), (2, 0, 0));
let v = (1, 10, 0);
println!("{}", low <= v && v < high); // true
println!("{}", u64::MAX.saturating_add(1) == u64::MAX); // true
```

▶ Run: `cargo run -p basics-11-modules-cargo --example p03_version_order`

`saturating_add` stops at the type's maximum instead of overflowing; the solution uses it so that `"18446744073709551615"` as a major version cannot panic in a debug build.

**`??` on a nested `Option`.** Mapping parts to `p.parse::<u64>().ok()` gives an iterator of `Option<u64>`, so `next()` returns `Option<Option<u64>>`. Each `?` peels one layer and returns `None` from the function if that layer is empty:

```rust
fn parse3(s: &str) -> Option<(u64, u64, u64)> {
    // Each item is an Option<u64>: None when the part is not a number.
    let mut it = s.split('.').map(|p| p.parse::<u64>().ok());
    // it.next() is an Option<Option<u64>>. The first ? handles "no more parts",
    // the second handles "this part is not a number".
    let v = (it.next()??, it.next()??, it.next()??);
    if it.next().is_some() {
        return None; // a fourth part
    }
    Some(v)
}

fn main() {
    println!("{:?}", parse3("1.2.3")); // Some((1, 2, 3))
    println!("{:?}", parse3("1.x.3")); // None
    println!("{:?}", parse3("1.2")); // None
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example p04_double_question_mark`

The solution to exercise 2 also collects an iterator of `Option<u64>` into `Option<Vec<u64>>` (all parts or nothing), the same trick lesson 8 shows for `Result`. It strips the operator with `c @ ('^' | '~' | '=')`, which binds the matched `char` to `c`, then slices `req[1..]`. Slicing a `&str` by byte index is safe here only because those three operators are one byte each in UTF-8.

**`split` keeps empty pieces, and `peekable` looks ahead.** `split("::")` never drops anything: a trailing or doubled separator produces empty strings, and an empty input produces one empty piece. That is how the solutions detect malformed paths. `peekable()` wraps an iterator so you can look at the next item with `peek()` (which returns a reference, hence `.copied()`) before deciding whether to consume it:

```rust
fn segments(s: &str) -> Vec<&str> {
    s.split("::").collect()
}

fn main() {
    println!("{:?}", segments("crate::shop::cart")); // ["crate", "shop", "cart"]
    println!("{:?}", segments("crate::")); // ["crate", ""]
    println!("{:?}", segments("x::::y")); // ["x", "", "y"]
    println!("{:?}", segments("")); // [""]

    // peek looks at the next item without taking it out of the iterator.
    let mut it = "super::pricing".split("::").peekable();
    let first = it.peek().copied();
    println!("peeked {first:?}, then took {:?}", it.next()); // peeked Some("super"), then took Some("super")
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example p05_split_and_peek`

For exercise 3, treat the module path as a stack: a `Vec<&str>` where a name is `push`, `super` is `pop`, `crate` is `truncate(1)`, and `join("::")` turns it back into a string. Match guards such as `"super" if leading => ...` let one `match` arm apply only while you are still in the leading part of the path.

**Compare whole segments, not string prefixes.** "Is module `p` inside scope `s`?" is the heart of exercise 4, and `starts_with` gets it wrong. `strip_prefix` returns what is left after the prefix, and `Option::is_some_and` (stable since Rust 1.70) tests it in one step:

```rust
/// Is module `path` the module `scope` or inside it?
fn is_within(path: &str, scope: &str) -> bool {
    path == scope
        || path
            .strip_prefix(scope)
            .is_some_and(|rest| rest.starts_with("::"))
}

fn main() {
    // A plain string prefix test gets this wrong: `ab` is not inside `a`.
    println!("{}", "crate::ab".starts_with("crate::a")); // true
    println!("{}", is_within("crate::ab", "crate::a")); // false
    println!("{}", is_within("crate::a::b", "crate::a")); // true
    println!("{}", is_within("crate::a", "crate::a")); // true
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example p06_segment_prefix`

The same helper answers the E0742 check too: a `pub(in PATH)` is valid only if `defined_in` is within the scope that `PATH` names.

## Words to know

- **package**: a directory with a `Cargo.toml`; holds at most one library crate and any number of binary crates.
- **crate**: one compilation unit, built from one root file; a library or an executable.
- **crate root**: the file rustc starts from (`src/lib.rs`, `src/main.rs`, a file in `examples/` or `tests/`); its module is `crate`.
- **item**: anything a module can contain: functions, types, traits, constants, `use` declarations, other modules.
- **path**: a `::`-separated name for an item, absolute (`crate::`, an external crate) or relative (`self::`, `super::`, a name in scope).
- **visibility scope**: the module whose subtree may use an item.
- **re-export**: a `pub use` that gives an item a public name somewhere else; the same item, not a copy.
- **prelude**: names imported into every module automatically, such as `Vec`, `Option` and `Iterator`.
- **manifest**: `Cargo.toml`.
- **version requirement**: a range of acceptable versions such as `"1.2"`, meaning `>=1.2.0, <2.0.0`.
- **lock file**: `Cargo.lock`, the exact versions the resolver picked.
- **edition**: a per-crate opt-in set of language changes (2015, 2018, 2021, 2024).

## Common misconceptions

- **"Each file is a module automatically."** Only files reached by a `mod` declaration are compiled. A forgotten `mod` gives no warning; your file is simply ignored.
- **"Private means private to the type."** Private means private to the module and its descendants, as the example above shows.
- **"`mod foo;` imports `foo`."** It declares a new module; `use` imports an existing one. The lesson's section 2 quiz shows the resulting E0583.
- **"A `use` at the top of a file covers the whole file."** It covers one module. Inline `mod` blocks in the same file need their own `use`, or `use super::*`.
- **"Integration tests can poke at private items because they live in the same package."** Files in `tests/` are separate crates and see only the public API. Unit tests in a `#[cfg(test)] mod tests` inside the crate can see private items (lesson 12).
- **"`version = "1.2.3"` pins 1.2.3."** It is a caret requirement; use `=1.2.3` to pin, and rely on `Cargo.lock` for reproducibility instead.
- **"There is only ever one copy of a dependency."** There is one copy per semver-compatible range. Incompatible versions coexist, and their types do not mix.

## Where to go next

- The Book, chapter 7: [Managing growing projects with packages, crates, and modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- The Reference: [Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html) and [Paths](https://doc.rust-lang.org/reference/paths.html)
- The Cargo Book: [Specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) and [Dependency resolution](https://doc.rust-lang.org/cargo/reference/resolver.html)
- The [Edition Guide](https://doc.rust-lang.org/edition-guide/)
