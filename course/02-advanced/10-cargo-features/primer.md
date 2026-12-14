# Primer: Cargo features, cfg and build scripts

*This primer gives you the picture behind conditional compilation in Rust: what decides which code exists in a build, why Cargo insists that features only add things, and the string, collection and parsing idioms the exercises lean on. The lesson follows.*

## The big picture

One crate often has to compile into several different programs. A logging library wants a small core and optional extras. A networking crate has a Linux path and a Windows path. A test helper should exist in `cargo test` and nowhere else. Some languages solve this at run time (check the platform, read a flag), others with a text preprocessor. Rust does it at compile time, with three layers that stack on each other:

1. **rustc's `cfg` system.** The compiler holds a set of active configuration options (`unix`, `target_os = "linux"`, `debug_assertions`, `feature = "color"`). `#[cfg(...)]` keeps or deletes code depending on that set; `cfg!(...)` turns it into a `bool`.
2. **Cargo features.** A feature is just a name in `Cargo.toml` that Cargo passes to rustc as `--cfg 'feature="name"'`. Cargo's real job is deciding which features are on for every crate in the dependency graph.
3. **Build scripts and profiles.** A `build.rs` can run arbitrary code before compilation and add cfgs, environment variables and generated source. A profile picks codegen settings (optimization, overflow checks, debug assertions) for the whole build.

The lesson walks through each layer's rules. This primer is about how they fit together and why they are shaped the way they are.

## Mental model

Picture a build as a pipeline. Everything to the left of rustc is Cargo deciding what to pass in; everything inside rustc happens before your code is type checked.

```text
Cargo.toml + CLI flags (--features, --no-default-features, --release)
        |
        v
  feature resolution over the WHOLE graph  ->  one feature set per crate (a union)
        |
        v
  build.rs: compiled for the HOST, run, prints cargo::... lines
        |
        v
  rustc --cfg 'feature="color"' --cfg ansi_colors  (+ env vars, + profile flags)
        |
        +-- parse the source into a syntax tree
        +-- expand: delete #[cfg(false)] nodes, apply cfg_attr, turn cfg!() into true/false
        +-- name resolution, type checking  (deleted code is never seen)
        +-- codegen with the profile's opt-level, overflow checks, panic strategy
```

Two consequences fall out of this picture.

First, `#[cfg]` works on the **syntax tree**, not on text. The code is parsed before anything is removed, so even a branch that is always configured out must be valid Rust syntax. It just never gets name resolution or type checking:

```rust
#[cfg(any())] // always false: the function is removed
fn never_compiled() {
    let = 5; // but it must still parse
}

fn main() {
    println!("unreachable");
}
```

▶ Must fail (no error code): [snippets/p01_cfg_still_parsed.rs](snippets/p01_cfg_still_parsed.rs)

rustc reports ``error: expected pattern, found `=` ``, even though the function would be deleted. This is also why `#[cfg]` can only sit on whole nodes (an item, a field, a statement, a match arm, an expression element), never on half an expression.

Second, everything is **fixed before your program runs**. There is no way for a running binary to turn a feature on, and no way for one crate in a build to see a different feature set of a shared dependency than another crate does. The section "Features must be additive" in the lesson is the direct consequence.

## Why Rust does it this way

**Compared with the C preprocessor.** `#ifdef` operates on raw text, so a disabled branch can contain anything, including half a function. That makes it powerful and makes tools (IDEs, formatters, refactoring) guess. Rust's `cfg` is part of the language grammar: every configuration is at least parseable, attributes compose with `all`, `any` and `not`, and the compiler can tell you that the item you are calling "was configured out" (the E0425 note in the lesson's first section).

**Compared with run-time flags.** Java, Python and JavaScript mostly branch at run time (`sys.platform`, environment variables, a config object), and rely on the JIT or a bundler to drop dead code. Rust wants platform-specific code that does not even compile on other platforms (`std::os::windows` does not exist on Linux), and optional dependencies that are not linked at all when unused. Only compile-time removal gives that. `cfg!` exists for the cases where run-time-style branching is enough and both branches compile everywhere.

**Why features are unified.** Rust identifies a type by the crate that defines it. If one build contained two copies of `serde 1.0`, one with `std` and one without, then `serde::Serialize` from each copy would be two unrelated traits, and a type implementing one would not satisfy the other. Cargo avoids this by compiling each crate version once, with the union of every request. Python's package extras (`pip install pkg[extra]`) behave the same way: one installed copy, the union of extras. Semver-incompatible versions (`1.x` and `2.x`) really are separate crates, and mixing their types gives the confusing "expected `Foo`, found `Foo`" errors you may meet one day.

**The price** is the additivity rule. Because you never know who else enabled what, a feature may only add items and capabilities. A feature that removes or changes something can break a build you have never seen.

**Build scripts** are an escape hatch for what the manifest cannot say: probing the system, compiling C, generating code. Go's file-level build constraints (`//go:build linux`) cover the platform part; for the rest Go uses `go generate`, which is run by hand. Cargo runs `build.rs` on every relevant build, which is convenient and is also why the lesson keeps telling you to declare inputs with `rerun-if-changed`.

