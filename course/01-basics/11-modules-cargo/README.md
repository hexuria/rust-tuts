*Rust Basics · Deep dive 11 of 12*

# Modules, crates and Cargo

So far every program in this course fit in one file. Real projects need a way to split code into named parts, to decide which parts other code may use, and to pull in libraries written by other people. Rust answers with three layers: **modules** organize code inside a crate, **crates** are the units the compiler builds, and **Cargo** builds packages of crates and manages their dependencies. This deep dive covers all three, from `mod` and `pub` to `Cargo.toml`, version requirements, workspaces and editions. Every Rust code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition; you can also try the single-file ones in the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · Packages, crates, modules](#packages) · [2 · The module tree](#tree) · [3 · Paths](#paths) · [4 · Visibility](#visibility) · [5 · Structs, enums and privacy](#fields) · [6 · use and the prelude](#use) · [7 · Re-exports](#reexports) · [8 · Cargo.toml and versions](#cargo) · [9 · Workspaces, commands, editions](#workspaces) · [Exercises](#exercises) · [Cheat sheet](#recap)

## How to use this lesson

- Every runnable code block is an example in [`examples/`](examples/). The line under each block gives the command, for example `cargo run -p basics-11-modules-cargo --example s03_paths`.
- Every block that is meant to fail to compile is a file in [`snippets/`](snippets/) whose header names the error it must produce. To see the full compiler message, run `rustc --edition 2024 snippets/<name>.rs`.
- Most examples use inline `mod name { ... }` blocks so that each one stays a single file. The library of this crate also has a real multi-file module tree, `src/shop.rs` and `src/shop/`, which sections 1, 2 and 7 use.
- TOML and shell blocks are not Rust, so they are not compiled; the `Cargo.toml` files they quote are real files in this repository.
- The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-11-modules-cargo` until it passes. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p basics-11-modules-cargo --features solutions`).
- `cargo xtask check course/01-basics/11-modules-cargo` checks every example, snippet and test of this lesson.

<a id="packages"></a>

## 1. Packages, crates and modules

Three words that are easy to mix up:

- A **package** is a directory with a `Cargo.toml`. It is what `cargo new` creates, what you publish to crates.io, and what `-p <name>` selects. A package contains one or more crates.
- A **crate** is one compilation unit: rustc reads one root file, follows its `mod` declarations, and produces one library or one executable. A crate is either a **library crate** (no `main`, meant to be used by other crates) or a **binary crate** (has `fn main`, produces an executable).
- A **module** is a named scope inside a crate. Modules nest, and they decide which names are visible where. They cost nothing at run time; they only exist for the compiler.

Cargo finds a package's crates by convention, so a small `Cargo.toml` is enough:

```text
my-app/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs          library crate `my_app` (its crate root)
│   ├── main.rs         binary crate `my-app` (its crate root)
│   └── bin/
│       └── admin.rs    another binary crate, `admin`
├── examples/
│   └── demo.rs         an example binary: cargo run --example demo
├── tests/
│   └── api.rs          an integration test crate: cargo test
└── benches/            benchmarks: cargo bench
```

The rules: a package has **at most one library crate** and **any number of binary crates**. Each file in `src/bin/`, `examples/`, `tests/` and `benches/` is a separate crate. The library is named after the package with hyphens turned into underscores, because a hyphen is not allowed in a Rust identifier: package `my-app` gives the crate `my_app`.

### Library plus binary in one package

The common shape for an application is a thin `src/main.rs` over a `src/lib.rs` that holds the real code. The binary uses the library **by its crate name**, exactly like an external dependency, and does not declare it with `mod`. This keeps the logic testable and reusable, and the binary sees only the library's public API.

This lesson's package has the same shape. `src/lib.rs` is the library crate `basics_11_modules_cargo`, and each file in `examples/` is a separate binary crate that uses it:

```rust
// examples/s01_using_the_library.rs: a separate binary crate
use basics_11_modules_cargo::{Cart, Money};

fn main() {
    let mut cart = Cart::new();
    cart.add("keyboard", Money::from_cents(4999));
    cart.add("cable", Money::from_cents(899));
    println!("{} items, subtotal {}", cart.len(), cart.subtotal());
    println!("total with tax {}", cart.total());
}
// 2 items, subtotal $58.98
// total with tax $66.06
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s01_using_the_library`

A `src/main.rs` in `my-app` would look the same with `use my_app::...` at the top. The tests in `tests/exercises.rs` work the same way too: they are a separate crate that starts with `use basics_11_modules_cargo::exercises::*;`.

**Quiz:** A package contains `src/lib.rs`, `src/main.rs` and `src/bin/admin.rs`, and nothing else. How many crates does `cargo build` compile from it?

- **A.** 1: a package is a crate
- **B.** 2: one library and one binary
- **C.** 3: one library and two binaries

<details>
<summary>Answer</summary>

**C.** 3: one library and two binaries

Right. `src/lib.rs` is the library crate, `src/main.rs` is a binary named after the package, and `src/bin/admin.rs` is a second binary named `admin`. Both binaries link the library. Plain `cargo run` then stops with an error asking you to choose, so you pass `--bin admin` or `--bin my-app` (or set `default-run` in `[package]`).

</details>

### Pitfalls

- Writing `mod lib;` in `src/main.rs` compiles `lib.rs` a second time, as a module of the binary. Everything is then duplicated, and types from the two copies are different types. Use `use my_app::...` instead.
- The crate name in code uses underscores: `use my_app::...`, never `use my-app::...`.

<a id="tree"></a>

## 2. The module tree and the file layout

Every crate is a tree of modules. The root of the tree is the crate root file (`src/lib.rs` or `src/main.rs`), and its module is called `crate`. You add a child module with `mod name`, either inline with a body in braces or as a declaration that points to another file.

Inline modules are the easiest way to see the tree, so most examples in this lesson use them:

```rust
mod garden {
    pub mod vegetables {
        pub struct Carrot {
            pub length_cm: u32,
        }

        pub fn harvest() -> Carrot {
            Carrot { length_cm: 18 }
        }
    }

    pub mod tools {
        pub fn sharpen() -> &'static str {
            "sharp"
        }
    }
}

fn main() {
    let c = garden::vegetables::harvest();
    println!("carrot, {} cm", c.length_cm);    // carrot, 18 cm
    println!("{}", garden::tools::sharpen());  // sharp
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s02_inline_modules`

The tree it builds:

```text
crate
└── garden
    ├── vegetables
    │   ├── Carrot
    │   └── harvest
    └── tools
        └── sharpen
```

### Modules in files

Replace a module's body with a semicolon, `mod garden;`, and the compiler loads the body from a file instead. Where it looks depends on where the declaration is:

| Declaration | in file | the compiler looks for |
|---|---|---|
| `mod garden;` | `src/main.rs` or `src/lib.rs` | `src/garden.rs` or `src/garden/mod.rs` |
| `mod vegetables;` | `src/garden.rs` or `src/garden/mod.rs` | `src/garden/vegetables.rs` or `src/garden/vegetables/mod.rs` |

So the same tree can be laid out in two styles:

```text
Style 1 (preferred since 2018)       Style 2 (older, still allowed)
src/                                 src/
├── main.rs      mod garden;         ├── main.rs        mod garden;
├── garden.rs    pub mod vegetables; └── garden/
│                pub mod tools;          ├── mod.rs     pub mod vegetables;
└── garden/                              │              pub mod tools;
    ├── vegetables.rs                    ├── vegetables.rs
    └── tools.rs                         └── tools.rs
```

Style 1 avoids an editor full of tabs named `mod.rs`; style 2 keeps each module's code inside its own directory. You may use either, but not both for the same module: with both `garden.rs` and `garden/mod.rs` present, rustc stops with E0761, "file for module `garden` found at both ...".

