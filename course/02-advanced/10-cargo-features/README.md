*Advanced Rust · Deep dive 10 of 12*

# Cargo features, cfg and build scripts

How Rust decides what gets compiled: `#[cfg]` predicates and the built-in cfgs, Cargo features and why they must be additive, how features unify across a dependency graph, the `unexpected_cfgs` lint, build scripts that set cfgs and generate code, compile-time environment variables, and the workspace and profile settings that shape every build. Every Rust code block is backed by a file in this crate, checked with rustc 1.97 and Cargo 1.97 on the 2024 edition; TOML and shell blocks show configuration and commands.

## How to use this lesson

This directory is the Cargo package `advanced-10-cargo-features`. Unlike other lessons, the package itself is part of the material: its [`Cargo.toml`](Cargo.toml) declares the features of sections 3 to 5, and its [`build.rs`](build.rs) is the build script of sections 6 and 7.

- Every runnable block is a program in [`examples/`](examples/). The line under the block gives the command, for example `cargo run -p advanced-10-cargo-features --example s03_feature_flags`. Some examples are meant to be run again with other flags (`--features`, `--no-default-features`, `--release`); the text says what changes. The recorded output is for a debug build with the default features on a unix target (CI runs on x86_64 Linux).
- Every block that is meant to fail to compile is in [`snippets/`](snippets/), with the expected error on its first lines. Run `rustc --edition 2024 snippets/<name>.rs` to see the full message. Snippets are compiled by plain `rustc`, without Cargo, so no features are enabled in them.
- Compiler and Cargo output quoted in `text` blocks was captured by hand with the pinned toolchain. Paths are shortened.
- The exercises in section 9 live in [`src/exercises.rs`](src/exercises.rs): `cargo test -p advanced-10-cargo-features` runs [`tests/exercises.rs`](tests/exercises.rs) against your code, and `cargo test -p advanced-10-cargo-features --features solutions` runs them against [`src/solutions.rs`](src/solutions.rs).
- `cargo xtask check course/02-advanced/10-cargo-features` checks everything at once. The checker builds with `--features solutions` on top of the default features, in the dev profile.