## Before the exercises

The five exercises do not run Cargo. Each one models a piece of it as a pure function over strings and collections, so what you need is mostly standard-library fluency. Here is what `src/exercises.rs` and `tests/exercises.rs` assume.

**Borrowed results.** `Instruction<'a>` holds `&'a str` slices of the input line, so parsing allocates nothing. The signature `fn parse_instruction(line: &str) -> Option<Instruction<'_>>` uses `'_` to say "the lifetime of the one input reference". Leave out the `<'_>` and rustc 1.97 warns with `mismatched_lifetime_syntaxes` ("hiding a lifetime that's elided elsewhere is confusing").

**`split_once`, `strip_prefix` and `?` on `Option`.** `split_once('=')` splits at the first match only, which is what `rustc-env=A=b=c` needs. `strip_prefix` returns the rest or `None`, and `or_else` tries a second prefix lazily. Order matters when one prefix is a prefix of the other:

```rust
// The returned slice borrows from `line`; `'_` says so in the signature.
#[derive(Debug)]
struct Key<'a>(&'a str);

fn key(line: &str) -> Option<Key<'_>> {
    let (k, _rest) = line.split_once('=')?; // `?` on Option: return None early
    Some(Key(k))
}

fn main() {
    let line = "rustc-env=A=b=c";
    println!("{:?}", line.split_once('=')); // Some(("rustc-env", "A=b=c"))
    println!("{:?}", line.split('=').count()); // 4
    println!("{:?}", key(line)); // Some(Key("rustc-env"))
    println!("{:?}", key("no equals sign").map(|k| k.0)); // None

    // Try the longer prefix first: "//" also matches the start of "///".
    let doc = "/// docs";
    let wrong = doc.strip_prefix("//");
    let right = doc.strip_prefix("///").or_else(|| doc.strip_prefix("//"));
    println!("{wrong:?} {right:?}"); // Some("/ docs") Some(" docs")
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example p02_split_and_prefix`

**`BTreeMap` and `BTreeSet`.** The feature table is a `BTreeMap<&str, Vec<&str>>` and results are `BTreeSet<String>`. B-tree collections keep keys sorted, so iteration order and `Debug` output are deterministic, which is why the tests can compare whole sets and why exercise 3's "table order" is alphabetical. The tests build maps with `BTreeMap::from([(k, v), ...])` (any array of pairs works). Two details carry the exercises:

- `insert` returns `false` when the value was already present. That makes the output set double as the "already visited" set of a **worklist** loop, and it is what stops a cycle.
- A `BTreeSet<String>` can be searched with a `&str` (`set.contains("color")`) because `String: Borrow<str>`. No temporary `String` is needed.

```rust
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    // Who pulls in whom. Note the cycle: a -> b -> a.
    let graph = BTreeMap::from([("a", vec!["b", "c"]), ("b", vec!["a"]), ("c", vec![])]);

    let mut seen = BTreeSet::new();
    let mut todo = vec!["a"];
    while let Some(node) = todo.pop() {
        if !seen.insert(node) {
            continue; // insert returned false: already expanded, so the cycle ends here
        }
        todo.extend(&graph[node]);
    }
    println!("{seen:?}"); // {"a", "b", "c"}
    println!("{}", seen.insert("a")); // false
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example p03_worklist`

**Why pairs are enough in exercise 3.** Resolving features is a **closure**: start from a set and keep adding whatever the table says until nothing changes. The closure of `{a, b, c}` is the union of the closures of `a`, `b` and `c`, because entries only ever add. So if any combination turns on both halves of an exclusive pair, some single feature or pair already does. That is additivity again, now as an algorithm.

**Optional fields and layering (exercise 4).** `ProfileSpec` uses `Option<T>` for "not set in this table". `#[derive(Default)]` makes every field `None`, so the tests write `ProfileSpec { lto: Some(true), ..spec() }` with struct update syntax. Applying a child on top of a parent is `field = spec.field.unwrap_or(field)`. To find the chain, the solution uses a few control-flow tools that are easy to miss:

```rust
use std::collections::BTreeMap;

#[derive(Default)]
struct Spec {
    parent: Option<String>,
    level: Option<u8>,
}

fn main() {
    let specs = BTreeMap::from([
        ("child", Spec { parent: Some("base".into()), ..Default::default() }),
        ("base", Spec { level: Some(2), ..Default::default() }),
    ]);

    let mut current = "child";
    let level = loop {
        // `let ... else`: bind on success, otherwise run a block that must leave.
        let Some(spec) = specs.get(current) else {
            break Err(format!("unknown `{current}`"));
        };
        match spec.parent.as_deref() {
            Some(p) => current = p,                     // &Option<String> -> Option<&str>
            None => break Ok(spec.level.unwrap_or(0)), // `loop` hands this value out
        }
    };
    println!("{level:?}"); // Ok(2)

    let missing = specs.get("nope").ok_or_else(|| "no such spec".to_string());
    println!("{:?}", missing.err()); // Some("no such spec")
    println!("{}", specs.get("child").is_some_and(|s| s.parent.is_some())); // true
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example p04_loop_break_value`

`ok_or_else` takes a closure, so the error `String` is only built on the failure path; `ok_or(value)` would build it every time. Once you have the chain from child to root in a `Vec`, `iter().rev()` walks it root first, which is the order in which overrides apply.

**Recursive descent (exercise 5).** A recursive descent parser has one method per grammar rule: `pred` parses one predicate and calls `list`, which calls `pred` again for each argument. The parser state is just the input and a position. Two Rust-specific traps:

- `pos` is a **byte** offset. Slicing a `str` at a byte that is not a character boundary panics (`end byte index 1 is not a char boundary; it is inside 'é'`). Advance with `c.len_utf8()` or by subtracting lengths of slices you got from `str` methods, as `skip_ws` does with `trim_start`.
- A method that returns a slice must say which borrow the slice comes from. With elision, `fn word(&mut self) -> &str` borrows **the parser**, so you cannot call another `&mut self` method while you hold the result:

```rust
struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    // The elided output lifetime is the one of `&mut self`.
    fn word(&mut self) -> &str {
        let rest = &self.src[self.pos..];
        let len = rest.find(' ').unwrap_or(rest.len());
        let start = self.pos;
        self.pos += len + 1;
        &self.src[start..start + len]
    }
}

fn main() {
    let mut p = Parser { src: "all any", pos: 0 };
    let first = p.word(); // keeps `p` mutably borrowed...
    let second = p.word(); // ...so this second borrow is refused
    println!("{first} {second}");
}
```

▶ Must fail with E0499: [snippets/p05_ident_borrows_self.rs](snippets/p05_ident_borrows_self.rs)

Writing `-> &'a str` ties the result to the input text instead, which outlives every borrow of the parser:

```rust
struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    // Same body; the result now borrows the input, not the parser.
    fn word(&mut self) -> &'a str {
        let rest = &self.src[self.pos..];
        let len = rest.find(' ').unwrap_or(rest.len());
        let start = self.pos;
        self.pos = (self.pos + len + 1).min(self.src.len());
        &self.src[start..start + len]
    }
}

fn main() {
    let mut p = Parser { src: "all any", pos: 0 };
    let first = p.word();
    let second = p.word();
    println!("{first} {second}"); // all any
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example p06_ident_borrows_input`

**Test idioms.** `unwrap_err()` returns the `Err` value and panics on `Ok`. `assert!(err.contains("colour"), "{err}")` prints the error text if the assertion fails. `assert_eq!(resolve_profile(..), Ok(..))` compares whole `Result`s, which works because every type involved derives `PartialEq` and `Debug`.

## Words to know

- **cfg option**: a name, or a name with a value, that rustc considers active for this compilation (`unix`, `feature = "color"`).
- **predicate**: the expression inside `cfg(...)`: an option, or `all`, `any`, `not` of predicates.
- **configured out**: removed by a false `#[cfg]` during expansion, before name resolution.
- **feature**: a name in `[features]`; Cargo turns each enabled one into `--cfg 'feature="name"'`.
- **feature unification**: building each crate version once with the union of all requested features.
- **additive**: a feature that only adds, so any union of features still works.
- **feature resolver**: Cargo's algorithm that decides which requests are unified (versions 1, 2 and 3).
- **host** and **target**: the machine that runs the compiler (and build scripts), and the machine the final binary runs on.
- **build script**: `build.rs`, a program Cargo builds for the host and runs before compiling the package.
- **`OUT_DIR`**: the only directory a build script should write to.
- **profile**: a named set of codegen settings (`dev`, `release`, custom ones with `inherits`).
- **closure** (of a feature set): everything reachable from the requested features through the table.
- **worklist**: a stack or queue of items still to process, plus a set of items already processed.

## Common misconceptions

- **"`#[cfg]` is `#ifdef`."** Removed code must still parse, and `#[cfg]` only applies to whole syntax nodes.
- **"`cfg!` removes the other branch."** It expands to `true` or `false`; both branches are type checked (lesson section "cfg!() and cfg_attr").
- **"`--no-default-features` or `default-features = false` turns the defaults off."** It only means *you* do not ask for them. Anyone else in the graph can still turn them on.
- **"My crate and my dependency's crate can use different features of `log`."** Not for the same semver-compatible version in one build. Under resolvers 2 and 3, build-dependencies and proc macros are the exception, because they are built for the host separately.
- **"A feature can be toggled at run time."** Features are cfgs, and cfgs are decided before type checking.
- **"In `build.rs`, `cfg!(windows)` tells me about the target."** The script runs on the host; read `CARGO_CFG_TARGET_OS` and friends.
- **"`s[i..]` indexes characters."** It indexes bytes, and panics inside a multi-byte character.

## Where to go next

- [The Cargo Book: Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [The Rust Reference: Conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html)
- [The Cargo Book: Build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [std::collections::BTreeSet](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html)
- [The Book: Validating references with lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