The important idea: **`mod` declares a module exactly once, in its parent**. It is not `#include` or `import`. Other files reach that module through its path (next section), not by declaring it again.

This crate's own library uses style 1. [`src/lib.rs`](src/lib.rs) declares `pub mod shop;`, and [`src/shop.rs`](src/shop.rs) declares the two children whose code lives in `src/shop/`:

<!-- not checked: this is src/shop.rs itself, compiled as part of this crate's library -->
```rust
//! Module `shop`. Its children live in the `src/shop/` directory.

pub mod cart; // src/shop/cart.rs
mod pricing; // src/shop/pricing.rs, private to shop

// `pricing` is private, but `Money` is part of the public API, so re-export it.
pub use pricing::Money;
```

```rust
use basics_11_modules_cargo::shop;

fn main() {
    // shop::cart is declared with `pub mod cart;` in src/shop.rs,
    // so its code lives in src/shop/cart.rs.
    let mut cart = shop::cart::Cart::new();
    cart.add("mug", shop::Money::from_cents(1250));
    println!("{} item(s), total {}", cart.len(), cart.total());
}
// 1 item(s), total $14.00
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s02_shop_tree`

When the file is missing, the error says where it looked:

```rust
mod util;

fn main() {
    util::help();
}
```

▶ Must fail with E0583: [snippets/s02_mod_without_file.rs](snippets/s02_mod_without_file.rs)

```text
error[E0583]: file not found for module `util`
  = help: to create the module `util`, create file "util.rs" or "util/mod.rs"
```

(There is also a `#[path = "file.rs"]` attribute that overrides the location. This crate's `src/lib.rs` uses it to load `solutions.rs` in place of `exercises.rs` when the `solutions` feature is on. Outside tricks like that, stick to the conventions.)

**Quiz:** `server` needs the `config` module that is defined at the crate root. A colleague writes `mod config;` inside `server`. What happens?

```rust
mod config {
    pub fn port() -> u16 {
        8080
    }
}

mod server {
    mod config;

    pub fn start() -> u16 {
        config::port()
    }
}
```

- **A.** It compiles: `mod config;` imports the existing module
- **B.** Compile error: rustc looks for a new file, `server/config.rs`, and does not find it
- **C.** It compiles, but `server` gets an empty copy of `config`

<details>
<summary>Answer</summary>

**B.** Compile error: rustc looks for a new file, `server/config.rs`, and does not find it

Right. `mod config;` inside `server` declares a *new* module `crate::server::config`, whose body must come from `server/config.rs` or `server/config/mod.rs`. The error is E0583, and its note even says "if there is a `mod config` elsewhere in the crate already, import it with `use crate::...` instead". The fix is `use crate::config;`, or calling `crate::config::port()` (or `super::config::port()`) directly.

▶ Must fail with E0583: [snippets/quiz_s02_mod_inside_module.rs](snippets/quiz_s02_mod_inside_module.rs)

</details>

### Pitfalls

- A file that no `mod` declaration reaches is not compiled at all, and you get no warning about it. If your edits seem to be ignored, check that the module is declared in its parent.
- File names follow module names: `mod http_client;` needs `http_client.rs`. Hyphens are not allowed in module names.

<a id="paths"></a>

## 3. Paths: crate, self and super

To use an item in another module you name it with a **path**, segments joined by `::`. A path is either:

- **absolute**: it starts with `crate` (the root of the current crate) or with the name of an external crate such as `std`;
- **relative**: it starts with `self` (the current module), `super` (the parent module) or a name that is in scope in the current module.

```rust
mod kitchen {
    pub fn sink() -> &'static str {
        "sink"
    }

    pub mod oven {
        pub fn bake() -> String {
            let t = self::temperature(); // relative: this module (oven)
            let s = super::sink();       // relative: the parent (kitchen)
            let l = crate::lights();     // absolute: from the crate root
            format!("bake at {t}, next to the {s}, {l}")
        }

        fn temperature() -> u32 {
            200
        }
    }
}

fn lights() -> &'static str {
    "lights on"
}

fn main() {
    println!("{}", kitchen::oven::bake());   // relative to the crate root
    println!("{}", crate::kitchen::sink());  // absolute
}
// bake at 200, next to the sink, lights on
// sink
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s03_paths`

`self::temperature()` and plain `temperature()` mean the same thing; `self::` only makes it explicit. `super` can be repeated (`super::super::x`) and may follow a leading `self`, but it may not appear after a name.

Which to choose? Absolute `crate::` paths keep working when you move the *calling* code to another module; relative `super::` paths keep working when you move a whole subtree together. A common style is `crate::` for anything far away and `super::` only for the direct parent, especially in `mod tests`.

**Quiz:** What does `outer::inner::show()` print?

```rust
fn name() -> &'static str { "root" }

mod outer {
    pub fn name() -> &'static str { "outer" }

    pub mod inner {
        pub fn name() -> &'static str { "inner" }

        pub fn show() {
            println!("{} {} {} {}", name(), self::name(), super::name(), crate::name());
        }
    }
}
```

- **A.** `inner inner outer root`
- **B.** `root inner outer root`
- **C.** `inner outer root root`

<details>
<summary>Answer</summary>

**A.** `inner inner outer root`

Right. A bare name is looked up in the current module first, so `name()` is `self::name()`. `super` is `outer` and `crate` is the root. Names from enclosing modules are not in scope automatically; that is the next quiz.

▶ Run: `cargo run -p basics-11-modules-cargo --example quiz_s03_which_name`

</details>

**Quiz:** Does `orders::checkout` compile?

```rust
mod billing {
    pub fn invoice() -> u32 {
        42
    }
}

mod orders {
    pub fn checkout() -> u32 {
        billing::invoice()
    }
}
```

- **A.** Yes: `billing` is a sibling, so its name is visible
- **B.** No: inside `orders`, the name `billing` is not in scope

<details>
<summary>Answer</summary>

**B.** No: inside `orders`, the name `billing` is not in scope

Right. A relative path starts in the current module, and `orders` has no item named `billing`. The error is E0433, "cannot find module or crate `billing` in this scope", and rustc suggests `use crate::billing;`. Write `super::billing::invoice()`, `crate::billing::invoice()`, or add that `use`. Unlike many languages, Rust does not search enclosing scopes for item names.

▶ Must fail with E0433: [snippets/quiz_s03_sibling_needs_super.rs](snippets/quiz_s03_sibling_needs_super.rs)

</details>

### Pitfalls

- External crates are in scope in every module, so `std::fmt` works anywhere without `crate::` or `super::`. If you name a module of your own `std`, a leading `::` (`::std::fmt`) still means the external crate.
- Paths reach items, not local variables. Associated functions and enum variants are reached through their type: `Vec::new`, `Option::Some`.

<a id="visibility"></a>

## 4. Visibility: private by default, pub and its restricted forms

Everything in Rust is **private by default**. The rule for a private item is short:

> A private item is visible in the module where it is declared and in all of that module's descendants.

So children can use their parents' (and grandparents') private items, but parents cannot use their children's private items. `pub` and its restricted forms widen the set of modules that may use an item:

| Visibility | Visible in |
|---|---|
| (nothing), `pub(self)` | the declaring module and its descendants |
| `pub(super)` | the parent module and its descendants |
| `pub(in crate::a::b)` | that module and its descendants; it must be an ancestor of the declaring module |
| `pub(crate)` | the whole current crate |
| `pub` | everywhere its parent module is visible, including other crates |