**Sections:** [1 · cfg predicates](#s1) · [2 · cfg! and cfg_attr](#s2) · [3 · Cargo features](#s3) · [4 · Additivity and unification](#s4) · [5 · Checking cfgs](#s5) · [6 · Build scripts](#s6) · [7 · Generated code and env!](#s7) · [8 · Workspaces and profiles](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## #[cfg]: compiling code in or out

`#[cfg(predicate)]` on an item tells the compiler to keep the item if the predicate is true and to delete it, before name resolution and type checking, if it is false. A deleted item does not exist at all: it is not type checked, it produces no dead code warning and nothing can refer to it.

A predicate is one of:

| Form | True when |
|---|---|
| `name` | the cfg `name` is set (`unix`, `test`, `debug_assertions`) |
| `name = "value"` | the cfg `name` has that value (`target_os = "linux"`, `feature = "color"`) |
| `all(p, q, ...)` | every predicate is true; `all()` is true |
| `any(p, q, ...)` | at least one is true; `any()` is false |
| `not(p)` | `p` is false; takes exactly one predicate |

A cfg can have several values at once. `feature = "color"` and `feature = "emoji"` can both be true, and so can `target_feature = "sse"` and `target_feature = "sse2"`. That is why there is no `!=`: you write `not(feature = "color")`.

### The built-in cfgs

The compiler sets these from the target and the build settings:

| cfg | Example values | Set by |
|---|---|---|
| `target_os` | `"linux"`, `"macos"`, `"windows"`, `"none"` | target |
| `target_family`, `unix`, `windows` | `unix` is short for `target_family = "unix"` | target |
| `target_arch` | `"x86_64"`, `"aarch64"`, `"wasm32"` | target |
| `target_pointer_width` | `"64"`, `"32"`, `"16"` | target |
| `target_endian` | `"little"`, `"big"` | target |
| `target_env`, `target_vendor`, `target_abi` | `"gnu"`, `"musl"`, `"msvc"`; `"apple"` | target |
| `target_feature` | `"sse2"`, `"avx2"`, `"crt-static"` | target and `-C target-feature` |
| `target_has_atomic` | `"8"`, `"64"`, `"ptr"` | target |
| `debug_assertions` | set when debug assertions are on (dev profile) | profile |
| `panic` | `"unwind"` or `"abort"` | profile's `panic` setting |
| `test` | set when compiling a test harness (`cargo test`) | `--test` |
| `feature` | one value per enabled Cargo feature | Cargo |
| `doc`, `clippy` | set under rustdoc and Clippy | the tool |

`rustc --print cfg` lists the cfgs for your host, and `rustc --print cfg --target aarch64-apple-darwin` for another target (this works without installing that target's standard library). This example prints a few of them with `cfg!`, which section 2 covers:

```rust
fn main() {
    let os = if cfg!(target_os = "linux") { "linux" }
        else if cfg!(target_os = "macos") { "macos" }
        else if cfg!(target_os = "windows") { "windows" }
        else { "other" };
    let arch = if cfg!(target_arch = "x86_64") { "x86_64" }
        else if cfg!(target_arch = "aarch64") { "aarch64" }
        else { "other" };
    let width = if cfg!(target_pointer_width = "64") { 64 } else { 32 };
    let endian = if cfg!(target_endian = "little") { "little" } else { "big" };

    println!("target_os            = {os}");
    println!("target_arch          = {arch}");
    println!("target_pointer_width = {width}");
    println!("target_endian        = {endian}");
    println!("unix / windows       = {} / {}", cfg!(unix), cfg!(windows));
    println!("debug_assertions     = {}", cfg!(debug_assertions));
    println!("test                 = {}", cfg!(test));
    println!("panic = \"unwind\"     = {}", cfg!(panic = "unwind"));
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s01_builtin_cfgs`

On x86_64 Linux, `cargo run` prints the following; with `--release`, `debug_assertions` becomes `false`. The output depends on the target, so this example has no recorded output.

```text
target_os            = linux
target_arch          = x86_64
target_pointer_width = 64
target_endian        = little
unix / windows       = true / false
debug_assertions     = true
test                 = false
panic = "unwind"     = true
```

### Where #[cfg] can go

`#[cfg]` works on anything that takes outer attributes: items (functions, structs, impls, modules, `use`), struct fields and enum variants, statements, match arms, struct literal fields, and the elements of array and tuple expressions. Two versions of the same function under opposite predicates is the usual way to give one name two implementations.

```rust
struct Config {
    name: &'static str,
    #[cfg(feature = "verbose")]
    trace_level: u8,          // the field only exists with `verbose`
}

#[cfg(feature = "color")]
fn greet(c: &Config) -> String {
    format!("\u{2728} {}", c.name)   // sparkles when `color` is on
}

#[cfg(not(feature = "color"))]
fn greet(c: &Config) -> String {
    c.name.to_string()
}

fn main() {
    let c = Config {
        name: "demo",
        #[cfg(feature = "verbose")]
        trace_level: 3,
    };
    println!("{}", greet(&c));

    #[cfg(debug_assertions)]
    println!("debug build");          // this statement is removed in release

    let mode = match 2 {
        #[cfg(feature = "verbose")]
        2 => "verbose two",
        #[cfg(not(feature = "verbose"))]
        2 => "plain two",
        _ => "other",
    };
    println!("{mode}");

    #[cfg(feature = "verbose")]
    println!("trace level {}", c.trace_level);
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s01_cfg_on_items` (prints `✨ demo`, `debug build`, `plain two`; with `--features verbose` the last line becomes `verbose two` and `trace level 3` follows)

Every use of a cfg'd item needs the same gate. If the predicate is false, the item is gone and a use of it is an ordinary "cannot find" error. rustc adds a note that points at the item that was configured out:

```rust
#[cfg(feature = "verbose")]
fn trace(msg: &str) {
    eprintln!("[trace] {msg}");
}

fn main() {
    trace("starting");
}
```

▶ Must fail with E0425: [snippets/s01_cfg_removed_fn.rs](snippets/s01_cfg_removed_fn.rs)

```text
error[E0425]: cannot find function `trace` in this scope
  --> snippets/s01_cfg_removed_fn.rs:10:5
   |
10 |     trace("starting");
   |     ^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> snippets/s01_cfg_removed_fn.rs:5:4
   |
 4 | #[cfg(feature = "verbose")]
   |       ------------------- the item is gated behind the `verbose` feature
 5 | fn trace(msg: &str) {
   |    ^^^^^
```

**Quiz:** Exactly one `which` survives. What does this print?

```rust
#[cfg(all())]
fn which() -> &'static str { "all()" }

#[cfg(any())]
fn which() -> &'static str { "any()" }

fn main() {
    println!("{}", which());
}
```

- **A.** `all()`
- **B.** `any()`
- **C.** error[E0428]: the name `which` is defined multiple times

<details>
<summary>Answer</summary>

**A.** `all()`

Right. `all()` with no predicates is true (nothing fails) and `any()` with none is false (nothing succeeds), so the second function is removed before the duplicate-name check could see it. `#[cfg(any())]` is sometimes used as a "comment out this item" switch for the same reason.

▶ Run: `cargo run -p advanced-10-cargo-features --example quiz_s01_empty_all_any`

</details>

**Quiz:** You build `s01_builtin_cfgs` with `cargo build --release`. Which line of its output changes?

- **A.** `test` becomes `true`
- **B.** `debug_assertions` becomes `false`
- **C.** `panic = "unwind"` becomes `false`

<details>
<summary>Answer</summary>

**B.** `debug_assertions` becomes `false`

Right. The release profile sets `debug-assertions = false`, which removes the cfg. `panic` stays `"unwind"` unless the profile sets `panic = "abort"`, and `test` is only set when rustc builds a test harness.

▶ Run: `cargo run --release -p advanced-10-cargo-features --example s01_builtin_cfgs`

</details>

### Pitfalls

- A function that only exists under a cfg is never type checked when the cfg is off. CI that only builds one configuration lets the others rot. Build each configuration you support, or run `cargo hack --feature-powerset check` (a popular third-party tool).
- `#[cfg(test)]` is set for the crate being tested, not for its dependencies, and not for the library when an integration test in `tests/` links it. Test helpers under `#[cfg(test)]` in `src/` are invisible to `tests/`.

<a id="s2"></a>

## cfg!() and cfg_attr

### cfg!() is a value, not a gate

`cfg!(predicate)` expands to the literal `true` or `false`. It removes nothing: both branches of an `if cfg!(...)` are compiled and type checked on every target, and the optimizer then drops the dead one. Use it when both branches compile everywhere and you only want to pick a value.

```rust
fn log_level() -> &'static str {
    if cfg!(debug_assertions) { "debug" } else { "info" }
}

fn main() {
    println!("level = {}", log_level());

    // Both arms must type-check on every target, because cfg! only picks a value.
    let sep = if cfg!(windows) { '\\' } else { '/' };
    println!("path separator for this target is one char: {}", sep.len_utf8() == 1);

    // cfg! takes the same predicates as #[cfg].
    let fancy = cfg!(all(feature = "color", not(feature = "verbose")));
    println!("fancy = {fancy}");
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s02_cfg_macro` (prints `level = debug`, `... one char: true`, `fancy = true`)

Because the dead branch is still compiled, it cannot use an item that is configured out:

```rust
#[cfg(feature = "verbose")]
fn trace(msg: &str) {
    eprintln!("[trace] {msg}");
}

fn main() {
    if cfg!(feature = "verbose") {
        trace("starting");
    }
}
```

▶ Must fail with E0425: [snippets/s02_cfg_macro_both_branches.rs](snippets/s02_cfg_macro_both_branches.rs)

The fix is a `#[cfg(feature = "verbose")]` on the statement (or on a block `{ ... }`), which removes it. The rule of thumb: `#[cfg]` when the code only compiles on some configurations (platform APIs, optional dependencies), `cfg!` when it compiles everywhere.

### cfg_attr: attributes under a condition

`#[cfg_attr(predicate, attr1, attr2, ...)]` expands to `#[attr1] #[attr2]` when the predicate is true and to nothing otherwise. It is how crates attach a derive from an optional dependency (`#[cfg_attr(feature = "serde", derive(serde::Serialize))]`), switch to `no_std` (`#![cfg_attr(not(feature = "std"), no_std)]`, see the next deep dive), or adjust a lint per configuration.

```rust
// Debug only in debug builds; every use must be gated the same way.
#[cfg_attr(debug_assertions, derive(Debug))]
#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

// One predicate, several attributes; and the opposite predicate for the lint.
#[cfg_attr(feature = "color", derive(Default, PartialEq))]
#[cfg_attr(not(feature = "color"), allow(dead_code))]
struct Theme { accent: u32 }

// Attributes on functions work the same way.
#[cfg_attr(not(debug_assertions), inline)]
fn dist2(p: Point) -> i32 { p.x * p.x + p.y * p.y }

fn main() {
    let p = Point { x: 3, y: 4 };
    println!("{}", dist2(p));

    #[cfg(debug_assertions)]
    println!("{p:?}");                          // Debug exists here

    #[cfg(feature = "color")]
    println!("{}", Theme::default() == Theme { accent: 0 });
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s02_cfg_attr` (prints `25`, `Point { x: 3, y: 4 }`, `true`; with `--release` only `25` and `true`)

The example builds without warnings in every combination: dev or release, with or without `color`. That is the standard to aim for with conditional code.

**Quiz:** This file is a normal binary, built with `cargo run`. What happens?

```rust
#[cfg_attr(test, derive(Debug))]
struct Point { x: i32 }

fn main() {
    println!("{:?}", Point { x: 1 });
}
```

- **A.** Prints `Point { x: 1 }`
- **B.** error[E0277]: `Point` doesn't implement `Debug`
- **C.** Compiles, but `cargo run` panics because `Debug` is only available in tests

<details>
<summary>Answer</summary>

**B.** error[E0277]: `Point` doesn't implement `Debug`

Right. `test` is only set when rustc builds a test harness (`cargo test`), so in a normal build the `cfg_attr` expands to nothing and the derive is missing. Attributes are resolved at compile time; nothing about cfg is ever decided at run time.

▶ Must fail with E0277: [snippets/quiz_s02_cfg_attr_test_debug.rs](snippets/quiz_s02_cfg_attr_test_debug.rs)

</details>

### Pitfalls

- `cfg!(windows)` around a call to `std::os::windows::...` does not help on Linux: the module does not exist there, so the dead branch fails to compile. Use `#[cfg(windows)]`.
- `#[cfg_attr(feature = "x", derive(Trait))]` from an optional dependency requires the feature to also enable that dependency, or the path `serde::Serialize` does not resolve when the feature is on. Section 3 shows the `dep:` syntax that ties them together.

<a id="s3"></a>

## Cargo features

A feature is a named flag in `Cargo.toml` that Cargo turns into `--cfg 'feature="name"'` when it compiles the package. Each feature lists what else it turns on. This lesson's own manifest declares (comments shortened):

```toml
[features]
solutions = []
default = ["color"]       # enabled unless --no-default-features
color = []                # a plain flag
emoji = ["color"]         # enabling emoji also enables color
verbose = []
tls-rustls = []           # section 4
tls-native = []           # section 4
```

The code reads them with `cfg`:

```rust
fn main() {
    println!("color   = {}", cfg!(feature = "color"));
    println!("emoji   = {}", cfg!(feature = "emoji"));
    println!("verbose = {}", cfg!(feature = "verbose"));
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s03_feature_flags`

| Command | color | emoji | verbose |
|---|---|---|---|
| `cargo run ... --example s03_feature_flags` | true | false | false |
| `... --no-default-features` | false | false | false |
| `... --features verbose` | true | false | true |
| `... --all-features` | true | true | true |

`--features a,b` (or `-F a,b`) adds features to the default set; `--no-default-features` removes `default`; `--all-features` turns on every feature of the selected packages. With `-p` in a workspace, `--features` refers to the selected package; `--features other-pkg/feat` reaches a feature of a dependency or another member.

**Quiz:** What does `cargo run -p advanced-10-cargo-features --example s03_feature_flags --no-default-features --features emoji` print for `color`?

- **A.** `color   = false`, because the defaults were turned off
- **B.** `color   = true`, because `emoji` enables `color`
- **C.** It fails: `emoji` needs `color`, which you disabled

<details>
<summary>Answer</summary>

**B.** `color   = true`, because `emoji` enables `color`

Right. `--no-default-features` only removes the `default` feature. Anything a requested feature lists is still enabled, so the output is `color = true`, `emoji = true`, `verbose = false`.

▶ Run: `cargo run -p advanced-10-cargo-features --example s03_feature_flags --no-default-features --features emoji`

</details>

### Optional dependencies and dep:

A dependency marked `optional = true` is only compiled when a feature enables it. Write `dep:name` in a feature to enable it; the `dep:` form (Rust 1.60) also stops Cargo from creating an implicit feature named after the dependency, so the crate's public feature list is exactly what you wrote.

```toml
[dependencies]
serde = { version = "1", optional = true, default-features = false }
termcolor = { version = "1", optional = true }

[features]
default = ["std", "color"]
std = ["serde?/std"]                 # weak: only if serde is enabled anyway
color = ["dep:termcolor"]            # the dependency hides behind a better name
serde = ["dep:serde", "serde/derive"] # a feature may share the dependency's name
```

The entry forms:

| Entry | Meaning |
|---|---|
| `"other"` | enable feature `other` of this package |
| `"dep:name"` | enable optional dependency `name` |
| `"name/feat"` | enable dependency `name` (if optional) and its feature `feat` |
| `"name?/feat"` | enable `feat` on `name` only if `name` is enabled by something else |

In the code, `#[cfg(feature = "color")]` guards every use of `termcolor`, since the crate is only linked when the feature is on. Exercise 2 implements this expansion.

### required-features on examples, binaries, tests and benches

A target that only makes sense with a feature can say so. This package declares:

```toml
[[example]]
name = "s03_color_banner"
required-features = ["color"]
```

```rust
fn paint(text: &str) -> String {
    if cfg!(ansi_colors) {
        format!("\x1b[32m{text}\x1b[0m")    // green on terminals that speak ANSI
    } else {
        text.to_string()
    }
}

fn main() {
    let s = paint("ok");
    println!("{s:?}");    // Debug makes the escape codes visible
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s03_color_banner` (prints `"\u{1b}[32mok\u{1b}[0m"` on unix; `ansi_colors` is a cfg from the build script, section 6)

`cargo build --examples` silently skips a target whose required features are off. Asking for it by name is an error:

```text
$ cargo run -p advanced-10-cargo-features --example s03_color_banner --no-default-features
error: target `s03_color_banner` in package `advanced-10-cargo-features` requires the features: `color`
Consider enabling them by passing, e.g., `--features="color"`
```

**Quiz:** Which is true of a `[[bin]]` with `required-features = ["cli"]` when you run `cargo build` and `cli` is not a default feature?

- **A.** The build fails with an error naming `cli`
- **B.** The binary is skipped, and the library still builds
- **C.** Cargo enables `cli` automatically for that binary

<details>
<summary>Answer</summary>

**B.** The binary is skipped, and the library still builds

Right. `required-features` never enables anything; it only filters targets. A bulk build skips the target, and naming it directly (`cargo run --bin`, `--example`) gives the error shown above.

▶ Run: `cargo run -p advanced-10-cargo-features --example s03_color_banner --no-default-features` shows the error for the example of this section.

</details>

### Pitfalls

- A feature name is not a module path: `--features color` enables this package's feature, `--features termcolor` fails if `dep:termcolor` hid the implicit feature.
- Defaults leak. A library that depends on another with default features pulls those defaults into every user, who cannot turn them off. Libraries should usually write `default-features = false` and enable what they need.

<a id="s4"></a>

## Features must be additive

### Unification: one copy, the union of features

When several packages in a build depend on the same crate (same version, same source), Cargo compiles it **once**, with the **union** of the features they ask for. If your app enables `log/std` and some dependency enables `log/kv`, every user of `log` in the build sees both. You cannot know which features a crate will be built with: only which ones *you* asked for, at minimum.

That is why features must be **additive**: enabling a feature may add items, impls and capabilities, but must never remove or change behaviour that code compiled without it relied on. A crate where enabling a feature breaks other code breaks builds that you never see.

**Quiz:** Your app depends on `regex` with default features. A dependency of yours depends on the same `regex` version with `default-features = false, features = ["std"]`. What does each of you get?

- **A.** Two copies of `regex`: yours with defaults, theirs with only `std`
- **B.** One copy, with the default features plus `std`, shared by both
- **C.** One copy with only `std`, because the more restrictive request wins

<details>
<summary>Answer</summary>

**B.** One copy, with the default features plus `std`, shared by both

Right. Feature sets only grow. `default-features = false` means "I don't need the defaults", not "the defaults must be off". Two copies only happen for semver-incompatible versions (`1.x` and `2.x`), which are different crates to the compiler.

</details>

### The anti-pattern: mutually exclusive features

The classic violation is "pick one backend":

```rust
#[cfg(all(feature = "tls-rustls", feature = "tls-native"))]
compile_error!("features `tls-rustls` and `tls-native` are mutually exclusive");

fn backend() -> &'static str {
    if cfg!(feature = "tls-rustls") {
        "rustls"
    } else if cfg!(feature = "tls-native") {
        "native-tls"
    } else {
        "none"
    }
}

fn main() {
    println!("tls backend: {}", backend());
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s04_exclusive_features` (prints `tls backend: none`)

It works until two crates in the same graph pick different backends, or someone runs `--all-features`:

```text
$ cargo run -p advanced-10-cargo-features --example s04_exclusive_features --features tls-rustls,tls-native
error: features `tls-rustls` and `tls-native` are mutually exclusive
 --> course/02-advanced/10-cargo-features/examples/s04_exclusive_features.rs:6:1
  |
6 | compile_error!("features `tls-rustls` and `tls-native` are mutually exclusive");
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: could not compile `advanced-10-cargo-features` (example "s04_exclusive_features") due to 1 previous error
```

The additive design compiles every enabled backend and lets the program choose at run time, or picks by a fixed priority:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Backend {
    Plain,
    #[cfg(feature = "tls-rustls")]
    Rustls,
    #[cfg(feature = "tls-native")]
    Native,
}

fn available() -> Vec<Backend> {
    Vec::from([
        Backend::Plain,                 // always there
        #[cfg(feature = "tls-rustls")]
        Backend::Rustls,                // cfg works on array elements too
        #[cfg(feature = "tls-native")]
        Backend::Native,
    ])
}

fn main() {
    // The caller picks at run time; enabling both features is fine.
    let all = available();
    println!("{all:?}");
    println!("preferred: {:?}", all.last().unwrap());
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s04_additive_backends` (prints `[Plain]` and `preferred: Plain`; with `--features tls-rustls,tls-native` it prints `[Plain, Rustls, Native]` and `preferred: Native`)

Other common violations: a `no_std` feature (it removes `std` support, so `std` must be the feature instead, see the next deep dive), a feature that changes a type's size or a function's signature, and a feature that changes a default value.

**Quiz:** A library has `fast = []` and `small = []`, and `compile_error!` when both are on. Your app only enables `fast`. Can the build still fail?

- **A.** No: you only enabled `fast`
- **B.** Yes: if any other crate in your dependency graph enables `small` on the same version, unification turns on both
- **C.** Only with `--all-features`

<details>
<summary>Answer</summary>

**B.** Yes: if any other crate in your dependency graph enables `small` on the same version, unification turns on both

Right. `--all-features` is one way to hit it, but an unrelated crate deep in the graph is the way that actually happens, and you cannot fix it without changing someone else's crate. Exercise 3 searches a feature table for exactly these combinations.

</details>

### Resolver versions

The feature resolver decides which requests are unified. It is set by `resolver = "N"` in `[workspace]` (or implied by the edition of the root package):

- **Resolver 1** (editions 2015 and 2018 without a setting): unifies everything. A feature enabled by a dev-dependency or a build-dependency is also enabled for the normal dependency, even in `cargo build`, and so are features of dependencies for targets you are not building.
- **Resolver 2** (default for edition 2021): build-dependencies and proc macros get their own feature set, separate from normal dependencies (they run on the host); dev-dependency features are only enabled when you build targets that need them (tests, examples, benches); dependencies under `[target.'cfg(...)'.dependencies]` for other platforms do not contribute features.
- **Resolver 3** (default for edition 2024, this repo's root says `resolver = "3"`): feature unification is the same as resolver 2. It adds MSRV-aware version selection: when packages declare `rust-version`, Cargo prefers dependency versions compatible with it.

The resolver is a workspace-wide setting; in a member's `Cargo.toml` it is ignored with a warning. A virtual workspace (a root `Cargo.toml` with `[workspace]` but no `[package]`) has no edition to imply a resolver, so set it explicitly, as this repository does. Two `cargo` invocations with different `-p` selections can still build a shared dependency with different features, because only the selected packages contribute to the union.

**Quiz:** With resolver 2, your crate has `[dev-dependencies] regex = { version = "1", features = ["unicode"] }` and `[dependencies] regex = { version = "1", default-features = false }`. Is `unicode` enabled in `cargo build`?

- **A.** Yes, features are always unified
- **B.** No, dev-dependency features are only added when building tests, examples or benches
- **C.** It is an error to list the same crate twice

<details>
<summary>Answer</summary>

**B.** No, dev-dependency features are only added when building tests, examples or benches

Right. That separation is the main difference between resolver 1 and 2. In `cargo test` the library is built with `unicode` on, so the library under test can behave differently from the shipped one if it relies on the feature being off, which an additive feature never does.

</details>

### Pitfalls

- `cargo build --all-features` is a good CI check that a crate's features are additive. A crate that cannot pass it has exclusive features.
- Testing each feature alone (`--no-default-features --features x`) finds missing `#[cfg]` gates that the default set hides.

<a id="s5"></a>

## Checking cfg names: the unexpected_cfgs lint

A typo in a cfg does not fail: `#[cfg(feature = "colour")]` is simply false and the item silently disappears. Since Rust 1.80, Cargo passes `--check-cfg` to rustc, listing the well-known cfgs and their values plus every feature in your manifest, and the `unexpected_cfgs` lint (warn by default) reports anything else.

<!-- not checked: the warning needs Cargo's --check-cfg flags; output captured by hand by adding this item to an example -->
```rust
#[cfg(feature = "colour")]      // typo: the feature is called `color`
fn rainbow() {}
```

```text
warning: unexpected `cfg` condition value: `colour`
 --> examples/s05_typo.rs:1:7
  |
1 | #[cfg(feature = "colour")]      // typo: the feature is called `color`
  |       ^^^^^^^^^^--------
  |                 |
  |                 help: there is a expected value with a similar name: `"color"`
  |
  = note: expected values for `feature` are: `color`, `default`, `emoji`, `solutions`, `tls-native`, `tls-rustls`, and `verbose`
  = help: consider adding `colour` as a feature in `Cargo.toml`
```

The same lint catches typos in values of well-known names (`target_os = "linx"`) and unknown names. Plain `rustc` only checks cfgs when it is given at least one `--check-cfg` flag, which is why this lesson cannot keep this warning as a snippet.

### Declaring your own cfgs

Custom cfgs set from outside the manifest (by `RUSTFLAGS="--cfg name"`, by a build script, or by tools such as `docsrs` on docs.rs or `coverage_nightly`) must be declared, either in the manifest:

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(tuts_extra_checks)"] }
```

or from a build script with `cargo::rustc-check-cfg=cfg(name)` (section 6). Values can be declared too: `cfg(backend, values("gl", "vulkan"))`. This package declares `tuts_extra_checks`:

```rust
fn checked_div(a: i32, b: i32) -> i32 {
    #[cfg(tuts_extra_checks)]
    assert!(b != 0, "extra check: division by zero");
    a.checked_div(b).unwrap_or(0)
}

fn main() {
    println!("extra checks: {}", if cfg!(tuts_extra_checks) { "on" } else { "off" });
    println!("{}", checked_div(7, 0));
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s05_custom_cfg` (prints `extra checks: off` and `0`). With `RUSTFLAGS="--cfg tuts_extra_checks"` it prints `extra checks: on` and then panics with `extra check: division by zero`. Changing `RUSTFLAGS` rebuilds every crate in the graph, so try it with a separate `CARGO_TARGET_DIR`.

A cfg that is set but undeclared gets the help text that lists your options:

```text
warning: unexpected `cfg` condition name: `tuts_extra_check`
 --> examples/s05_typo.rs:1:7
  |
1 | #[cfg(tuts_extra_check)]
  |       ^^^^^^^^^^^^^^^^ help: there is a config with a similar name: `tuts_extra_checks`
  |
  = help: consider using a Cargo feature instead
  = help: or consider adding in `Cargo.toml` the `check-cfg` lint config for the lint:
           [lints.rust]
           unexpected_cfgs = { level = "warn", check-cfg = ['cfg(tuts_extra_check)'] }
  = help: or consider adding `println!("cargo::rustc-check-cfg=cfg(tuts_extra_check)");` to the top of the `build.rs`
```

In a workspace, put lint settings in `[workspace.lints.rust]` and write `[lints] workspace = true` in each member.

**Quiz:** Under Cargo, you write `#[cfg(feature = "colour")]` on a function that `main` never calls, and the feature is spelled `color` in `Cargo.toml`. What happens with `cargo build --features color`?

- **A.** A compile error: unknown feature
- **B.** A warning from `unexpected_cfgs`, and the function is removed
- **C.** The function is kept, because Cargo corrects the spelling

<details>
<summary>Answer</summary>

**B.** A warning from `unexpected_cfgs`, and the function is removed

Right. The lint warns but the predicate is still evaluated as written: no feature `colour` is enabled, so it is false. Had `main` called the function, you would also get E0425 with the "configured out" note. Turning the lint into an error (`level = "deny"`) is reasonable in CI.

</details>

### Pitfalls

- A cfg emitted by a build script with `cargo::rustc-cfg` must also be declared with `cargo::rustc-check-cfg`, or every use warns.
- `#[allow(unexpected_cfgs)]` on an item does not silence the warning for that item's own `#[cfg]` (checked by hand: the warning still appears), because the cfg is evaluated before the item's other attributes take effect. Declare the cfg instead.

<a id="s6"></a>

## Build scripts

A file named `build.rs` in the package root (or the path in `package.build`) is a build script. Cargo compiles it as a small program **for the host**, runs it before compiling the package, and reads instructions from its standard output. The lifecycle:

1. Cargo builds the script's `[build-dependencies]`, then the script itself.
2. It runs the script with the package directory as working directory and a set of environment variables: `OUT_DIR` (the only place it should write), `TARGET`, `HOST`, `PROFILE` (`debug` or `release`), `OPT_LEVEL`, `CARGO_MANIFEST_DIR`, `CARGO_PKG_*`, `CARGO_FEATURE_<NAME>` for each enabled feature (upper case, `-` becomes `_`), and `CARGO_CFG_<NAME>` for each cfg of the **target** (`CARGO_CFG_TARGET_OS=linux`).
3. It records every line that starts with `cargo::` and applies it when compiling the library, binaries, examples, tests and benches of the package.
4. Next time, it reruns the script only if a `rerun-if-changed` path or `rerun-if-env-changed` variable changed. Without any `rerun-if` line, any change to any file in the package reruns it.

The instructions you will use most (the older one-colon form `cargo:key=value` still works; `cargo::` needs Rust 1.77 or later):

| Instruction | Effect |
|---|---|
| `cargo::rerun-if-changed=PATH` | rerun when this file (or anything in this directory) changes |
| `cargo::rerun-if-env-changed=VAR` | rerun when this environment variable changes |
| `cargo::rustc-cfg=NAME` or `NAME="VALUE"` | pass `--cfg` to rustc for this package |
| `cargo::rustc-check-cfg=cfg(NAME)` | declare a cfg for the `unexpected_cfgs` lint |
| `cargo::rustc-env=VAR=VALUE` | set a variable for `env!` in this package |
| `cargo::warning=MESSAGE` | show a warning in Cargo's output |
| `cargo::rustc-link-lib=NAME`, `cargo::rustc-link-search=PATH` | link a native library (see [Unsafe Rust and FFI](../09-unsafe-ffi/README.md)) |
| `cargo::error=MESSAGE` | fail the build with this message |

This package's build script, run by every build of the package:

```rust
// Build script for lesson 10 (sections 6 and 7).
//
// It runs on the host before the crate is compiled. Everything it prints that
// starts with `cargo::` is an instruction to Cargo.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn main() {
    // Rerun only when these change (the default is "any file in the package").
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=units.txt");
    println!("cargo::rerun-if-env-changed=TUTS_BUILD_WARNING");

    // 1. A custom cfg, declared first so the unexpected_cfgs lint knows it.
    //    Note: target facts come from CARGO_CFG_*, not from cfg!(), because
    //    cfg!() in a build script describes the host the script runs on.
    println!("cargo::rustc-check-cfg=cfg(ansi_colors)");
    let color = env::var_os("CARGO_FEATURE_COLOR").is_some();
    let unix = env::var("CARGO_CFG_TARGET_FAMILY").is_ok_and(|f| f.split(',').any(|x| x == "unix"));
    if color && unix {
        println!("cargo::rustc-cfg=ansi_colors");
    }

    // 2. An environment variable for env!() in the crate.
    let profile = env::var("PROFILE").unwrap_or_default();
    println!("cargo::rustc-env=TUTS_BUILD_PROFILE={profile}");

    // 3. An optional warning, shown by Cargo during the build.
    if let Some(msg) = env::var_os("TUTS_BUILD_WARNING") {
        println!(
            "cargo::warning=TUTS_BUILD_WARNING is set to {}",
            msg.to_string_lossy()
        );
    }

    // 4. Generated code in OUT_DIR, pulled in with include!.
    let table = fs::read_to_string("units.txt").expect("units.txt is next to build.rs");
    let mut code = String::from(
        "/// Generated by build.rs from units.txt.\npub const UNITS: &[(&str, u64)] = &[\n",
    );
    for line in table.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, factor) = line.split_once(' ').expect("`name factor` per line");
        let factor: u64 = factor.trim().parse().expect("factor is a u64");
        writeln!(code, "    ({name:?}, {factor}),").unwrap();
    }
    code.push_str("];\n");
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("units.rs");
    fs::write(out, code).unwrap();
}
```

▶ Compiled and run by every build of this package: [build.rs](build.rs). Its recorded output is in `target/debug/build/advanced-10-cargo-features-<hash>/output`.

The crate sees the results as ordinary cfgs and environment variables:

```rust
fn main() {
    println!("ansi_colors = {}", cfg!(ansi_colors));
    println!("profile     = {}", env!("TUTS_BUILD_PROFILE"));
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s06_build_script_outputs` (prints `ansi_colors = true` and `profile     = debug` on unix; with `--release`, `profile     = release`; with `--no-default-features`, `ansi_colors = false`)

The warning appears when the variable is set, and because of `rerun-if-env-changed` the script reruns when it changes:

```text
$ TUTS_BUILD_WARNING=hello cargo build -p advanced-10-cargo-features
   Compiling advanced-10-cargo-features v0.1.0 (course/02-advanced/10-cargo-features)
warning: advanced-10-cargo-features@0.1.0: TUTS_BUILD_WARNING is set to hello
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
```

Typical jobs for a build script: compiling and linking C code (with the `cc` crate), running `bindgen`, generating code from a schema (protobuf, a lookup table), probing the compiler or the system and emitting cfgs, embedding a git hash with `rustc-env`. When a cfg can be expressed as a Cargo feature or a built-in cfg, prefer that: build scripts slow down every clean build and are opaque to tools.

**Quiz:** On a Linux machine you run `cargo build --target x86_64-pc-windows-gnu`. Inside `build.rs`, what is `cfg!(windows)`?

- **A.** `true`, the build targets Windows
- **B.** `false`, the build script runs on the Linux host
- **C.** It does not compile: `cfg!` is not allowed in build scripts

<details>
<summary>Answer</summary>

**B.** `false`, the build script runs on the Linux host

Right. A build script is compiled for and run on the host, so its own cfgs describe the host. To learn about the target, read `CARGO_CFG_TARGET_OS`, `CARGO_CFG_TARGET_FAMILY` and friends, as this package's script does. Getting this wrong breaks cross compilation only, so it often goes unnoticed.

</details>

**Quiz:** The script above prints `cargo::rerun-if-changed=build.rs` and `cargo::rerun-if-changed=units.txt`. You edit `src/lib.rs` and run `cargo build`. Does the build script run again?

- **A.** Yes, any change in the package reruns it
- **B.** No, only changes to `build.rs` or `units.txt` (or the variable `TUTS_BUILD_WARNING`) do; the library is recompiled with the saved output
- **C.** No, build scripts run only on a clean build

<details>
<summary>Answer</summary>

**B.** No, only changes to `build.rs` or `units.txt` (or the variable `TUTS_BUILD_WARNING`) do; the library is recompiled with the saved output

Right. Any `rerun-if` line replaces the default "any file in the package" rule. Forgetting to list an input is the classic bug: the script reads a file, the file changes, and the build keeps using stale output. A change of features, profile or target also reruns it, because those builds get their own `OUT_DIR`.

</details>

### Pitfalls

- Write only to `OUT_DIR`. Writing into `src/` breaks read-only source checkouts, `cargo publish` verification and parallel builds.
- Build scripts run on the host, so a `build-dependency` is compiled for the host too and gets its own features (resolver 2 and later).
- Network access and expensive work in a build script make every clean build slow and fragile. Cache, or check generated files into the repository and regenerate them with a separate command.

<a id="s7"></a>

## Generated code, include! and compile-time environment

### Generating code into OUT_DIR

The script writes `units.rs` into `OUT_DIR`; for this package it contains:

```text
/// Generated by build.rs from units.txt.
pub const UNITS: &[(&str, u64)] = &[
    ("kib", 1024),
    ("mib", 1048576),
    ("gib", 1073741824),
];
```

`include!(concat!(env!("OUT_DIR"), "/units.rs"))` pastes that file into the module where it appears, as if you had typed it. The library does this in `pub mod generated`. `OUT_DIR` is set for every target of the package, so an example can include the same file:

```rust
mod units {
    include!(concat!(env!("OUT_DIR"), "/units.rs"));
}

fn parse_size(s: &str) -> Option<u64> {
    let (num, unit) = s.split_once(' ')?;
    let factor = units::UNITS.iter().find(|(name, _)| *name == unit)?.1;
    num.parse::<u64>().ok()?.checked_mul(factor)
}

fn main() {
    println!("{:?}", units::UNITS);
    println!("{:?}", parse_size("3 mib"));
    println!("{:?}", parse_size("3 tib"));
    // The library's copy is the same table.
    assert_eq!(units::UNITS, advanced_10_cargo_features::generated::UNITS);
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s07_generated_units` (prints the table, `Some(3145728)` and `None`)

Put the `include!` inside its own module: the generated file can then define helper items without clashing with yours, and it reads like any other module from the outside. Related macros: `include_str!` and `include_bytes!` embed a file's contents as `&'static str` or `&'static [u8; N]`, with the path relative to the source file.

### env!, option_env! and Cargo's variables

`env!("VAR")` reads an environment variable **of the compiler process**, at compile time, and expands to a `&'static str`. If it is unset, compilation fails. `option_env!("VAR")` gives `Option<&'static str>` instead. Neither reads the environment of the running program; that is `std::env::var`.

Cargo sets a number of variables for rustc:

| Variable | Value |
|---|---|
| `CARGO_PKG_NAME`, `CARGO_PKG_VERSION` | `name` and `version` from `[package]` |
| `CARGO_PKG_VERSION_MAJOR`, `_MINOR`, `_PATCH`, `_PRE` | the version's parts |
| `CARGO_PKG_DESCRIPTION`, `CARGO_PKG_AUTHORS`, `CARGO_PKG_REPOSITORY`, `CARGO_PKG_RUST_VERSION` | from `[package]` (empty if unset) |
| `CARGO_MANIFEST_DIR` | absolute path of the directory holding `Cargo.toml` |
| `CARGO_CRATE_NAME` | the crate being compiled (hyphens become `_`) |
| `CARGO_BIN_NAME`, `CARGO_BIN_EXE_<name>` | the binary's name; in integration tests, the path of a binary |
| `OUT_DIR` | the build script's output directory (only if there is a build script) |
| anything from `cargo::rustc-env` | set by your build script |

```rust
fn main() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("{}", env!("CARGO_PKG_DESCRIPTION"));
    println!("crate name: {}", env!("CARGO_CRATE_NAME"));   // the example's crate
    let dir = env!("CARGO_MANIFEST_DIR");                     // absolute path
    println!("manifest dir ends with: {}", dir.ends_with("10-cargo-features"));

    // option_env! gives Option<&'static str>: None when unset at compile time.
    let maybe: Option<&'static str> = option_env!("TUTS_NOT_SET_ANYWHERE");
    println!("{maybe:?}");

    // Both are compile time. std::env::var reads the environment at run time.
    println!("{}", std::env::var("TUTS_NOT_SET_ANYWHERE").is_err());
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s07_pkg_env` (prints `advanced-10-cargo-features 0.1.0`, the description, `crate name: s07_pkg_env`, `manifest dir ends with: true`, `None`, `true`)

A missing variable in `env!` is a compile error without an error code:

```rust
fn main() {
    let v = env!("TUTS_DEFINITELY_UNSET");
    println!("{v}");
}
```

▶ Must fail (no error code): [snippets/s07_env_missing.rs](snippets/s07_env_missing.rs)

```text
error: environment variable `TUTS_DEFINITELY_UNSET` not defined at compile time
 --> snippets/s07_env_missing.rs:5:13
  |
5 |     let v = env!("TUTS_DEFINITELY_UNSET");
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = help: use `std::env::var("TUTS_DEFINITELY_UNSET")` to read the variable at run time
```

**Quiz:** `src/lib.rs` of this package has `pub const CRATE_NAME: &str = env!("CARGO_CRATE_NAME");`. What does this print?

```rust
fn main() {
    println!("{}", env!("CARGO_PKG_NAME"));
    println!("{}", advanced_10_cargo_features::CRATE_NAME);
}
```

- **A.** `advanced-10-cargo-features` twice
- **B.** `advanced-10-cargo-features`, then `advanced_10_cargo_features`
- **C.** `advanced-10-cargo-features`, then the example's own name, because `env!` runs where the constant is used

<details>
<summary>Answer</summary>

**B.** `advanced-10-cargo-features`, then `advanced_10_cargo_features`

Right. The package name keeps its hyphens; the crate name is what you write in paths, so hyphens become underscores. And `env!` expands where it is written, when the library is compiled, so the constant holds the library's crate name no matter who reads it.

▶ Run: `cargo run -p advanced-10-cargo-features --example quiz_s07_crate_name`

</details>

**Quiz:** A CLI prints `option_env!("HOME")`. You build it on your laptop and copy the binary to a server. What does it print there?

- **A.** The server's `HOME`
- **B.** Your laptop's `HOME` at build time, baked into the binary
- **C.** `None`, because `option_env!` only works under `cargo run`

<details>
<summary>Answer</summary>

**B.** Your laptop's `HOME` at build time, baked into the binary

Right. `option_env!` is evaluated by the compiler. That also means the value can leak into release artifacts, and a change of the variable does not trigger a rebuild unless something like `rerun-if-env-changed` tracks it. Use `std::env::var` for run-time configuration.

</details>

### Pitfalls

- `include!` resolves a relative path against the file that contains it; always build the path from `env!("OUT_DIR")` for generated files.
- Values from `env!` end up in the binary. Don't bake secrets in with it.

<a id="s8"></a>

## Workspaces and profiles

### Inheriting from the workspace

A workspace shares one `Cargo.lock`, one `target/` directory, one resolver setting and one set of profiles. It can also share package metadata and dependency versions. This repository's root `Cargo.toml` is a working example:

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

Each lesson inherits from it:

```toml
# course/02-advanced/10-cargo-features/Cargo.toml
[package]
name = "advanced-10-cargo-features"
version = "0.1.0"
edition.workspace = true          # from [workspace.package]

# course/02-advanced/00-overview/Cargo.toml
[dependencies]
tokio = { workspace = true }      # version and features from [workspace.dependencies]
```

Rules worth knowing:

- `[workspace.package]` can hold `version`, `edition`, `rust-version`, `authors`, `license`, `repository` and other metadata. Each member opts in field by field with `field.workspace = true`.
- A member that inherits a dependency may add features (`tokio = { workspace = true, features = ["test-util"] }`) and set `optional = true`, but cannot change the version or remove features: inheritance is additive, like features.
- `default-features = false` must be set in `[workspace.dependencies]` to have any effect, because a member cannot take features away.
- `[workspace.lints]` with `[lints] workspace = true` shares lint levels, including `unexpected_cfgs` check-cfg lists.

### Profiles

A profile is a named set of compiler settings. `cargo build` uses `dev`, `cargo build --release` uses `release`, `cargo test` uses `test` (which inherits from `dev`) and `cargo bench` uses `bench` (from `release`). The settings that matter most:

| Setting | dev | release | What it does |
|---|---|---|---|
| `opt-level` | `0` | `3` | optimization: `0` to `3`, `"s"` and `"z"` for size |
| `debug` | `true` (full) | `false` | debug info: `false`, `"line-tables-only"`, `"limited"`, `true` |
| `debug-assertions` | `true` | `false` | sets `cfg(debug_assertions)` and enables `debug_assert!` |
| `overflow-checks` | `true` | `false` | panic on integer overflow instead of wrapping |
| `lto` | `false` | `false` | `false` is thin local LTO; `"thin"`, `"fat"` or `true` across crates; `"off"` disables it |
| `codegen-units` | `256` | `16` | fewer units: slower build, better code |
| `panic` | `"unwind"` | `"unwind"` | `"abort"` drops unwinding code and sets `cfg(panic = "abort")` |
| `incremental` | `true` | `false` | reuse work between builds |

Profiles are read only from the workspace root. In a member they are ignored with a warning:

```text
warning: profiles for the non root package will be ignored, specify profiles at the workspace root:
package:   /path/to/rust-tuts/course/02-advanced/10-cargo-features/Cargo.toml
workspace: /path/to/rust-tuts/Cargo.toml
```

A typical root configuration:

```toml
[profile.release]
lto = "fat"
codegen-units = 1
panic = "abort"

# Optimize all dependencies even in dev builds (they rarely change).
[profile.dev.package."*"]
opt-level = 2

# One crate gets special treatment.
[profile.dev.package.image-decoder]
opt-level = 3

# Build scripts and proc macros (compiled for the host).
[profile.dev.build-override]
opt-level = 3

# A custom profile: cargo build --profile profiling
[profile.profiling]
inherits = "release"
debug = true
```

Per-package overrides can change `opt-level`, `debug`, `debug-assertions`, `overflow-checks`, `codegen-units`, `incremental` and `strip`, but not `panic` or `lto`, which must agree across the whole binary. A custom profile must name the profile it `inherits` from, and its output goes to `target/<profile-name>/`. Exercise 4 resolves `inherits` chains.

### overflow-checks in practice

```rust
use std::hint::black_box;

fn main() {
    let x: u8 = black_box(255);   // black_box hides the value from the optimizer
    let y = x + 1;                // dev: panic; release: wraps to 0
    println!("{y}");
}
```

▶ Run (panics on purpose): `cargo run -p advanced-10-cargo-features --example s08_overflow_checks`

```text
thread 'main' panicked at examples/s08_overflow_checks.rs:9:13:
attempt to add with overflow
```

Code that relies on either behaviour should say so with the explicit methods, which behave the same in every profile:

```rust
fn main() {
    let x: u8 = std::hint::black_box(255);
    println!("{:?}", x.checked_add(1));     // None
    println!("{}", x.wrapping_add(1));      // 0
    println!("{}", x.saturating_add(1));    // 255
    println!("{:?}", x.overflowing_add(1)); // (0, true)
}
```

▶ Run: `cargo run -p advanced-10-cargo-features --example s08_explicit_overflow`

**Quiz:** What does `cargo run --release -p advanced-10-cargo-features --example s08_overflow_checks` print?

- **A.** It panics with `attempt to add with overflow`, like the dev build
- **B.** `0`
- **C.** `256`

<details>
<summary>Answer</summary>

**B.** `0`

Right. The release profile has `overflow-checks = false`, so `u8` addition wraps. Overflow is not undefined behaviour in Rust: it either panics or wraps, depending on the profile. If you want the check in release too, set `overflow-checks = true` in `[profile.release]`.

▶ Run: `cargo run --release -p advanced-10-cargo-features --example s08_overflow_checks`

</details>

**Quiz:** A member crate's `Cargo.toml` contains `[profile.release] lto = true`. What happens when you build the workspace in release mode?

- **A.** That crate is built with LTO, the others without
- **B.** The setting is ignored, and Cargo warns that profiles belong in the workspace root
- **C.** The build fails

<details>
<summary>Answer</summary>

**B.** The setting is ignored, and Cargo warns that profiles belong in the workspace root

Right. That is the warning quoted above, captured by adding exactly these lines to this package's manifest. Per-crate settings go in the root as `[profile.release.package.NAME]`, and `lto` is not even allowed there, because LTO is a property of the final link.

</details>

### Pitfalls

- `panic = "abort"` in a profile does not apply to `cargo test`: the test harness needs unwinding.
- `opt-level = 0` dependencies make some crates (image decoding, compression, crypto) painfully slow in dev builds; `[profile.dev.package."*"] opt-level = 2` is a common fix that costs only the first build.

<a id="s9"></a>

## Exercises

Ordered from warm-up to hard. Each one is a `todo!()` in [`src/exercises.rs`](src/exercises.rs); check your work with:

```sh
cargo test -p advanced-10-cargo-features
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p advanced-10-cargo-features --features solutions`), and the solution blocks below show the same code.

### 1. Parse build script instructions [Warm-up]

Write `parse_instruction(line) -> Option<Instruction<'_>>` for one line of build script output. Accept `cargo::` and the older `cargo:` prefix, split at the first `=` into key and value, and map `rerun-if-changed`, `warning`, `rustc-env` (`KEY=VALUE`, split again at the first `=`) and `rustc-cfg` (`NAME` or `NAME="VALUE"`, quotes removed) to their variants. Other keys become `Other`. A line without a prefix, without `=`, with an empty key, a `rustc-env` without a second `=`, or a cfg value without quotes gives `None`.

<details>
<summary>Hint</summary>

`strip_prefix("cargo::").or_else(|| line.strip_prefix("cargo:"))` handles both prefixes (try the longer one first). `split_once('=')` splits at the first `=` only, which is exactly what `rustc-env=A=b=c` needs. For the quoted value, chain `strip_prefix('"')?` and `strip_suffix('"')?`.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 1: one line of build script output, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction<'a> {
    /// `cargo::rerun-if-changed=PATH`
    RerunIfChanged(&'a str),
    /// `cargo::rustc-cfg=NAME` or `cargo::rustc-cfg=NAME="VALUE"`
    RustcCfg {
        name: &'a str,
        value: Option<&'a str>,
    },
    /// `cargo::rustc-env=KEY=VALUE`
    RustcEnv { key: &'a str, value: &'a str },
    /// `cargo::warning=MESSAGE`
    Warning(&'a str),
    /// Any other `cargo::KEY=VALUE`
    Other { key: &'a str, value: &'a str },
}

/// Exercise 1: parse one line printed by a build script.
pub fn parse_instruction(line: &str) -> Option<Instruction<'_>> {
    let rest = line
        .strip_prefix("cargo::")
        .or_else(|| line.strip_prefix("cargo:"))?;
    let (key, value) = rest.split_once('=')?;
    if key.is_empty() {
        return None;
    }
    Some(match key {
        "rerun-if-changed" => Instruction::RerunIfChanged(value),
        "warning" => Instruction::Warning(value),
        "rustc-env" => {
            let (key, value) = value.split_once('=')?;
            Instruction::RustcEnv { key, value }
        }
        "rustc-cfg" => match value.split_once('=') {
            None => Instruction::RustcCfg {
                name: value,
                value: None,
            },
            Some((name, quoted)) => {
                let inner = quoted.strip_prefix('"')?.strip_suffix('"')?;
                Instruction::RustcCfg {
                    name,
                    value: Some(inner),
                }
            }
        },
        _ => Instruction::Other { key, value },
    })
}
```

▶ Checked by `cargo test -p advanced-10-cargo-features --features solutions` against [src/solutions.rs](src/solutions.rs).

</details>

### 2. Resolve a feature table [Easy-medium]

Write `resolve_features(table, requested, default_features) -> Result<Resolved, String>`. Start from `requested`, plus `"default"` if `default_features` is true and the table has that key. Expand transitively: `"dep:NAME"` adds `NAME` to `deps`, `"NAME/FEAT"` adds `NAME` to `deps` and the entry to `dep_features`, anything else is another feature to expand. An unknown feature is an `Err` that names it. Cycles in the table must not loop. With the table from section 3, requesting `full` gives the features `color, emoji, full, serde` and the dependencies `serde, termcolor, unicode-width`.

<details>
<summary>Hint</summary>

A worklist (`Vec<&str>`) plus the output `BTreeSet` as the "seen" set: `BTreeSet::insert` returns `false` for a feature that is already there, so skip it. Check that a feature exists before inserting it.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 2: the result of resolving a feature request.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Resolved {
    /// Features of this package that end up enabled (including `default`).
    pub features: BTreeSet<String>,
    /// Optional dependencies that end up enabled.
    pub deps: BTreeSet<String>,
    /// Features enabled on dependencies, as `"dep/feature"`.
    pub dep_features: BTreeSet<String>,
}

/// Exercise 2: expand the requested features through a `[features]` table.
pub fn resolve_features(
    table: &BTreeMap<&str, Vec<&str>>,
    requested: &[&str],
    default_features: bool,
) -> Result<Resolved, String> {
    let mut out = Resolved::default();
    let mut todo: Vec<&str> = requested.to_vec();
    if default_features && table.contains_key("default") {
        todo.push("default");
    }
    while let Some(feature) = todo.pop() {
        let Some(entries) = table.get(feature) else {
            return Err(format!("unknown feature `{feature}`"));
        };
        if !out.features.insert(feature.to_string()) {
            continue; // already expanded
        }
        for &entry in entries {
            if let Some(dep) = entry.strip_prefix("dep:") {
                out.deps.insert(dep.to_string());
            } else if let Some((dep, _)) = entry.split_once('/') {
                out.deps.insert(dep.to_string());
                out.dep_features.insert(entry.to_string());
            } else {
                todo.push(entry);
            }
        }
    }
    Ok(out)
}
```

▶ Checked by `cargo test -p advanced-10-cargo-features --features solutions` against [src/solutions.rs](src/solutions.rs). The real resolver also handles `name?/feat`, implicit features for optional dependencies without `dep:`, and features of other packages; the exercise keeps the core.

</details>

### 3. Find non-additive combinations [Medium]

Write `find_conflicts(table, exclusive) -> Result<Vec<(String, String)>, String>`. For every pair of keys `(a, b)` with `a <= b` in the table's order (so `a == b` is included), resolve `[a, b]` without default features; if the result contains both halves of any pair in `exclusive`, record `(a, b)`. For `default = ["rustls"]`, `native`, `rustls`, `fast` with `native` and `rustls` exclusive, the answer is `[("default", "native"), ("native", "rustls")]`.

<details>
<summary>Hint</summary>

Reuse `resolve_features`. Pairs are enough: the closure of a set of features is the union of the closures of its members, so if any set enables both halves of an exclusive pair, some two of its members already do.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 3: find the pairs of features that, enabled together, turn on
/// both halves of a mutually exclusive pair.
pub fn find_conflicts(
    table: &BTreeMap<&str, Vec<&str>>,
    exclusive: &[(&str, &str)],
) -> Result<Vec<(String, String)>, String> {
    let names: Vec<&str> = table.keys().copied().collect();
    let mut found = Vec::new();
    for (i, &a) in names.iter().enumerate() {
        for &b in &names[i..] {
            let on = resolve_features(table, &[a, b], false)?.features;
            if exclusive
                .iter()
                .any(|(x, y)| on.contains(*x) && on.contains(*y))
            {
                found.push((a.to_string(), b.to_string()));
            }
        }
    }
    Ok(found)
}
```

▶ Checked by `cargo test -p advanced-10-cargo-features --features solutions` against [src/solutions.rs](src/solutions.rs). An empty result means `--all-features` cannot hit the conflict either.

</details>

### 4. Resolve a profile through inherits [Harder]

Given `builtin_profile` (the `dev` and `release` defaults, provided), write `resolve_profile(profiles, name) -> Result<Profile, String>`. `dev` and `release` start from the built-in values and may be overridden by an entry in `profiles`, which must not set `inherits`. Any other name must exist, must set `inherits`, and applies its `Some` fields on top of its resolved parent. Unknown profiles, a missing `inherits` and cycles are errors.

<details>
<summary>Hint</summary>

Walk up the `inherits` chain first, collecting names into a `Vec` until you hit a built-in (a name already in the `Vec` is a cycle). Then apply the overrides walking back down: `chain.iter().rev()`, and `field = spec.field.unwrap_or(field)` for each setting.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 4: resolve a profile by name through its `inherits` chain.
pub fn resolve_profile(
    profiles: &BTreeMap<&str, ProfileSpec>,
    name: &str,
) -> Result<Profile, String> {
    let mut chain: Vec<&str> = Vec::new();
    let mut current = name;
    let mut base = loop {
        if chain.contains(&current) {
            return Err(format!("profile inheritance cycle at `{current}`"));
        }
        chain.push(current);
        if let Some(builtin) = builtin_profile(current) {
            if profiles.get(current).is_some_and(|s| s.inherits.is_some()) {
                return Err(format!("`inherits` must not be set on `{current}`"));
            }
            break builtin;
        }
        let spec = profiles
            .get(current)
            .ok_or_else(|| format!("unknown profile `{current}`"))?;
        current = spec
            .inherits
            .as_deref()
            .ok_or_else(|| format!("profile `{current}` needs `inherits`"))?;
    };
    // Apply the overrides from the root of the chain down to `name`.
    for link in chain.iter().rev() {
        if let Some(spec) = profiles.get(link) {
            base.opt_level = spec.opt_level.unwrap_or(base.opt_level);
            base.debug = spec.debug.unwrap_or(base.debug);
            base.lto = spec.lto.unwrap_or(base.lto);
            base.codegen_units = spec.codegen_units.unwrap_or(base.codegen_units);
            base.overflow_checks = spec.overflow_checks.unwrap_or(base.overflow_checks);
            base.panic_abort = spec.panic_abort.unwrap_or(base.panic_abort);
        }
    }
    Ok(base)
}
```

▶ Checked by `cargo test -p advanced-10-cargo-features --features solutions` against [src/solutions.rs](src/solutions.rs). `ProfileSpec`, `Profile` and `builtin_profile` are defined there too. The model is simplified (`debug` and `lto` are booleans here); the merge order is Cargo's.

</details>

### 5. Evaluate a cfg predicate [Hard]

Write `eval_cfg(predicate, active) -> Result<bool, String>`, where `active` lists cfgs as `rustc --print cfg` does (`unix`, `target_os="linux"`, `feature="color"`). Support `NAME`, `NAME = "VALUE"`, `all(...)`, `any(...)` and `not(...)`, whitespace between tokens and trailing commas. `all()` is true, `any()` is false. Malformed input (missing parenthesis, `not` with other than one argument, an unquoted value, leftover input) is an `Err`. `eval_cfg("all(unix, not(debug_assertions))", &["unix"])` is `Ok(true)`.

<details>
<summary>Hint</summary>

A recursive descent parser over a `&str` and a byte position. `pred` reads a name; if it is `all`, `any` or `not` it expects `(` and a list, otherwise it looks for an optional `= "..."`. Build `name="value"` and compare with the active list. Make the helper methods return `&'a str` tied to the input, not to `&self`, or the borrow checker will stop you from advancing the position while holding a name.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 5: evaluate a cfg predicate against the active cfgs.
pub fn eval_cfg(predicate: &str, active: &[&str]) -> Result<bool, String> {
    let mut p = Parser {
        src: predicate,
        pos: 0,
    };
    let value = p.pred(active)?;
    p.skip_ws();
    if p.pos != p.src.len() {
        return Err(format!("unexpected input at byte {}", p.pos));
    }
    Ok(value)
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn skip_ws(&mut self) {
        let trimmed = self.rest().trim_start();
        self.pos = self.src.len() - trimmed.len();
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip_ws();
        if self.rest().starts_with(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn ident(&mut self) -> Result<&'a str, String> {
        self.skip_ws();
        let len = self
            .rest()
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(self.rest().len());
        if len == 0 {
            return Err(format!("expected a name at byte {}", self.pos));
        }
        let start = self.pos;
        self.pos += len;
        Ok(&self.src[start..self.pos])
    }

    fn pred(&mut self, active: &[&str]) -> Result<bool, String> {
        let name = self.ident()?;
        match name {
            "all" | "any" | "not" => {
                if !self.eat('(') {
                    return Err(format!("expected `(` after `{name}`"));
                }
                let args = self.list(active)?;
                match name {
                    "all" => Ok(args.iter().all(|&b| b)),
                    "any" => Ok(args.iter().any(|&b| b)),
                    _ if args.len() == 1 => Ok(!args[0]),
                    _ => Err(format!("`not` takes 1 argument, got {}", args.len())),
                }
            }
            _ => {
                if !self.eat('=') {
                    return Ok(active.contains(&name));
                }
                self.skip_ws();
                let rest = self.rest();
                let inner = rest
                    .strip_prefix('"')
                    .ok_or_else(|| format!("expected a string after `{name} =`"))?;
                let end = inner
                    .find('"')
                    .ok_or_else(|| "unterminated string".to_string())?;
                let value = &inner[..end];
                self.pos += end + 2;
                let wanted = format!("{name}=\"{value}\"");
                Ok(active.contains(&wanted.as_str()))
            }
        }
    }

    /// Parses `p, p, ... )` after an opening parenthesis; a trailing comma is allowed.
    fn list(&mut self, active: &[&str]) -> Result<Vec<bool>, String> {
        let mut out = Vec::new();
        loop {
            if self.eat(')') {
                return Ok(out);
            }
            out.push(self.pred(active)?);
            if !self.eat(',') {
                return if self.eat(')') {
                    Ok(out)
                } else {
                    Err(format!("expected `,` or `)` at byte {}", self.pos))
                };
            }
        }
    }
}
```

▶ Checked by `cargo test -p advanced-10-cargo-features --features solutions` against [src/solutions.rs](src/solutions.rs). Unlike rustc, this evaluates every argument even after the result is known, so a malformed later argument is always reported.

</details>

<a id="s10"></a>

## Cheat sheet

| You want | Write |
|---|---|
| code only on some targets or features | `#[cfg(predicate)]` on the item, field, statement or match arm |
| a bool, both branches compile everywhere | `cfg!(predicate)` |
| an attribute under a condition | `#[cfg_attr(predicate, attr, ...)]` |
| combine conditions | `all(...)`, `any(...)`, `not(...)`; `all()` is true, `any()` is false |
| platform checks | `unix`, `windows`, `target_os = "..."`, `target_arch = "..."`, `target_pointer_width = "64"` |
| debug-only code | `#[cfg(debug_assertions)]`, `debug_assert!` |
| test-only code | `#[cfg(test)] mod tests { ... }` |
| a feature | `[features] name = [...]`, then `#[cfg(feature = "name")]` |
| an optional dependency | `optional = true` plus `feature = ["dep:name"]` |
| a dependency's feature, only if enabled | `"name?/feat"` |
| a target that needs a feature | `required-features = ["name"]` |
| build flags | `--features a,b`, `--no-default-features`, `--all-features` |
| declare a custom cfg | `[lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ["cfg(name)"] }` or `cargo::rustc-check-cfg` |
| set a cfg from a build script | `cargo::rustc-cfg=name` (and declare it) |
| target facts in a build script | `CARGO_CFG_TARGET_OS` and friends, never `cfg!` |
| generated code | write to `OUT_DIR`, then `include!(concat!(env!("OUT_DIR"), "/file.rs"))` |
| compile-time variables | `env!("VAR")` (required), `option_env!("VAR")` (optional), `CARGO_PKG_*` |
| run-time variables | `std::env::var("VAR")` |
| shared metadata and versions | `[workspace.package]`, `[workspace.dependencies]`, `field.workspace = true` |
| faster or smaller release builds | `[profile.release]` `lto`, `codegen-units = 1`, `opt-level = "s"`, `panic = "abort"` |
| optimized dependencies in dev | `[profile.dev.package."*"] opt-level = 2` |

Rules to remember:

- Features are unified: one copy of a crate per version, with the union of all requested features. Make them additive.
- `#[cfg]` removes code before type checking; `cfg!` does not.
- Build scripts run on the host; list every input with `rerun-if-changed`.
- Profiles live in the workspace root only.

---

Further reading: [The Cargo Book: Features](https://doc.rust-lang.org/cargo/reference/features.html) · [Feature resolver version 2](https://doc.rust-lang.org/cargo/reference/resolver.html#feature-resolver-version-2) · [Build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) · [Environment variables](https://doc.rust-lang.org/cargo/reference/environment-variables.html) · [Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) · [Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) · [Reference: Conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html) · [rustc book: Checking conditional configurations](https://doc.rust-lang.org/rustc/check-cfg.html) · [std::env!](https://doc.rust-lang.org/std/macro.env.html) · [std::include!](https://doc.rust-lang.org/std/macro.include.html)

[Back to the Advanced Rust overview](../README.md) · [Next: no_std, core and alloc](../11-no-std/README.md)