```rust
mod network {
    pub fn connect() -> String {
        format!("connected via {}", handshake())
    }

    fn handshake() -> &'static str {             // private: network and its descendants
        "tls"
    }

    pub mod server {
        pub(crate) fn start() -> &'static str {  // the whole crate
            "server up"
        }

        pub(super) fn port() -> u16 {            // network and its descendants
            8080
        }

        pub(in crate::network) fn token() -> &'static str { // same scope as pub(super) here
            "t0k3n"
        }

        pub fn status() -> String {
            // a child may use its ancestors' private items
            format!("{} on {}", super::handshake(), port())
        }
    }

    pub fn describe() -> String {
        format!("port {}, token {}", server::port(), server::token())
    }
}

fn main() {
    println!("{}", network::connect());        // connected via tls
    println!("{}", network::server::start());  // server up
    println!("{}", network::server::status()); // tls on 8080
    println!("{}", network::describe());       // port 8080, token t0k3n
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s04_visibility_levels`

Calling `network::handshake()` from `main` fails with E0603, "function `handshake` is private" ([snippets/s04_private_function.rs](snippets/s04_private_function.rs)). Note that `main` is in the crate root, which is `network`'s *parent*: being an ancestor does not help.

A `pub` item is only as reachable as the modules on the path to it. `pub` on an item inside a private module means "as visible as my parent", and the private module still blocks code outside it. The library of this crate uses that deliberately: `shop::pricing` is private, `Money` inside it is `pub`, and `shop.rs` re-exports `Money` (section 7) so that outside code can reach it without reaching `pricing`.

`pub(in path)` takes a path that starts with `crate`, `self` or `super`, and it must name an ancestor. `pub(in crate::x)` on an item in `crate::a::b` fails with E0742, "visibilities can only be restricted to ancestor modules" ([snippets/s04_pub_in_not_ancestor.rs](snippets/s04_pub_in_not_ancestor.rs)). In practice `pub(crate)` and `pub(super)` cover almost every need.

### Methods and trait impls

Methods and associated functions in an inherent `impl` block are private unless marked `pub`, even when the type is `pub`. This lets a type keep helper methods to itself:

```rust
mod account {
    pub struct Ledger {
        pub entries: Vec<i64>,
    }

    impl Ledger {
        pub fn total(&self) -> i64 {
            self.checked_sum()
        }

        fn checked_sum(&self) -> i64 {
            self.entries.iter().sum()
        }
    }
}

fn main() {
    let l = account::Ledger { entries: vec![5, -2] };
    println!("{}", l.total());
    println!("{}", l.checked_sum()); // error[E0624]: method `checked_sum` is private
}
```

▶ Must fail with E0624: [snippets/s04_private_method.rs](snippets/s04_private_method.rs)

Methods in a **trait impl** have no visibility of their own: they are exactly as visible as the trait. Writing `pub fn` inside `impl Greet for Robot` is E0449, "visibility qualifiers are not permitted here", with the note "trait items always share the visibility of their trait" ([snippets/s04_pub_in_trait_impl.rs](snippets/s04_pub_in_trait_impl.rs)). To use a trait's methods, the trait itself must be visible and in scope (section 6).

**Quiz:** `port` is `pub(super)` inside `network::server`. Which call in `main` compiles?

```rust
mod network {
    pub mod server {
        pub(super) fn port() -> u16 {
            8080
        }
    }

    pub fn port() -> u16 {
        server::port()
    }
}

fn main() {
    println!("{}", network::port());          // call 1
    println!("{}", network::server::port());  // call 2
}
```

- **A.** Both: `main` is an ancestor of `server`
- **B.** Only call 1
- **C.** Neither: `server::port()` inside `network` is already an error

<details>
<summary>Answer</summary>

**B.** Only call 1

Right. `pub(super)` makes `port` visible in `network` and below, so `network::port` may call it, and `network::port` itself is `pub`. Call 2 comes from the crate root, which is outside that scope: E0603, "function `port` is private".

▶ Must fail with E0603: [snippets/quiz_s04_pub_super_from_root.rs](snippets/quiz_s04_pub_super_from_root.rs)

</details>

**Quiz:** Does `outer::inner::f()` compile from `main`?

```rust
mod outer {
    mod inner {
        pub fn f() -> u32 {
            1
        }
    }

    pub fn g() -> u32 {
        inner::f()
    }
}
```

- **A.** Yes: `f` is `pub`
- **B.** No: E0603, module `inner` is private

<details>
<summary>Answer</summary>

**B.** No: E0603, module `inner` is private

Right. Every segment of the path must be visible from where you write it. `inner` is private to `outer`, so `main` cannot name it, however public `f` is. rustc adds "function `f` is not publicly re-exported", pointing at the fix: `pub use inner::f;` in `outer`, or `pub mod inner`.

▶ Must fail with E0603: [snippets/quiz_s04_pub_fn_in_private_mod.rs](snippets/quiz_s04_pub_fn_in_private_mod.rs)

</details>

### Pitfalls

- A `pub fn` that returns or takes a private type compiles, with the warning "type `Secret` is more private than the item `leak`" ([snippets/s04_private_type_in_pub_fn.rs](snippets/s04_private_type_in_pub_fn.rs)). Callers outside the module then cannot use the result. Make the type as public as the function.
- In a binary crate nothing is exported, so an unused `pub fn` still gets a `dead_code` warning. In a library, `pub` items reachable from the root count as used.
- Default to private, then widen as little as needed: `pub(crate)` for helpers shared inside the crate, `pub` only for the API you promise to keep.

<a id="fields"></a>

## 5. Structs, enums and privacy

Visibility also applies to fields. Making a struct `pub` makes its *name* public; **each field stays private unless it is marked `pub` too**. That is how Rust protects invariants: if the fields are private, the only way to create or change the value from outside is through the methods you provide.

```rust
mod users {
    #[derive(Debug)]
    pub struct User {
        pub name: String,
        id: u32, // private
    }

    impl User {
        pub fn new(name: &str) -> User {
            User { name: name.to_string(), id: next_id() } // fine inside `users`
        }

        pub fn id(&self) -> u32 { // a read-only accessor
            self.id
        }
    }

    fn next_id() -> u32 {
        7
    }
}

fn main() {
    let mut u = users::User::new("ada");
    u.name.push_str(" lovelace");        // pub field: read and write
    println!("{} #{}", u.name, u.id());  // ada lovelace #7
    println!("{u:?}");                   // Debug still shows every field
}
// ada lovelace #7
// User { name: "ada lovelace", id: 7 }
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s05_private_fields`

Outside `users`, two things are now impossible:

```rust
let u = users::User { name: "ada".to_string(), id: 1 };
// error[E0451]: field `id` of struct `User` is private

println!("{}", u.id);
// error[E0616]: field `id` of struct `User` is private
// help: a method `id` also exists, call it with parentheses
```

▶ Must fail with E0451: [snippets/s05_construct_private_field.rs](snippets/s05_construct_private_field.rs) · Must fail with E0616: [snippets/s05_read_private_field.rs](snippets/s05_read_private_field.rs)

A field and a method may share a name, as `id` does here. That is the usual getter style in Rust: `u.id()`, not `u.get_id()`.

Tuple structs follow the same rule. If any field is private, the constructor function `Meters(..)` is private as well: `units::Meters(-1.0)` outside the module is E0603, "tuple struct constructor `Meters` is private", with the note "a constructor is private if any of the fields is private" ([snippets/s05_tuple_struct_private.rs](snippets/s05_tuple_struct_private.rs)). The newtype lesson builds on exactly this; see [Newtype](../../03-patterns/01-newtype/README.md).

### Enums are different: variants are public

An enum's variants, and the fields inside them, have no visibility of their own. If the enum is `pub`, all of its variants are `pub`. That makes sense: code that matches on an enum must be able to see every variant.

```rust
mod accounts {
    #[derive(Debug)]
    pub enum Status {
        Active,
        Suspended { reason: String, days: u32 },
    }
}

use accounts::Status;

fn main() {
    let s = Status::Suspended { reason: "spam".to_string(), days: 3 };
    match &s {
        Status::Active => println!("active"),
        Status::Suspended { reason, days } => println!("suspended {days} days: {reason}"),
    }
    println!("{:?}", Status::Active);
}
// suspended 3 days: spam
// Active
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s05_enum_variants`

If you need a type whose contents users cannot build or inspect, use a struct with private fields (possibly wrapping a private enum). The `#[non_exhaustive]` attribute is a softer tool for libraries: other crates may still use the type, but they must add a wildcard (`_` or `..`) when matching it, and they cannot build a `#[non_exhaustive]` struct with a literal, so you can add variants or fields later without a breaking change. It has no effect inside the defining crate.

**Quiz:** `Options` derives `Default` and has a private `retries` field. Does struct update syntax get around the privacy?

```rust
mod cfg {
    #[derive(Debug, Default)]
    pub struct Options {
        pub verbose: bool,
        retries: u32,
    }
}

fn main() {
    let o = cfg::Options { verbose: true, ..Default::default() };
}
```

- **A.** Yes: you only wrote the public field
- **B.** No: E0451, the `..` part still sets the private field
- **C.** No: `Default` cannot be derived for a struct with private fields

<details>
<summary>Answer</summary>

**B.** No: E0451, the `..` part still sets the private field

Right. rustc points at `..Default::default()` and says "field `retries` is private". Struct literal syntax, with or without `..`, needs every field to be visible. The fix is a constructor inside the module, where `Options { verbose: true, ..Default::default() }` is allowed; `Default::default()` itself is public, so `cfg::Options::default()` from outside is fine too.

▶ Must fail with E0451: [snippets/quiz_s05_struct_update_private.rs](snippets/quiz_s05_struct_update_private.rs) · The fix: `cargo run -p basics-11-modules-cargo --example quiz_s05_fix_with_constructor`

</details>

### Pitfalls

- `#[derive(Debug)]` prints private fields too. Privacy controls code, not output; do not rely on it to hide secrets from logs.
- Making all fields `pub` "for now" is hard to undo later: every struct literal and field access outside the module breaks when you take it back.

<a id="use"></a>

## 6. use, as, nested and glob imports, and the prelude

Long paths get tedious. A `use` declaration creates a **short name in the current module** for an item somewhere else:

```rust
use std::collections::HashMap;     // a type: import the type itself
use std::fmt;                      // traits and functions: import the parent module
use std::fmt::Result as FmtResult; // `as` avoids a clash with the prelude's Result
use std::io::{self, Write};        // nested: io itself and io::Write

mod geometry {
    pub mod shapes {
        pub fn area(w: f64, h: f64) -> f64 {
            w * h
        }
    }
}

use geometry::shapes; // call it as shapes::area, so readers see where it comes from

struct Tag(&'static str);

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> FmtResult {
        write!(f, "<{}>", self.0)
    }
}

fn main() -> io::Result<()> {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    *counts.entry("a").or_insert(0) += 2;
    let mut out = io::stdout();
    writeln!(out, "{} {} {:?}", Tag("b"), shapes::area(2.0, 3.0), counts.get("a"))?;
    Ok(())
}
// <b> 6 Some(2)
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s06_use_idioms`

The idioms in that file are the ones most Rust code follows:

- **Functions:** import the parent module and call `shapes::area(..)`. A bare `area(..)` would hide where it comes from.
- **Types, traits and enums:** import the item itself: `HashMap`, `Write`. Methods of a trait can only be called when the trait is in scope, which is why `writeln!` on `io::Stdout` needs `use std::io::Write`.
- **Name clashes:** keep the parent (`fmt::Result` vs `io::Result`) or rename with `as`. Two imports of the same name are E0252, "the name `Result` is defined multiple times", and rustc suggests `as` ([snippets/s06_name_clash.rs](snippets/s06_name_clash.rs)).
- **Nested imports** group items with a common prefix: `use std::io::{self, Write};` imports `io` and `io::Write`. `self` in the braces stands for the prefix itself.

`use` paths are written like any other path: `use crate::shop::cart::Cart;`, `use super::helpers;`, `use self::inner::Thing;`. A `use` can also appear inside a function or block, where its name is visible only in that block.

### Glob imports and `use super::*`

`use path::*` imports every name in `path` that is visible from where you write it (so `use super::*` includes the parent's private items). Explicit imports and local items take priority over glob imports, so a glob never silently replaces a name you defined. Globs are common in three places: test modules (`use super::*;`), preludes (section 7), and enum variants inside a function.

```rust
use std::cmp::max;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Green,
}

fn brightness(c: Color) -> u8 {
    match c {
        Color::Red => 76,
        Color::Green => 150,
    }
}

mod report {
    use super::*; // everything the parent has in scope: Color, brightness, max

    pub fn brightest() -> u8 {
        max(brightness(Color::Red), brightness(Color::Green))
    }
}

fn main() {
    use Color::*; // glob over the variants, handy inside a function
    let all = [Red, Green];
    println!("{all:?} {}", report::brightest()); // [Red, Green] 150
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s06_glob_and_super`

`use super::*` picks up `max` too, because a `use` declaration is itself an item of the module it is in (a private one), so a child can see it like any other private item of its parent.

### The prelude

Some names work in every module with no `use` at all: `Vec`, `String`, `Option`, `Some`, `Box`, `Clone`, `Iterator` and so on. They come from the **standard prelude**, which the compiler imports into every module of every crate as if you had written a glob import. Which prelude depends on the edition: 2021 added `TryFrom`, `TryInto` and `FromIterator`, and 2024 added `Future` and `IntoFuture`. External crates (`std`, `core`, and every dependency in `Cargo.toml`) are also in scope everywhere, through the *extern prelude*. Macros such as `println!` come from std as well.

```rust
fn main() {
    let v: Vec<u8> = Vec::from_iter(1..4);          // Vec and FromIterator
    let s: String = v.iter().map(|n| n.to_string()).collect(); // String, ToString, Iterator
    let small = u8::try_from(300_i32).ok();         // TryFrom, Option (2021 prelude and later)
    let boxed: Box<dyn Fn(u8) -> u8> = Box::new(|x| x * 2);
    println!("{v:?} {s} {small:?} {}", boxed(21)); // [1, 2, 3] 123 None 42

    // The same items, by their full path:
    let w: std::vec::Vec<u8> = std::prelude::rust_2024::Vec::new();
    println!("{}", w.len());                       // 0
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s06_prelude`

Anything outside the prelude needs a `use` or a full path: `HashMap`, `fmt::Display`, `io::Write`, `Rc`, `Ordering`.

**Quiz:** `max` is imported at the crate root. Does `scores::best` compile?

```rust
use std::cmp::max;

mod scores {
    pub fn best(a: u32, b: u32) -> u32 {
        max(a, b)
    }
}
```

- **A.** Yes: the import applies to the whole file
- **B.** No: E0425, `max` is not in scope inside `scores`
- **C.** Yes, but with an "unused import" warning

<details>
<summary>Answer</summary>

**B.** No: E0425, `max` is not in scope inside `scores`

Right. A `use` binds a name in one module only, not in the file and not in child modules. rustc says "cannot find function `max` in this scope" and offers two fixes: `use crate::max;` (the root's import is a private item that children can see) or `use std::cmp::max;`. This is why every `mod tests` starts with `use super::*;`.

▶ Must fail with E0425: [snippets/quiz_s06_use_not_inherited.rs](snippets/quiz_s06_use_not_inherited.rs)

</details>

### Pitfalls

- An unused `use` is a warning. `cargo clippy` and rust-analyzer can remove them for you.
- Avoid globs over other people's modules in library code: a new item in a future version of that module can clash with yours. Explicit imports are clearer to readers too.

<a id="reexports"></a>

## 7. Re-exports: shaping a public API

`pub use` does two things at once: it imports a name, and it makes that name part of the current module's public interface. This is called a **re-export**, and it lets you organize files for yourself while presenting a different, simpler structure to your users.

```rust
mod numbers {
    mod parser { // private: an implementation detail
        pub fn parse(s: &str) -> Vec<i64> {
            s.split(',').filter_map(|p| p.trim().parse().ok()).collect()
        }
    }

    mod stats {
        pub fn mean(v: &[i64]) -> Option<f64> {
            if v.is_empty() {
                return None;
            }
            Some(v.iter().sum::<i64>() as f64 / v.len() as f64)
        }
    }

    // The public API: flat, and independent of the file layout above.
    pub use parser::parse;
    pub use stats::mean;

    // A prelude module: one glob import gives users the common items.
    pub mod prelude {
        pub use super::{mean, parse};
    }
}

use numbers::prelude::*;

fn main() {
    let v = parse("3, 4, x, 5");
    println!("{v:?} {:?}", mean(&v));              // [3, 4, 5] Some(4.0)
    println!("{:?}", numbers::mean(&[]));          // None
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s07_pub_use_facade`

Users call `numbers::parse` and never learn that a `parser` module exists. You can later split `parser` into five files, or merge `stats` into it, and no user code changes. The standard library does this everywhere: `std::collections::HashMap` is defined in a private module `std::collections::hash::map` and re-exported.

This crate's [`src/lib.rs`](src/lib.rs) does it too, with `pub use shop::cart::Cart;` and `pub use shop::Money;`. A re-export is another *name* for the same item, not a copy:

```rust
use basics_11_modules_cargo::Cart;            // the re-export in src/lib.rs
use basics_11_modules_cargo::shop::cart;      // the module where Cart is defined

fn count(c: &cart::Cart) -> usize {
    c.len()
}

fn main() {
    let c = Cart::new();          // made through one path...
    println!("{}", count(&c));    // ...accepted through the other: 0
    println!("{}", std::any::type_name::<Cart>());
}
// 0
// basics_11_modules_cargo::shop::cart::Cart
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s07_reexport_same_item`

`type_name` still reports where `Cart` is defined. (Its exact output is a debugging aid, not a stable format, and may change between compiler versions.)

### What you can re-export

A re-export cannot make anything more visible than it already is:

- Re-exporting an item you cannot see at all is E0603, the same error as using it ([snippets/s07_reexport_private.rs](snippets/s07_reexport_private.rs)).
- `pub use` of a `pub(crate)` item is E0364 (for a module, E0365); see the quiz below.
- `pub(crate) use` is fine for internal shortcuts: other modules of your crate write `crate::Thing`, users never see it.

When the original module is private, rustdoc documents the item where it is re-exported, so the documentation follows the API you designed, not your file layout. A library can also re-export a dependency (`pub use regex;`) or some of its types when they appear in its own API, so users get the exact matching version. Preludes such as `numbers::prelude` are covered in more depth in [Extension and sealed traits](../../03-patterns/10-extension/README.md).

**Quiz:** `parse` is `pub(crate)`. What does `pub use numbers::parse;` at the crate root do?

```rust
mod numbers {
    pub(crate) fn parse(s: &str) -> Vec<i64> {
        s.split(',').filter_map(|p| p.trim().parse().ok()).collect()
    }
}

pub use numbers::parse;
```

- **A.** It makes `parse` public: the `pub use` decides
- **B.** Compile error: `parse` is only public within the crate and cannot be re-exported outside
- **C.** It compiles, and `parse` stays `pub(crate)`

<details>
<summary>Answer</summary>

**B.** Compile error: `parse` is only public within the crate and cannot be re-exported outside

Right. That is E0364, with the note "consider marking `parse` as `pub` in the imported module". A re-export may narrow visibility (`pub(crate) use` of a `pub` item) but never widen it. Write `pub(crate) use` if you only wanted the shortcut, or make `parse` `pub`.

▶ Must fail with E0364: [snippets/quiz_s07_reexport_crate_visible.rs](snippets/quiz_s07_reexport_crate_visible.rs)

</details>

### Pitfalls

- Every `pub use` in a library is a promise. Removing or renaming it later is a breaking change, just like removing the item.
- Don't re-export the same item under several names "for convenience". One canonical path per item keeps the docs and error messages clear.

<a id="cargo"></a>

## 8. Cargo.toml, versions and Cargo.lock

`Cargo.toml` is the manifest of a package. Here is a typical one, with the parts you will meet most often:

```toml
[package]
name = "my-app"            # the package name; the library crate becomes my_app
version = "0.3.1"          # semantic version: MAJOR.MINOR.PATCH
edition = "2024"           # language edition for every crate in this package
rust-version = "1.85"      # oldest compiler you support (optional)
description = "Does one thing well"
license = "MIT OR Apache-2.0"

[dependencies]
serde = { version = "1.0", features = ["derive"] }  # from crates.io
regex = "1.11"                                      # short form: just a version
my-utils = { path = "../my-utils" }                 # a local package
tool = { git = "https://github.com/example/tool", tag = "v0.4.0" }
fancy = { version = "0.9", optional = true }        # only with a feature that enables it

[dev-dependencies]         # only for tests, examples and benchmarks
proptest = "1"

[build-dependencies]       # only for build.rs, the build script
cc = "1"

[features]
default = []
pretty = ["dep:fancy"]     # `cargo build --features pretty` turns on the optional dependency
```

The manifest of this lesson is much smaller, because the workspace (section 9) supplies the edition:

```toml
[package]
name = "basics-11-modules-cargo"
version = "0.1.0"
edition.workspace = true
publish = false
description = "Modules, crates and Cargo"

[features]
# Swap the exercise stubs for the reference solutions: cargo test -p basics-11-modules-cargo --features solutions
solutions = []

[dependencies]
```

Cargo passes some of these values to the compiler as environment variables, so code can read them:

```rust
fn main() {
    // env! reads variables that Cargo sets while compiling, from Cargo.toml.
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("{}", env!("CARGO_PKG_DESCRIPTION"));
    // true in the dev profile, false with --release (unless the profile says otherwise)
    println!("debug assertions: {}", cfg!(debug_assertions));
}
// basics-11-modules-cargo 0.1.0
// Modules, crates and Cargo
// debug assertions: true
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s08_package_info` (with `--release`, the last line says `false`)

### Version requirements

A version in `[dependencies]` is a **requirement**, not a pinned version. Cargo picks the newest published version that satisfies it. Crates follow semantic versioning: a change in the leftmost non-zero part of the version (`1.x.y` → `2.0.0`, or `0.2.x` → `0.3.0`) may break you; anything else should not.

| Requirement | Means | Matches | Does not match |
|---|---|---|---|
| `"1.2.3"` or `"^1.2.3"` | `>=1.2.3, <2.0.0` | 1.2.3, 1.9.0 | 1.2.2, 2.0.0 |
| `"1.2"` | `>=1.2.0, <2.0.0` | 1.2.0, 1.30.1 | 1.1.9 |
| `"0.2.3"` | `>=0.2.3, <0.3.0` | 0.2.9 | 0.3.0 |
| `"0.0.3"` | `>=0.0.3, <0.0.4` | 0.0.3 | 0.0.4 |
| `"~1.2.3"` | `>=1.2.3, <1.3.0` | 1.2.9 | 1.3.0 |
| `"~1.2"` | `>=1.2.0, <1.3.0` | 1.2.0 | 1.3.0 |
| `"=1.0.0"` | exactly 1.0.0 | 1.0.0 | 1.0.1 |
| `">=1.4, <1.8"` | a range | 1.5.0 | 1.8.0 |
| `"*"` | any version | | (not allowed on crates.io) |

The bare form is the caret (`^`) form, and it is what nearly everyone writes. Use `~` to allow only patch updates, and `=` only when you truly must pin. Exercise 2 implements the `^`, `~` and `=` rules.

### Cargo.lock

The first build resolves every requirement to one exact version and records the result, for the whole dependency graph, in `Cargo.lock`. Later builds use the lock file, so everyone builds the same versions until someone runs `cargo update` (all dependencies) or `cargo update -p serde` (one). Adding a dependency to `Cargo.toml` changes only what is needed.

**Commit `Cargo.lock`** for applications: it makes builds reproducible. For libraries, the Cargo team's guidance since 2023 is that committing it is a sensible default too (it gives CI a known-good state). It only affects builds *of* the library itself: when your library is used as a dependency, its lock file is ignored and the application's lock file decides.

### Profiles

A profile is a set of compiler settings. `cargo build` uses `dev`; `cargo build --release` uses `release`. The defaults:

| Setting | `dev` | `release` |
|---|---|---|
| `opt-level` | 0 (fast compile) | 3 (fast code) |
| `debug` (debug info) | yes | no |
| `debug-assertions` | on | off |
| `overflow-checks` | on (overflow panics) | off (overflow wraps) |

You can change them in the root `Cargo.toml`, for example `[profile.release]` with `lto = true` and `codegen-units = 1` for a smaller, faster binary, or `panic = "abort"` to skip unwinding. `cargo test` uses `dev` settings and `cargo bench` uses `release` settings.

### Features, briefly

Features are named switches that turn on optional code (`#[cfg(feature = "pretty")]`) and optional dependencies. They are additive: if any crate in the graph enables a feature of a dependency, it is on for everyone, so a feature must never remove functionality. This lesson's `solutions` feature is a small example: `src/lib.rs` uses `#[cfg(feature = "solutions")]` to swap the exercise stubs for the reference solutions. The Advanced deep dive [Cargo features, cfg and build scripts](../../02-advanced/10-cargo-features/README.md) covers them in depth.

**Quiz:** A package depends on `serde = "1.0.200"`, and `Cargo.lock` is deleted. Published versions include 1.0.199, 1.0.228 and 2.0.0. Which version does the next build pick?

- **A.** 1.0.200 exactly
- **B.** 1.0.228
- **C.** 2.0.0, the newest

<details>
<summary>Answer</summary>

**B.** 1.0.228

Right. `"1.0.200"` means `^1.0.200`: at least 1.0.200 and below 2.0.0, so Cargo takes the newest version in that range. 1.0.199 is too old, and 2.0.0 is a new major version that may break the API. Had the requirement been `"0.8.5"`, the range would be `>=0.8.5, <0.9.0`, because for `0.x` versions the minor number is the "breaking" one. The tests of exercise 2 check these cases.

</details>

### Pitfalls

- Don't use `"*"` or very loose ranges in a library: a future major version will break your users' builds.
- `default-features = false` on a dependency turns off its default features; you then list the ones you need in `features`.
- A version requirement does not guarantee you are *tested* against the oldest version it allows. On nightly, `cargo update -Z minimal-versions` lets you test that.

<a id="workspaces"></a>

## 9. Workspaces, everyday commands and editions

### The commands you use every day

```sh
cargo new hello            # a new binary package (cargo new --lib mylib for a library)
cargo init                 # the same, in an existing directory
cargo check                # type-check only, no code generation: the fastest feedback
cargo build                # compile into target/debug (--release: target/release)
cargo run                  # build and run the binary (-- args are passed to the program)
cargo run --example demo   # build and run examples/demo.rs
cargo test                 # unit tests, integration tests in tests/, and doc tests
cargo doc --open           # build the HTML docs for your crate and its dependencies
cargo fmt                  # format the code with rustfmt
cargo clippy               # lints beyond the compiler's own warnings
cargo add serde --features derive   # add a dependency to Cargo.toml
cargo add proptest --dev            # ...to [dev-dependencies]
cargo update               # move Cargo.lock to the newest allowed versions
cargo tree                 # show the dependency graph
```

`cargo fmt` and `cargo clippy` are installed as rustup components (this repository's `rust-toolchain.toml` lists both).

### Workspaces

A **workspace** is a set of packages that share one `Cargo.lock`, one `target/` directory and one place for common settings. This repository is a workspace; here is its root `Cargo.toml` in full:

```toml
[workspace]
resolver = "3"
members = ["course/*/[0-9]*", "course/02-advanced/08-macros/derive", "xtask"]

[workspace.package]
edition = "2024"

[workspace.dependencies]
tokio = { version = "1.54", features = ["full"] }
syn = { version = "2", features = ["full"] }
quote = "1"
proc-macro2 = "1"
```

Line by line:

- `[workspace]` without a `[package]` makes this a **virtual workspace**: the root is not itself a package.
- `members` lists the packages, and globs are allowed. `course/*/[0-9]*` matches every lesson directory such as `course/01-basics/11-modules-cargo` and every part's `00-overview`. The derive macro crate of the macros lesson and the `xtask` checker are added by name.
- `resolver = "3"` picks the dependency resolver. In a package it follows from the edition (2024 means `"3"`), but a virtual workspace has no edition, so it is set explicitly. Resolver 3 prefers dependency versions that support the `rust-version` you declared.
- `[workspace.package]` holds fields that members inherit with `edition.workspace = true`, as every lesson's `Cargo.toml` does.
- `[workspace.dependencies]` declares versions once. A member that needs one writes `tokio = { workspace = true }` (the async lesson does), so every package uses the same version.

Inside a workspace, `-p` picks the package: `cargo test -p basics-11-modules-cargo`. Commands without `-p` in the root apply to all members. Members depend on each other with `path` dependencies, as the macros lesson does with `advanced-08-macros-derive = { path = "derive" }`. Finally, `.cargo/config.toml` in the root defines the alias that makes `cargo xtask check` run the `xtask` package.

### Editions

An **edition** is a set of changes to the language that are opt-in per crate: 2015, 2018, 2021 and 2024 (stable since Rust 1.85). It is set with `edition` in `Cargo.toml` (`rustc --edition 2024` directly). Editions can change syntax, keywords, the prelude and some lint levels, but every edition compiles to the same kind of code, and **crates of different editions link together freely**: a 2024 crate can depend on a 2015 crate and the other way round. That is how Rust changes without splitting the ecosystem.

| Edition | Highlights |
|---|---|
| 2018 | the module system of this lesson: `crate::` paths, no `extern crate`, `foo.rs` next to a `foo/` directory instead of `mod.rs`; `dyn Trait`; `async`/`await` keywords |
| 2021 | `TryFrom`, `TryInto`, `FromIterator` in the prelude; closures capture individual fields; arrays iterate by value; resolver 2 by default |
| 2024 | `Future` and `IntoFuture` in the prelude; `gen` is a reserved keyword; `unsafe extern` blocks and `#[unsafe(no_mangle)]`; `impl Trait` return types capture all lifetimes in scope; shorter temporary lifetimes in `if let` and block tail expressions; resolver 3 |

A reserved keyword is a good example of an edition change. This compiles in 2021, but not in 2024:

```rust
fn gen(seed: u32) -> u32 {
    seed * 31 % 100
}
```

▶ Must fail: [snippets/s09_gen_is_reserved.rs](snippets/s09_gen_is_reserved.rs)

```text
error: expected identifier, found reserved keyword `gen`
help: escape `gen` to use it as an identifier
  |
4 | fn r#gen(seed: u32) -> u32 {
  |    ++
```

The escape is a **raw identifier**, `r#name`, which lets a 2024 crate keep calling a function named `gen` in an older crate:

```rust
fn r#gen(seed: u32) -> u32 {
    seed * 31 % 100
}

fn main() {
    let r#gen = r#gen(7);
    println!("{}", r#gen); // 17
}
```

▶ Run: `cargo run -p basics-11-modules-cargo --example s09_raw_identifier`

To move a crate to a new edition, run `cargo fix --edition`, which rewrites the code that would change meaning, then update `edition` in `Cargo.toml`. The [Edition Guide](https://doc.rust-lang.org/edition-guide/) lists every change. The unsafe-related 2024 changes are covered in [Unsafe and FFI](../../02-advanced/09-unsafe-ffi/README.md).

**Quiz:** Your crate uses edition 2024. One of its dependencies was written for edition 2018 and has a public function named `gen`. What happens?

- **A.** You cannot depend on it until it moves to 2024
- **B.** It builds; the dependency is compiled as 2018, and you call its function as `r#gen`
- **C.** Cargo compiles the dependency as 2024 too, so the dependency fails to build

<details>
<summary>Answer</summary>

**B.** It builds; the dependency is compiled as 2018, and you call its function as `r#gen`

Right. Each crate is compiled with the edition from its own `Cargo.toml`. Only your crate's source is parsed with 2024 rules, where `gen` is a keyword, so you write `dep::r#gen(7)`.

</details>

### Pitfalls

- `cargo check` is much faster than `cargo build`; use it while editing, and let rust-analyzer run it for you.
- In a workspace, run `cargo` commands from the root or pass `-p`; running them in a member directory still uses the shared `target/` and `Cargo.lock`.
- The edition is per package, not per workspace, unless members inherit it with `edition.workspace = true`.

<a id="exercises"></a>

## Exercises

Each exercise is a `todo!()` stub in [`src/exercises.rs`](src/exercises.rs). Try it first, then open the hint, then the solution. Check your work with:

```sh
cargo test -p basics-11-modules-cargo
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-11-modules-cargo --features solutions` runs the same tests against them.

### 1. A bank account behind a module wall [Warm-up]

The module layout is given in the stub: a private module `bank` with `pub struct Account { owner: String, balance: u64 }` (both fields private) and `pub enum BankError { ZeroAmount, InsufficientFunds { balance, requested } }`, re-exported with `pub use bank::{Account, BankError};` so users write `exercises::Account`. Write `open`, `owner`, `balance`, `deposit` and `withdraw`. A deposit or withdrawal of 0 is refused, a withdrawal larger than the balance is refused and changes nothing, and both successful operations return the new balance.

Because the fields are private, the methods are the *only* way to change a balance from outside the module. The stub has a `compile_fail` doc test that checks exactly that: `a.balance = 1_000_000;` must not compile.

<details>
<summary>Hint</summary>

Inside `mod bank` you can use the private fields freely; `open` is a plain struct literal. Check for the error cases first and return early, then change `self.balance`.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 1: a bank account whose balance only changes through methods.
mod bank {
    /// Why a deposit or withdrawal was refused.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum BankError {
        /// Deposits and withdrawals of 0 are refused.
        ZeroAmount,
        /// The account holds less than was requested.
        InsufficientFunds { balance: u64, requested: u64 },
    }

    /// A bank account. Both fields are private.
    #[derive(Debug)]
    pub struct Account {
        owner: String,
        balance: u64,
    }

    impl Account {
        /// Opens an account with a balance of 0.
        pub fn open(owner: &str) -> Account {
            Account {
                owner: owner.to_string(),
                balance: 0,
            }
        }

        /// The owner's name.
        pub fn owner(&self) -> &str {
            &self.owner
        }

        /// The current balance.
        pub fn balance(&self) -> u64 {
            self.balance
        }

        /// Adds `amount` and returns the new balance.
        pub fn deposit(&mut self, amount: u64) -> Result<u64, BankError> {
            if amount == 0 {
                return Err(BankError::ZeroAmount);
            }
            self.balance += amount;
            Ok(self.balance)
        }

        /// Takes `amount` out and returns the new balance.
        pub fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
            if amount == 0 {
                return Err(BankError::ZeroAmount);
            }
            if amount > self.balance {
                return Err(BankError::InsufficientFunds {
                    balance: self.balance,
                    requested: amount,
                });
            }
            self.balance -= amount;
            Ok(self.balance)
        }
    }
}

pub use bank::{Account, BankError};
```

Tested in [src/solutions.rs](src/solutions.rs) (the file also carries the `compile_fail` doc test on `Account`, left out here).

</details>

### 2. Does this version match? [Easy-medium]

Write `fn satisfies(req: &str, version: &str) -> Option<bool>`. `version` is `MAJOR.MINOR.PATCH`; `req` is `^`, `~`, `=` or no operator (meaning `^`), followed by one to three numbers. Follow the rules of the table in section 8, including the `0.x` cases: `satisfies("^1.2.3", "1.10.0")` is `Some(true)`, `satisfies("0.2", "0.3.0")` is `Some(false)`, `satisfies("~1.2", "1.3.0")` is `Some(false)`, `satisfies("=1.2", "1.2.5")` is `Some(true)`. Malformed input gives `None`.

<details>
<summary>Hint</summary>

Turn every requirement into a half-open range `low <= v < high` of `(u64, u64, u64)` tuples; tuples compare part by part, which is exactly version order. `low` is the given numbers with missing parts set to 0. Only `high` depends on the operator: for caret, it bumps the leftmost non-zero part that was written (or the last written part if all are zero). Only `=1.2.3` with all three parts is an exact match.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 2: does `version` satisfy the Cargo requirement `req`?
pub fn satisfies(req: &str, version: &str) -> Option<bool> {
    let v = parse_version(version)?;
    let req = req.trim();
    let (op, rest) = match req.chars().next()? {
        c @ ('^' | '~' | '=') => (c, req[1..].trim_start()),
        _ => ('^', req),
    };
    let parts: Vec<u64> = rest
        .split('.')
        .map(|p| p.parse::<u64>().ok())
        .collect::<Option<_>>()?;
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    let major = parts[0];
    let minor = parts.get(1).copied();
    let patch = parts.get(2).copied();
    let low = (major, minor.unwrap_or(0), patch.unwrap_or(0));
    let next_major = (major.saturating_add(1), 0, 0);
    let high = match (op, minor, patch) {
        // =1.2.3 is the one exact form
        ('=', Some(_), Some(_)) => return Some(v == low),
        // ~1.2 and =1.2 (with or without a patch for ~): next minor
        ('~' | '=', Some(m), _) => (major, m.saturating_add(1), 0),
        // ~1, =1, ^1, ^0: next major
        (_, None, _) => next_major,
        // caret with a minor: the leftmost non-zero part may not change
        (_, Some(m), p) => {
            if major > 0 {
                next_major
            } else if m > 0 || p.is_none() {
                (0, m.saturating_add(1), 0)
            } else {
                (0, 0, p.unwrap_or(0).saturating_add(1))
            }
        }
    };
    Some(low <= v && v < high)
}

/// Parses `MAJOR.MINOR.PATCH` with exactly three numeric parts.
fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let mut it = s.trim().split('.').map(|p| p.parse::<u64>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    if it.next().is_some() {
        return None;
    }
    Some(v)
}
```

Tested in [src/solutions.rs](src/solutions.rs). Real Cargo also accepts `>=`, `<`, `*`, comma-separated lists and pre-release versions such as `1.0.0-beta.2`; the exercise leaves those out.

</details>

### 3. Resolve a relative module path [Medium]

Write `fn resolve(current: &str, path: &str) -> Option<String>`, which does what the compiler does with the first part of a path. `current` is an absolute module path such as `"crate::shop::cart"`. `"crate::x"` stays as it is, `"self::x"` and plain `"x"` start at `current`, and each leading `super` (also allowed right after `self`) goes up one level: `resolve("crate::shop::cart", "super::pricing")` is `Some("crate::shop::pricing")`. Return `None` when `super` would go above `crate`, when `crate` or `self` appears after the first segment, when `super` follows a name (or `crate`), and for empty segments or a malformed `current`.

<details>
<summary>Hint</summary>

Split `current` into a `Vec<&str>` of segments, then walk the path's segments, pushing names and popping for `super`. Keep a flag that says whether you are still in the leading part of the path, where `super` is allowed. Handle `crate` and `self` before the loop, since they are only valid first.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 3: resolve a module path, relative to the module `current`,
/// into an absolute path that starts with `crate`.
pub fn resolve(current: &str, path: &str) -> Option<String> {
    let mut out = split_absolute(current)?;
    let mut segments = path.split("::").peekable();
    // `super` may only appear at the start, or right after `self`
    let mut leading = true;
    match segments.peek().copied()? {
        "crate" => {
            out.truncate(1);
            segments.next();
            leading = false;
        }
        "self" => {
            segments.next();
        }
        _ => {}
    }
    for seg in segments {
        match seg {
            "super" if leading => {
                if out.len() == 1 {
                    return None; // above the crate root
                }
                out.pop();
            }
            "" | "crate" | "self" | "super" => return None,
            name => {
                leading = false;
                out.push(name);
            }
        }
    }
    Some(out.join("::"))
}

/// Splits an absolute path such as `crate::a::b` into its segments.
fn split_absolute(path: &str) -> Option<Vec<&str>> {
    let segments: Vec<&str> = path.split("::").collect();
    let names_ok = segments[1..]
        .iter()
        .all(|s| !s.is_empty() && !matches!(*s, "crate" | "self" | "super"));
    if segments[0] == "crate" && names_ok {
        Some(segments)
    } else {
        None
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs). In real Rust a plain first segment may also name an external crate such as `std`; the exercise treats every plain name as a child of `current`.

</details>

### 4. Is this item visible from there? [Hard]

Write `fn is_visible(vis: &str, defined_in: &str, from: &str) -> Option<bool>`, the privacy rule of section 4 as a function. `vis` is `""` (private), `"pub(self)"`, `"pub(super)"`, `"pub(crate)"`, `"pub"` or `"pub(in PATH)"` with a path that starts with `crate`, `self` or `super`. Each visibility names a **scope module**, and the item is visible from that module and everything inside it. Return `None` where rustc would reject the visibility: `pub(super)` at the crate root (E0433), a `pub(in PATH)` that does not name `defined_in` or one of its ancestors (E0742), an unknown `vis`, or module paths that are not absolute. For example `is_visible("pub(super)", "crate::a::b", "crate::a::c")` is `Some(true)` and `is_visible("pub(in crate::x)", "crate::a::b", "crate::x")` is `None`.

<details>
<summary>Hint</summary>

First compute the scope as an absolute path, reusing `resolve` from exercise 3 for `pub(super)` and `pub(in PATH)`. Then one helper answers both remaining questions, "is `from` inside the scope?" and "is the scope an ancestor of `defined_in`?". Careful: `crate::ab` is not inside `crate::a`, so compare whole segments, not string prefixes.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 4: can code in module `from` see an item declared in module
/// `defined_in` with visibility `vis`?
pub fn is_visible(vis: &str, defined_in: &str, from: &str) -> Option<bool> {
    split_absolute(defined_in)?;
    split_absolute(from)?;
    let scope = match vis.trim() {
        "" | "pub(self)" => defined_in.to_string(),
        "pub" | "pub(crate)" => "crate".to_string(),
        "pub(super)" => resolve(defined_in, "super")?,
        other => {
            let path = other.strip_prefix("pub(in ")?.strip_suffix(')')?.trim();
            let first = path.split("::").next()?;
            if !matches!(first, "crate" | "self" | "super") {
                return None;
            }
            let scope = resolve(defined_in, path)?;
            // E0742: the scope must be the defining module or an ancestor of it
            if !is_within(defined_in, &scope) {
                return None;
            }
            scope
        }
    };
    Some(is_within(from, &scope))
}

/// True if module `path` is `scope` itself or a descendant of it.
fn is_within(path: &str, scope: &str) -> bool {
    path == scope
        || path
            .strip_prefix(scope)
            .is_some_and(|rest| rest.starts_with("::"))
}
```

Tested in [src/solutions.rs](src/solutions.rs). Within one crate, `pub` and `pub(crate)` give the same answer; the difference only shows to other crates. As the task says, this checks only the item's own visibility; the compiler also checks every module on the path (the E0603 "module is private" case of section 4).

</details>

<a id="recap"></a>

## Cheat sheet

| Concept | Syntax | Remember |
|---|---|---|
| Package | directory with `Cargo.toml` | at most one library, any number of binaries |
| Crate root | `src/lib.rs`, `src/main.rs`, `src/bin/*.rs` | each is its own crate; the library is `my_app` for package `my-app` |
| Inline module | `mod name { ... }` | declares and defines in one place |
| File module | `mod name;` | `name.rs` or `name/mod.rs` next to the parent's file; never both |
| Absolute path | `crate::a::b`, `std::fmt` | starts at a crate root |
| Relative path | `self::x`, `super::x`, `x` | starts at the current module; enclosing scopes are not searched |
| Private (default) | `fn f()` | visible in its module and descendants |
| Restricted | `pub(super)`, `pub(crate)`, `pub(in crate::a)` | `pub(in ..)` must name an ancestor (E0742) |
| Public | `pub fn f()` | still blocked by private modules on the path (E0603) |
| Struct fields | `pub struct S { pub a: u8, b: u8 }` | private field: no literal outside (E0451), no access (E0616) |
| Tuple struct | `pub struct M(f64);` | private field makes the constructor private (E0603) |
| Enum variants | `pub enum E { A, B }` | always as public as the enum |
| Methods | `impl S { pub fn m(&self) }` | private by default (E0624); trait impl methods take the trait's visibility (E0449) |
| Import | `use std::collections::HashMap;` | per module, not inherited by children |
| Rename, group | `use a::B as C;`, `use std::io::{self, Write};` | fixes E0252 clashes |
| Glob | `use super::*;` | explicit names win over globs |
| Re-export | `pub use inner::Thing;` | another name for the same item; cannot widen visibility (E0364, E0603) |
| Requirements | `"1.2"`, `"~1.2"`, `"=1.2.3"` | bare means caret; `0.x` bumps on the minor |
| Lock file | `Cargo.lock` | exact versions; commit it; ignored when you are a dependency |
| Profiles | `dev`, `release` | overflow checks and debug assertions only in `dev` by default |
| Workspace | `[workspace] members = [...]` | one lock file, one `target/`, `[workspace.dependencies]` |
| Edition | `edition = "2024"` | per crate; crates of different editions link together |

Further reading:

- [The Book, chapter 7: Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html) and [chapter 14: More about Cargo and Crates.io](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)
- The Reference: [Modules](https://doc.rust-lang.org/reference/items/modules.html), [Paths](https://doc.rust-lang.org/reference/paths.html), [Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html), [Use declarations](https://doc.rust-lang.org/reference/items/use-declarations.html), [Preludes](https://doc.rust-lang.org/reference/names/preludes.html)
- The Cargo Book: [The manifest format](https://doc.rust-lang.org/cargo/reference/manifest.html), [Specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html), [Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html), [Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [Features](https://doc.rust-lang.org/cargo/reference/features.html), [Cargo.toml vs Cargo.lock](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html)
- [The Edition Guide](https://doc.rust-lang.org/edition-guide/) and the [std prelude](https://doc.rust-lang.org/std/prelude/index.html)

---

[Back to the Rust Basics overview](../README.md) · [Next: Testing and documentation](../12-testing/README.md)
