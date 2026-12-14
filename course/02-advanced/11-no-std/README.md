*Advanced Rust · Deep dive 11 of 12*

# no_std, core and alloc

Rust's standard library is three crates stacked on each other: `core` (no heap, no OS), `alloc` (heap collections, given an allocator) and `std` (the OS: files, threads, sockets, time). A `#![no_std]` crate opts out of the top layer, which is what firmware, kernels, bootloaders, WebAssembly modules without WASI and many portable libraries do. This deep dive covers what lives in each layer, what you lose and how to get it back, how to write a library that works with and without `std`, how to format and collect without a heap, and how panics and allocation are wired up when there is no operating system. Every code block below is checked with rustc 1.97 on the 2024 edition by this repository's checker.

## How to use this lesson

This directory is the Cargo package `advanced-11-no-std`. Its library is itself `#![no_std]` (see [src/lib.rs](src/lib.rs)), so the exercises are real no_std code; the tests in [tests/exercises.rs](tests/exercises.rs) are ordinary std programs that call it.

- Every runnable block is a program in [`examples/`](examples/). The line under the block gives the command, for example `cargo run -p advanced-11-no-std --example s01_where_types_live`. Several examples are themselves `#![no_std]` crates that link `std` back in only for `println!`, so that every other name in them has to come from `core` or `alloc`.
- Every block that is meant to fail is in [`snippets/`](snippets/), with the expected error on its first lines. Snippets without `fn main` are compiled as a library, which is how most no_std code ships. Try `rustc --edition 2024 --crate-type lib snippets/<name>.rs` to see the full message.
- Quiz answers link to the program that proves them, inside the Answer block.
- The exercises in section 9 live in [`src/exercises.rs`](src/exercises.rs): `cargo test -p advanced-11-no-std` runs the tests against your code, and `cargo test -p advanced-11-no-std --features solutions` runs them against [`src/solutions.rs`](src/solutions.rs).
- `cargo xtask check course/02-advanced/11-no-std` checks everything at once.

One Rust block, a bare-metal binary in section 7, cannot be built on a normal host and is marked as not checked; the target commands in section 8 are shell and are not run by the checker.

**Sections:** [1 · Three layers](#s1) · [2 · Life without std](#s2) · [3 · extern crate alloc](#s3) · [4 · An optional std feature](#s4) · [5 · Fixed capacity, no heap](#s5) · [6 · Errors](#s6) · [7 · Panics and allocators](#s7) · [8 · Targets and testing](#s8) · [Exercises](#s9) · [Cheat sheet](#s10)

<a id="s1"></a>

## 1. core, alloc and std: three layers

| Crate | Needs | Gives you |
|---|---|---|
| `core` | nothing: no heap, no OS, not even a C library | primitives and their methods, `Option`, `Result`, iterators, slices and `str`, `fmt`, `cell`, `sync::atomic`, `mem`, `ptr`, `time::Duration`, `net::Ipv4Addr`, `ffi::CStr`, `error::Error` |
| `alloc` | `core` plus a global allocator | `Box`, `Vec`, `String`, `Rc`, `Arc`, `BTreeMap`, `BTreeSet`, `VecDeque`, `BinaryHeap`, `format!`, `vec!`, `ToString`, slice `sort` and `to_vec` |
| `std` | `core`, `alloc` and an operating system | everything above (re-exported), plus `HashMap`, `HashSet`, `io`, `fs`, `net` sockets, `thread`, `sync::Mutex`, `time::Instant`, `env`, `process`, `println!`, float math such as `sqrt` |

`std` is mostly a facade: `std::vec::Vec` is a re-export of `alloc::vec::Vec`, and `std::option::Option` is `core::option::Option`. `type_name` shows where a type is really defined:

```rust
// type_name shows the path where a type is really defined, not the path you used.
use std::any::type_name;

fn main() {
    println!("{}", type_name::<std::option::Option<u8>>());
    println!("{}", type_name::<std::time::Duration>());
    println!("{}", type_name::<std::vec::Vec<i32>>());
    println!("{}", type_name::<std::string::String>());
    println!("{}", type_name::<std::collections::HashMap<u8, u8>>());
    println!("{}", type_name::<dyn std::error::Error>());
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s01_where_types_live`

```text
core::option::Option<u8>
core::time::Duration
alloc::vec::Vec<i32>
alloc::string::String
std::collections::hash::map::HashMap<u8, u8>
dyn core::error::Error
```

(`type_name` is meant for diagnostics and its exact output is not guaranteed between compiler versions; this is what 1.97 prints.) `HashMap` is the one common collection that is defined in `std` itself. Its default hasher, `RandomState`, seeds itself from the operating system's random number source to resist hash-flooding attacks, and `alloc` cannot assume there is one.

Because the paths are re-exports, there is no conversion between them. A function that takes `&alloc::vec::Vec<i32>` accepts a `std::vec::Vec<i32>`, and a `&dyn std::error::Error` is a `&dyn core::error::Error`:

```rust
// std re-exports core and alloc: the two paths name one and the same item.
extern crate alloc; // even a std crate must declare alloc before naming it

fn total(v: &alloc::vec::Vec<i32>) -> i32 {
    v.iter().sum()
}

fn describe(e: &dyn core::error::Error) -> String {
    format!("error: {e}")
}

fn main() {
    let v: std::vec::Vec<i32> = vec![1, 2, 3];
    println!("{}", total(&v)); // a std::vec::Vec is an alloc::vec::Vec

    let parse_err = "x".parse::<u8>().unwrap_err();
    let as_std: &dyn std::error::Error = &parse_err;
    println!("{}", describe(as_std)); // dyn std::error::Error is dyn core::error::Error
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s01_same_type_two_paths`

```text
6
error: invalid digit found in string
```

The prelude follows the layer. In a normal crate the prelude is `std::prelude::rust_2024`, which brings in `Vec`, `String`, `Box`, `ToString`, `format!`, `vec!` and `println!`. In a `#![no_std]` crate it is `core::prelude::rust_2024`: `Option`, `Result`, `Iterator`, `Clone`, `Copy` and friends, but nothing that allocates. Section 3 shows what that means in practice.

**Quiz:** What does this print?

```rust
use std::any::type_name;

fn main() {
    println!("{}", type_name::<std::collections::BTreeMap<u8, u8>>());
    println!("{}", type_name::<std::sync::Arc<u8>>());
    println!("{}", type_name::<std::sync::Mutex<u8>>());
}
```

- **A.** Three `std::...` paths, because those are the paths used in the code.
- **B.** `alloc::...` for `BTreeMap` and `Arc`, `std::...` for `Mutex`.
- **C.** `alloc::...` for all three.

<details>
<summary>Answer</summary>

**B.** `alloc::...` for `BTreeMap` and `Arc`, `std::...` for `Mutex`.

Right. `BTreeMap` only needs an allocator, and `Arc` only needs an allocator and atomic instructions, so both live in `alloc`. A `Mutex` that blocks needs the operating system to put a thread to sleep, so it is in `std`. In no_std code a lock is usually a spin lock or a critical section (on a single-core microcontroller, briefly disabling interrupts).

```text
alloc::collections::btree::map::BTreeMap<u8, u8>
alloc::sync::Arc<u8>
std::sync::poison::mutex::Mutex<u8>
```

▶ Run: `cargo run -p advanced-11-no-std --example quiz_s01_btreemap_arc_mutex`

</details>

**Quiz:** A normal std binary, with no `extern crate` lines, names `alloc::vec::Vec` directly:

```rust
fn total(v: &alloc::vec::Vec<i32>) -> i32 {
    v.iter().sum()
}

fn main() {
    println!("{}", total(&vec![1, 2, 3]));
}
```

- **A.** It compiles: `alloc` is always linked under `std`, so the path resolves.
- **B.** It fails with E0433: `alloc` is not in scope until you write `extern crate alloc;`.
- **C.** It compiles with a warning to use `std::vec::Vec` instead.

<details>
<summary>Answer</summary>

**B.** It fails with E0433: `alloc` is not in scope until you write `extern crate alloc;`.

Right. Cargo puts your dependencies and `core` and `std` in the extern prelude, but not `alloc`, even though `std` links it. `extern crate alloc;` adds it, which is why `s01_same_type_two_paths` starts with that line. rustc says "use of unresolved module or unlinked crate `alloc`" with the help line "add `extern crate alloc` to use the `alloc` crate".

▶ Must fail with E0433: [snippets/quiz_s01_alloc_needs_extern_crate.rs](snippets/quiz_s01_alloc_needs_extern_crate.rs)

</details>

<a id="s2"></a>

## 2. Life without std

`#![no_std]` at the top of `lib.rs` (or `main.rs`) unlinks `std` and switches the prelude to `core`'s. What disappears:

| Gone | Why | What no_std code uses instead |
|---|---|---|
| `println!`, `eprintln!`, `dbg!` | they write to the process's stdout and stderr | `core::fmt::Write` into a buffer, a UART or RTT driver, `defmt` on embedded |
| `Vec`, `String`, `Box`, `format!` | no heap unless you add `alloc` | `extern crate alloc` (section 3), or fixed-capacity types (section 5) |
| `HashMap`, `HashSet` | need OS randomness for `RandomState` | `alloc::collections::BTreeMap`, or the `hashbrown` crate with a fixed hasher |
| `std::thread`, `Mutex`, `Condvar` | need an OS scheduler | interrupts, an RTOS or async executor, `core::sync::atomic`, spin locks |
| `std::io`, `fs`, sockets | need an OS | `core::fmt::Write`, your own traits, `embedded-io` |
| `Instant`, `SystemTime` | need a clock from the OS | a hardware timer; `core::time::Duration` is still there |
| `f64::sqrt`, `floor`, `powi`, `sin`, ... | implemented by the platform's math library | the `libm` crate (`libm::sqrt(x)`) |
| `std::error::Error` | (not gone) | `core::error::Error`, stable since Rust 1.81; `std::error::Error` is a re-export of it |

The errors are the ordinary name-resolution ones. A macro that does not exist:

```rust
#![no_std]

pub fn greet(name: &str) -> usize {
    println!("hello, {name}");
    name.len()
}
```

▶ Must fail to compile: [snippets/s02_println_in_no_std.rs](snippets/s02_println_in_no_std.rs)

```text
error: cannot find macro `println` in this scope
```

A `std::` path, because the crate `std` is not linked at all:

```rust
#![no_std]

use std::collections::HashMap;

pub fn count(keys: &[u8]) -> usize {
    let mut m: HashMap<u8, usize> = HashMap::new();
    for &k in keys {
        *m.entry(k).or_insert(0) += 1;
    }
    m.len()
}
```

▶ Must fail with E0433: [snippets/s02_std_hashmap_in_no_std.rs](snippets/s02_std_hashmap_in_no_std.rs)

```text
error[E0433]: cannot find module or crate `std` in this scope
```

And a method that does not exist on `f64`, because `sqrt` is an inherent method added by `std`, not by `core`:

```rust
#![no_std]

pub fn hypot(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}
```

▶ Must fail with E0599: [snippets/s02_sqrt_in_no_std.rs](snippets/s02_sqrt_in_no_std.rs)

```text
error[E0599]: no method named `sqrt` found for type `f64` in the current scope
```

What you keep is a lot. Iterators, slices, `str` parsing, formatting traits, `Cell` and `RefCell`, atomics, `Duration` and the IP address types all live in `core`. This example is a `#![no_std]` crate that links `std` only for `println!`; everything else comes from `core`:

```rust
// A #![no_std] crate that links std back in only for println!, so every other
// name below must come from core (the prelude is core's, not std's).
#![no_std]
extern crate std;
use std::println;

use core::cell::Cell;
use core::net::Ipv4Addr;
use core::sync::atomic::{AtomicU32, Ordering};
use core::time::Duration;

fn main() {
    let mut readings = [21, 19, 25, 23];
    readings.sort_unstable(); // sort_unstable is in core; sort (stable) needs alloc
    let max = readings.iter().copied().max();
    println!("{readings:?} max={max:?}");

    let ip: Ipv4Addr = "192.168.1.20".parse().unwrap();
    println!("{ip} private={}", ip.is_private());

    let timeout = Duration::from_millis(1500) * 2;
    println!("{timeout:?}");

    let hits = Cell::new(0u8);
    hits.set(hits.get() + 1);
    let total = AtomicU32::new(10);
    total.fetch_add(5, Ordering::Relaxed);
    println!("cell={} atomic={}", hits.get(), total.load(Ordering::Relaxed));

    let x: f64 = -2.5;
    println!("abs={} clamp={}", x.abs(), x.clamp(-1.0, 1.0));
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s02_core_toolbox`

```text
[19, 21, 23, 25] max=Some(25)
192.168.1.20 private=true
3s
cell=1 atomic=15
abs=2.5 clamp=-1
```

One thing in that example is the reverse of what you might expect: `extern crate std;` makes `std::println!` reachable, but it does not change the prelude, so `Vec` or `format!` would still be unknown names there. That makes such examples a decent no_std test, with one gap: inherent methods that `std` adds, such as `f64::sqrt`, do become callable once `std` is linked, so these examples avoid them.

**Quiz:** Which function in this `#![no_std]` library fails to compile?

```rust
#![no_std]

pub fn magnitude(x: f64) -> f64 {
    x.abs()
}

pub fn whole_part(x: f64) -> f64 {
    x.floor()
}
```

- **A.** Both: there is no float math at all without `std`.
- **B.** Only `whole_part`: `floor` is not in `core`.
- **C.** Neither: `abs` and `floor` are both simple bit operations.

<details>
<summary>Answer</summary>

**B.** Only `whole_part`: `floor` is not in `core`.

Right. On this toolchain `abs`, `signum`, `copysign`, `min`, `max` and `clamp` are available in `core`, because they are pure bit manipulation or comparisons. `floor`, `ceil`, `round`, `trunc`, `sqrt`, `powi`, `powf`, `exp`, `ln` and the trigonometric functions are added by `std`, which forwards them to the platform's math library (or to compiler intrinsics that may lower to calls into it). In no_std code, use the `libm` crate. The snippet's only error is E0599 on `floor`.

▶ Must fail with E0599: [snippets/quiz_s02_floor_not_abs.rs](snippets/quiz_s02_floor_not_abs.rs)

</details>

**Quiz:** In a `#![no_std]` library without `alloc`, which of these two compile?

```rust
#![no_std]

pub fn smallest_first(v: &mut [u32]) {
    v.sort_unstable();
}

pub fn smallest_first_stable(v: &mut [u32]) {
    v.sort();
}
```

- **A.** Only `smallest_first` (`sort_unstable`).
- **B.** Only `smallest_first_stable` (`sort`).
- **C.** Both: sorting a slice in place needs no heap.

<details>
<summary>Answer</summary>

**A.** Only `smallest_first` (`sort_unstable`).

Right. The stable sort (`sort`, `sort_by`, `sort_by_key`) is a merge-based sort that allocates a scratch buffer, so it is defined in `alloc`. `sort_unstable` works in place and lives in `core`. With `extern crate alloc;` both work, which matters for exercise 4.

▶ Must fail with E0599: [snippets/quiz_s02_sort_needs_alloc.rs](snippets/quiz_s02_sort_needs_alloc.rs)

</details>

### Pitfalls

- With `#![cfg_attr(not(test), no_std)]` or `#![cfg_attr(not(feature = "std"), no_std)]` at the top, `x.sqrt()` compiles in the test or std build and fails only in the no_std one. Build the no_std configuration in CI (section 8).
- `core::time::Duration` exists, but nothing in `core` can tell you what time it is. Pass time in from the outside (a tick count, a `Duration` since boot).

<a id="s3"></a>

## 3. extern crate alloc: the heap without an OS

If the platform has a heap (or you give it one, section 7), `extern crate alloc;` brings back the collections. Unlike `std`, the `alloc` crate is never in the prelude, so every name is imported explicitly:

```rust
// A #![no_std] crate: Vec, String, Box, BTreeMap, vec! and format! all come
// from alloc and must be imported. std is linked only for println!.
#![no_std]
extern crate alloc;
extern crate std;
use std::println;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec; // the vec! macro (and the vec module)
use alloc::vec::Vec;

fn main() {
    let mut stock: BTreeMap<String, u32> = BTreeMap::new();
    for (item, qty) in [("bolt", 40), ("nut", 25), ("bolt", 10), ("gear", 3)] {
        *stock.entry(item.to_string()).or_insert(0) += qty;
    }
    println!("{stock:?}"); // BTreeMap iterates in key order

    let low: Vec<&str> = stock
        .iter()
        .filter(|&(_, &qty)| qty < 30)
        .map(|(name, _)| name.as_str())
        .collect();
    println!("low: {low:?}");

    let label: String = format!("{} kinds", stock.len());
    let rule: Box<dyn Fn(u32) -> bool> = Box::new(|qty| qty >= 10);
    let sizes = vec![8u8, 10, 12];
    println!("{label}, rule(5)={}, sizes={sizes:?}", rule(5));
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s03_alloc_basics`

```text
{"bolt": 50, "gear": 3, "nut": 25}
low: ["gear", "nut"]
3 kinds, rule(5)=false, sizes=[8, 10, 12]
```

Three details in the import list matter:

- `use alloc::vec;` imports both the `vec` module and the `vec!` macro, which share the name. `use alloc::vec::Vec;` alone does not give you `vec!`.
- `format!` is `alloc::format`. `write!` and `writeln!` are in `core` and need no import, because they only call `fmt::Write` methods.
- `ToString` is a trait in `alloc::string`; without importing it, `.to_string()` is not found.

`extern crate alloc;` links the crate, but it does not touch the prelude:

```rust
#![no_std]
extern crate alloc;

pub fn total(v: &Vec<u32>) -> u32 {
    v.iter().sum()
}
```

▶ Must fail with E0425: [snippets/s03_vec_not_in_prelude.rs](snippets/s03_vec_not_in_prelude.rs)

```text
error[E0425]: cannot find type `Vec` in this scope
 --> s03_vec_not_in_prelude.rs:6:18
  |
6 | pub fn total(v: &Vec<u32>) -> u32 {
  |                  ^^^ not found in this scope
  |
help: consider importing this struct
  |
4 + use alloc::vec::Vec;
  |
```

The same goes for the macros:

```rust
#![no_std]
extern crate alloc;

use alloc::string::String;

pub fn label(n: u32) -> String {
    format!("item #{n}")
}
```

▶ Must fail to compile: [snippets/s03_format_needs_import.rs](snippets/s03_format_needs_import.rs)

```text
error: cannot find macro `format` in this scope
```

(with the help line "consider importing this macro: `use alloc::format;`").

**Quiz:** You need a map in a `#![no_std]` crate that has `alloc`. What happens with this import?

```rust
#![no_std]
extern crate alloc;

use alloc::collections::HashMap;

pub fn empty() -> usize {
    let m: HashMap<u8, u8> = HashMap::new();
    m.len()
}
```

- **A.** It compiles: `alloc` provides `HashMap` with a fixed, non-random hasher.
- **B.** It fails with E0432: there is no `HashMap` in `alloc::collections`.
- **C.** It compiles, but panics at run time when the map is first used, because there is no random source.

<details>
<summary>Answer</summary>

**B.** It fails with E0432: there is no `HashMap` in `alloc::collections`.

Right. `alloc::collections` has `BTreeMap`, `BTreeSet`, `VecDeque`, `LinkedList` and `BinaryHeap`. `HashMap` is in `std` because its default hasher needs OS randomness. Use `BTreeMap` (keys need `Ord` instead of `Hash`, and iteration is sorted, which makes output deterministic), or the `hashbrown` crate, which is the hash table behind `std`'s `HashMap` and also works in no_std crates.

▶ Must fail with E0432: [snippets/quiz_s03_alloc_hashmap.rs](snippets/quiz_s03_alloc_hashmap.rs)

</details>

**Quiz:** Does this compile?

```rust
#![no_std]
extern crate alloc;

use alloc::vec::Vec;

pub fn primes() -> Vec<u32> {
    vec![2, 3, 5, 7]
}
```

- **A.** Yes: importing `Vec` brings its macro along.
- **B.** No: `vec!` is not found; it needs `use alloc::vec;`.
- **C.** No: `vec!` does not exist without `std`; build the `Vec` with `push`.

<details>
<summary>Answer</summary>

**B.** No: `vec!` is not found; it needs `use alloc::vec;`.

Right. Macros and types live in different namespaces. `vec!` is exported from the root of `alloc`, and `use alloc::vec;` imports the macro together with the module of the same name (you could also write `alloc::vec![2, 3, 5, 7]`). rustc's help line suggests `use alloc::vec;`.

▶ Must fail to compile: [snippets/quiz_s03_vec_macro_not_imported.rs](snippets/quiz_s03_vec_macro_not_imported.rs)

</details>

### Pitfalls

- `alloc` still needs a global allocator at link time. In a std program that is the system allocator; in a no_std binary you must provide one (section 7). A library never provides one: it only uses whatever the final binary chose.
- `Arc` and the `alloc::sync` module only exist on targets with atomic compare-and-swap. On `thumbv6m-none-eabi` (Cortex-M0), for example, there is no `alloc::sync::Arc`.

<a id="s4"></a>

## 4. A no_std library with an optional std feature

Most portable crates are `#![no_std]` and add extra API when the user turns on a `std` feature. This lesson's crate is built that way. The manifest:

```toml
[features]
solutions = []
# Additive: links std and adds std-only API (see src/port.rs). The library is #![no_std] without it.
std = []
```

The top of `src/lib.rs`:

```rust
#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod port;
```

▶ This is [src/lib.rs](src/lib.rs) of this lesson, built by every check (and with `--features std` by `cargo clippy -p advanced-11-no-std --lib --features std`).

The crate is always `#![no_std]`. With the feature, it links `std` as an ordinary extern crate and code gated on `#[cfg(feature = "std")]` can name `std::...` paths. Everything else is written against `core` and `alloc` in both configurations, so the paths you see are the same whether the feature is on or off. The library's demo module, [src/port.rs](src/port.rs), parses a port number with only `core`, and adds a conversion into `std::io::Error` when `std` is available:

```rust
// Only with `--features std`: std::io::Error exists only in std.
#[cfg(feature = "std")]
impl From<PortError> for std::io::Error {
    fn from(e: PortError) -> Self {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
    }
}
```

▶ This is the end of [src/port.rs](src/port.rs); `cargo test -p advanced-11-no-std --features std --lib` also runs its unit test.

Users of the library do not have to care that it is no_std. This is a normal std binary calling it:

```rust
// The library (src/port.rs) is #![no_std]; this example is a normal std binary.
use advanced_11_no_std::port::{PortError, parse_port};

fn main() {
    for input in [" 8080 ", "80", "http", ""] {
        match parse_port(input) {
            Ok(port) => println!("{input:?} -> {port}"),
            Err(e) => println!("{input:?} -> error: {e}"),
        }
    }
    assert_eq!(parse_port("443"), Err(PortError::Reserved(443)));
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s04_use_no_std_lib`

```text
" 8080 " -> 8080
"80" -> error: port 80 is reserved
"http" -> error: port is not a number
"" -> error: empty port
```

**Why the feature is called `std` and not `no_std`.** Cargo unifies features: if two crates in one build depend on yours, it is compiled once with the union of the features they asked for. A feature must therefore only add things. A `std` feature that adds `impl From<PortError> for std::io::Error` is additive: a crate that did not ask for it is unaffected. A `no_std` feature that removes `std` would be subtractive: one embedded dependency switching it on would remove API from under every other crate in the build. Many crates also put `std` in `default = ["std"]`, and embedded users write `default-features = false` in their dependency.

The other common spelling is `#![cfg_attr(not(feature = "std"), no_std)]`. It works, but the crate then has the std prelude in one configuration and the core prelude in the other, so code that accidentally uses `Vec` or `format!` without an import compiles in the std build and breaks only in the no_std one. With `#![no_std]` plus an explicit `extern crate std;`, both builds see the same prelude.

**Quiz:** The crate is `#![no_std]` and links `std` with `extern crate std;`, as this lesson's crate does when the `std` feature is on. Then you write `println!`:

```rust
#![no_std]
extern crate std;

pub fn log(msg: &str) {
    println!("{msg}");
}
```

- **A.** It compiles, because `std` is now linked.
- **B.** It fails: `println!` is not in scope; write `std::println!` or `use std::println;`.
- **C.** It compiles, but prints nothing because there is no stdout.

<details>
<summary>Answer</summary>

**B.** It fails: `println!` is not in scope; write `std::println!` or `use std::println;`.

Right. `extern crate std;` adds the crate name, not its prelude and not its macros. (The 2015-era `#[macro_use] extern crate std;` would also work, but explicit paths are clearer.) rustc reports "cannot find macro `println` in this scope" and suggests `use std::println;`.

▶ Must fail to compile: [snippets/s04_println_after_extern_std.rs](snippets/s04_println_after_extern_std.rs)

</details>

**Quiz:** Crate `embedded-app` depends on your library with `default-features = false`. Crate `desktop-tool` in the same workspace depends on it with the default `std` feature. When you build the whole workspace, how is your library compiled?

- **A.** Twice, once with and once without `std`.
- **B.** Once, with `std`, for both crates (features are unified).
- **C.** Once, without `std`, because the more restrictive request wins.

<details>
<summary>Answer</summary>

**B.** Once, with `std`, for both crates (features are unified).

Right. Within one build, Cargo compiles each package once per target with the union of the requested features. That is harmless only because `std` is additive. When `embedded-app` is built on its own for its real target (for example with `cargo build -p embedded-app --target thumbv7em-none-eabihf`), the feature is off. This is also why a workspace build on the host does not prove that your no_std configuration still compiles.

</details>

### Pitfalls

- A dependency must also be no_std in that configuration. Forward the feature: `std = ["dep/std"]`, and depend on it with `default-features = false`.
- Gate whole items (`impl`s, functions, modules), not scattered lines. A `#[cfg(feature = "std")]` on a single statement inside a function is easy to miss and easy to break.

<a id="s5"></a>

## 5. Fixed capacity, no heap

Without `alloc`, collections have a capacity fixed at compile time. Const generics make that capacity a type parameter: `[T; N]` lives inline, on the stack or inside a `static`. The safest way to hold "zero to N values of any `T`" is an array of `Option<T>`:

```rust
// A fixed-size pool: up to N values, no heap, no unsafe.
struct Slots<T, const N: usize> {
    items: [Option<T>; N],
}

impl<T, const N: usize> Slots<T, N> {
    fn new() -> Self {
        // [None; N] would need T: Copy; an inline const block works for any T.
        Slots { items: [const { None }; N] }
    }

    /// Store `value` in the first free slot and return its index,
    /// or give the value back when every slot is taken.
    fn insert(&mut self, value: T) -> Result<usize, T> {
        match self.items.iter().position(|slot| slot.is_none()) {
            Some(i) => {
                self.items[i] = Some(value);
                Ok(i)
            }
            None => Err(value),
        }
    }

    fn remove(&mut self, index: usize) -> Option<T> {
        self.items.get_mut(index)?.take()
    }
}

fn main() {
    let mut tasks: Slots<String, 2> = Slots::new();
    println!("{:?}", tasks.insert("blink led".to_string()));
    println!("{:?}", tasks.insert("read sensor".to_string()));
    println!("{:?}", tasks.insert("send report".to_string())); // full: value comes back
    println!("{:?}", tasks.remove(0));
    println!("{:?}", tasks.insert("send report".to_string())); // reuses slot 0
    println!("{} bytes", std::mem::size_of::<Slots<u32, 4>>());
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s05_slots`

```text
Ok(0)
Ok(1)
Err("send report")
Some("blink led")
Ok(0)
32 bytes
```

`Slots<u32, 4>` is 32 bytes because `Option<u32>` is 8 (a tag plus the value), and there is no heap pointer anywhere. (`Option<T>` costs nothing extra only when `T` has a niche, such as a reference or `NonZeroU32`.)

The array is built with `[const { None }; N]`. The plain repeat expression `[None; N]` copies one value N times, so it requires `Option<T>: Copy`, which a generic `T` does not promise:

```rust
pub struct Slots<T, const N: usize> {
    items: [Option<T>; N],
}

impl<T, const N: usize> Slots<T, N> {
    pub fn new() -> Self {
        Slots { items: [None; N] }
    }

    pub fn capacity(&self) -> usize {
        self.items.len()
    }
}
```

▶ Must fail with E0277: [snippets/s05_array_repeat_needs_copy.rs](snippets/s05_array_repeat_needs_copy.rs)

```text
error[E0277]: the trait bound `T: Copy` is not satisfied
 --> s05_array_repeat_needs_copy.rs:9:25
  |
9 |         Slots { items: [None; N] }
  |                         ^^^^ the trait `Copy` is not implemented for `T`
  |
  = note: required for `Option<T>` to implement `Copy`
...
help: create an inline `const` block
  |
9 |         Slots { items: [const { None }; N] }
  |                         +++++++      +
```

An `Option<T>` array cannot hand out a `&[T]`, because the values are not contiguous `T`s. There are two ways to get a real slice: store `[T; N]` and require `T: Copy + Default` so unused slots hold a default value (exercise 2), or store `[MaybeUninit<T>; N]` and track which slots are initialised with `unsafe` code. The second is what the `arrayvec` and `heapless` crates do; you built one in [Unsafe Rust and FFI, exercise 3](../09-unsafe-ffi/README.md#exercises).

### Formatting without allocation

`format!` builds a `String`, which needs `alloc`. `write!` only needs something that implements `core::fmt::Write`, which has one required method, `write_str`. Implement it for a byte buffer and you can format anything into a fixed array:

```rust
// core::fmt::Write into a borrowed byte buffer: write! works, no heap involved.
use core::fmt::{self, Write};

struct SliceWriter<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl<'a> SliceWriter<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        SliceWriter { buf, len: 0 }
    }

    fn as_str(&self) -> &str {
        // Only whole &str chunks are copied in, so the bytes are valid UTF-8.
        core::str::from_utf8(&self.buf[..self.len]).unwrap()
    }
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        if end > self.buf.len() {
            return Err(fmt::Error); // all or nothing for each chunk
        }
        self.buf[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn main() {
    let mut storage = [0u8; 32];
    let mut w = SliceWriter::new(&mut storage);
    let (sensor, celsius) = ("t1", 21.5);
    write!(w, "{sensor}: {celsius:.1}C").unwrap();
    println!("{} ({} bytes)", w.as_str(), w.len);

    let mut tiny = [0u8; 4];
    let mut w = SliceWriter::new(&mut tiny);
    println!("{:?}", write!(w, "{sensor}: {celsius:.1}C"));
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s05_slice_writer`

```text
t1: 21.5C (9 bytes)
Err(Error)
```

`write_str` copies a chunk only if all of it fits. That keeps the buffer valid UTF-8, because only whole `&str` chunks are ever copied in. A version that copied as many bytes as fit could cut a multi-byte character in half, and `from_utf8` would then fail. When a chunk does not fit, `write!` stops at the first `Err` and returns `Err(fmt::Error)`; `fmt::Error` carries no detail, so the buffer type must remember the reason if you need one.

**Quiz:** With the `SliceWriter` above and a buffer of 8 bytes, what does this print?

```rust
fn main() {
    let mut storage = [0u8; 8];
    let mut w = SliceWriter { buf: &mut storage, len: 0 };
    let n = 1234;
    let result = write!(w, "temp={n}C");
    let text = core::str::from_utf8(&w.buf[..w.len]).unwrap();
    println!("{result:?} {text:?}");
}
```

- **A.** `Ok(()) "temp=123"`: the output is truncated to fit.
- **B.** `Err(Error) ""`: nothing is written when the whole message does not fit.
- **C.** `Err(Error) "temp="`: the pieces that fit stay, the first one that does not stops the write.

<details>
<summary>Answer</summary>

**C.** `Err(Error) "temp="`: the pieces that fit stay, the first one that does not stops the write.

Right. `write!` calls `write_str` once per piece: `"temp="` (5 bytes, fits), then the formatted `n` (`"1234"`, 4 bytes, would need 9), at which point `write_str` returns `Err` and formatting stops. The `"C"` is never attempted. A buffer type that wants all-or-nothing for the whole message must save `len` before `write!` and restore it on error.

```text
Err(Error) "temp="
```

▶ Run: `cargo run -p advanced-11-no-std --example quiz_s05_partial_write`

</details>

**Quiz:** How many times does `write!(w, "temp={}C", 1234)` call `w.write_str`?

- **A.** 3: `"temp="`, `"1234"` and `"C"`.
- **B.** 1: `"temp=1234C"`.
- **C.** 4: one call per character of the number.

<details>
<summary>Answer</summary>

**B.** 1: `"temp=1234C"`.

Right, on this compiler. rustc folds literal arguments into the format string at compile time, so `"temp={}C"` with the literal `1234` becomes the constant `"temp=1234C"`. With a variable (`write!(w, "temp={n}C")`) you get the three calls of the previous quiz. The lesson: never rely on how `write!` splits its output into `write_str` calls. Exercise 3's tests use variables for exactly that reason.

▶ Run: `cargo run -p advanced-11-no-std --example s05_write_str_calls` prints both cases:

```text
write_str("temp=")
write_str("1234")
write_str("C")
--
write_str("temp=1234C")
```

</details>

### Pitfalls

- A large `[T; N]` is a large stack frame. On a microcontroller with a few kilobytes of stack, put big buffers in a `static` (with a `Mutex`-like wrapper or `static mut` accessed through `&raw mut`), not in a local.
- `heapless::String<N>` and `heapless::Vec<T, N>` are the well-tested versions of these types; write your own to learn, depend on the crate in production.

<a id="s6"></a>

## 6. Errors in no_std

Errors in no_std code look like errors anywhere else: an enum with `Debug`, `Display` (from `core::fmt`) and `core::error::Error`. Before Rust 1.81 the `Error` trait existed only in `std`, so no_std crates either skipped it or implemented it behind their `std` feature. Since 1.81 it lives in `core`, and `std::error::Error` is the same trait re-exported. This is the library's error type:

```rust
/// Why a port number was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// The input was empty or only whitespace.
    Empty,
    /// The input is not a number from 0 to 65535.
    NotANumber(ParseIntError),
    /// Ports below 1024 are reserved.
    Reserved(u16),
}

impl core::error::Error for PortError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            PortError::NotANumber(e) => Some(e),
            _ => None,
        }
    }
}
```

▶ This is [src/port.rs](src/port.rs), which also has the `core::fmt::Display` impl (`"empty port"`, `"port is not a number"`, `"port {n} is reserved"`) between the two items shown.

`ParseIntError` implements `core::error::Error` too, so `source` can return it. Without `alloc` there is no `Box<dyn Error>`, which is fine: a small enum is the idiomatic error type for embedded code anyway, since it has a fixed size, needs no heap and can often be `Copy`. The supertraits are enforced as usual:

```rust
#![no_std]

#[derive(Debug)]
pub enum SensorError {
    Timeout,
    OutOfRange(i16),
}

impl core::error::Error for SensorError {}
```

▶ Must fail with E0277: [snippets/s06_error_needs_display.rs](snippets/s06_error_needs_display.rs)

```text
error[E0277]: `SensorError` doesn't implement `Display`
  --> s06_error_needs_display.rs:11:29
   |
11 | impl core::error::Error for SensorError {}
   |                             ^^^^^^^^^^^ unsatisfied trait bound
```

With `alloc`, boxed errors work in no_std code as well. `Box<dyn core::error::Error>`, and the `From<E: Error>` and `From<&str>` impls that let `?` box an error, are all defined in `alloc`:

```rust
// With alloc, a no_std crate can box errors too: Box<dyn core::error::Error>
// and the From impl that ? uses both live in alloc. std is linked only for println!.
#![no_std]
extern crate alloc;
extern crate std;
use std::println;

use alloc::boxed::Box;
use core::error::Error;

fn parse_pair(s: &str) -> Result<(u8, u8), Box<dyn Error + Send + Sync>> {
    let (a, b) = s.split_once(',').ok_or("missing comma")?; // &str -> Box<dyn Error>
    Ok((a.trim().parse()?, b.trim().parse()?)) // ParseIntError -> Box<dyn Error>
}

fn main() {
    println!("{:?}", parse_pair("3, 4"));
    println!("{}", parse_pair("3 4").unwrap_err());
    println!("{}", parse_pair("3, 400").unwrap_err());
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s06_boxed_error_in_no_std`

```text
Ok((3, 4))
missing comma
number too large to fit in target type
```

**Quiz:** A std application uses the library's `parse_port`, which returns `Result<u16, PortError>`, and `PortError` implements only `core::error::Error`. Does `?` convert it into `Box<dyn std::error::Error>`?

```rust
fn connect(input: &str) -> Result<u16, Box<dyn Error>> {
    let port = parse_port(input)?; // PortError -> Box<dyn std::error::Error>
    Ok(port)
}
```

- **A.** Yes: `std::error::Error` and `core::error::Error` are the same trait.
- **B.** No: E0277, the library must also implement `std::error::Error` behind its `std` feature.
- **C.** Only after mapping it: `.map_err(|e| Box::new(e) as Box<dyn Error>)?`.

<details>
<summary>Answer</summary>

**A.** Yes: `std::error::Error` and `core::error::Error` are the same trait.

Right. There is only one trait, defined in `core`; `std::error::Error` is a re-export. The application can box the error, print it and walk its `source` chain without the library knowing that `std` exists. (Implementing `std::error::Error` separately behind a feature would now be an error: it is the same trait, so it would be a second impl.)

The example also prints a source chain: `parse_port("99999")` fails with `port is not a number`, caused by `number too large to fit in target type`.

▶ Run: `cargo run -p advanced-11-no-std --example s06_core_error`

</details>

<a id="s7"></a>

## 7. Panics and the global allocator

`std` quietly provides two things every Rust program needs: a **panic handler** (the function that runs when `panic!` fires: print the message, unwind or abort) and, through `alloc`, a **global allocator** (the system's `malloc`). A no_std *binary* has to provide whatever it uses. A no_std *library* provides neither; the final binary decides.

### The panic handler

A no_std binary without one does not build:

```rust
#![no_std]

fn main() {}
```

▶ Must fail to compile: [snippets/s07_no_panic_handler.rs](snippets/s07_no_panic_handler.rs)

```text
error: `#[panic_handler]` function required, but not found

error: unwinding panics are not supported without std
  |
  = help: using nightly cargo, use -Zbuild-std with panic="abort" to avoid unwinding
  = note: since the core library is usually precompiled with panic="unwind", rebuilding your crate with panic="abort" may not be enough to fix the problem
```

The second error is about the panic strategy: unwinding needs runtime support that lives in `std`, so no_std binaries build with `panic = "abort"`. A minimal freestanding program looks like this. There is no `fn main` either (the C runtime that would call it is part of the std world), so `#![no_main]` and an entry point that the target's startup code or linker script names:

<!-- not checked: a bare-metal binary needs a no_std target and a linker script; built by hand on x86_64 Linux with -C panic=abort and -nostartfiles -->
```rust
#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {}
}
```

```toml
# Cargo.toml of the binary
[profile.dev]
panic = "abort"

[profile.release]
panic = "abort"
```

The handler receives a `&PanicInfo` with the message and location; on real hardware you would log it over a serial port, reset the chip or halt for the debugger. Crates such as `panic-halt` and `panic-probe` provide ready-made handlers. On Cortex-M, the `cortex-m-rt` crate provides the entry point and you write `#[entry] fn main() -> !` instead of `_start`.

There can be only one panic handler in the whole program. A std program already has `std`'s:

```rust
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

fn main() {}
```

▶ Must fail with E0152: [snippets/s07_duplicate_panic_handler.rs](snippets/s07_duplicate_panic_handler.rs)

```text
error[E0152]: found duplicate lang item `panic_impl`
```

The note under it says "the lang item is first defined in crate `std`".

That is why a library must never define `#[panic_handler]`: a std user would hit this error, and two embedded users with different preferences could not both use it.

### The global allocator

Everything in `alloc` allocates through one global allocator, an implementation of `core::alloc::GlobalAlloc` (re-exported as `std::alloc::GlobalAlloc`) registered with `#[global_allocator]`:

- `unsafe fn alloc(&self, layout: Layout) -> *mut u8` returns memory for `layout` (a size and a power-of-two alignment), or null on failure.
- `unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout)` gives back a block, with the same layout it was allocated with.
- `alloc_zeroed` and `realloc` have default implementations built on those two; override them when you can do better.

The trait is `unsafe` to implement because callers trust the returned pointer completely: it must be null or point to `layout.size()` bytes aligned to `layout.align()` that nobody else uses. `alloc` signals failure by returning null; `Vec` and friends then call the allocation error handler, which panics in no_std binaries (the default since Rust 1.68). In a std program, `std::alloc::System` is the operating system's allocator; a no_std program picks a crate such as `embedded-alloc` or writes one (exercise 5).

`#[global_allocator]` works in std programs too, which makes it a good measuring tool. This allocator counts calls and forwards them to `System` (the [smart pointers deep dive](../05-smart-pointers/README.md) uses a logging one to show when a `Box` is freed):

```rust
// A global allocator that counts calls and forwards them to the system allocator.
// The counts are deterministic here because nothing else runs or prints
// between the two loads (println! allocates its stdout buffer on first use).
use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static REALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every method forwards to System, which upholds the GlobalAlloc contract;
// counting has no effect on the memory handed out.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REALLOCS.fetch_add(1, Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// A fixed buffer that implements fmt::Write, as in section 5.
struct StackBuf {
    bytes: [u8; 32],
    len: usize,
}

impl Write for StackBuf {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        let dest = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        dest.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Run `f` and return how many alloc and realloc calls it made.
fn count<R>(f: impl FnOnce() -> R) -> (usize, usize) {
    let (a, r) = (ALLOCS.load(Relaxed), REALLOCS.load(Relaxed));
    let result = f();
    let counts = (ALLOCS.load(Relaxed) - a, REALLOCS.load(Relaxed) - r);
    drop(result);
    counts
}

fn main() {
    println!("Vec::new:          {:?}", count(Vec::<u64>::new));
    println!("with_capacity(4):  {:?}", count(|| Vec::<u64>::with_capacity(4)));
    println!("Box::new(5u8):     {:?}", count(|| Box::new(5u8)));
    let port = 8080;
    println!("format!:           {:?}", count(|| format!("port {port}")));
    println!(
        "write! to [u8; 32]: {:?}",
        count(|| {
            let mut buf = StackBuf { bytes: [0; 32], len: 0 };
            write!(buf, "port {port}").unwrap();
            buf.len
        })
    );
}
```

▶ Run: `cargo run -p advanced-11-no-std --example s07_counting_allocator`

```text
Vec::new:          (0, 0)
with_capacity(4):  (1, 0)
Box::new(5u8):     (1, 0)
format!:           (1, 0)
write! to [u8; 32]: (0, 0)
```

`Vec::new` allocates nothing until the first push, `format!` allocates its `String` once (it reserves an estimate based on the literal text, which is enough here), and formatting into a fixed buffer allocates nothing. These numbers are deterministic in this program because the counters are read with nothing else running in between; `println!` itself allocates a buffer for stdout on first use, so it is kept out of the measured closures.

**Quiz:** With the same counting allocator, how many `alloc` and `realloc` calls does it take to push 100 `u32`s into an empty `Vec`?

- **A.** 100 allocs: one per push.
- **B.** 1 alloc and 5 reallocs, ending at capacity 128.
- **C.** 1 alloc and 99 reallocs: the vector grows by one each time.

<details>
<summary>Answer</summary>

**B.** 1 alloc and 5 reallocs, ending at capacity 128.

Right. On this toolchain the first push allocates room for 4 elements (the minimum capacity for a `u32`), and every time the vector is full its capacity doubles: 4, 8, 16, 32, 64, 128. Doubling makes `push` amortised O(1). The exact growth policy is an implementation detail of `Vec`, not a guarantee; use `Vec::with_capacity` when you know the size, especially when allocation is expensive or must happen up front.

```text
1 alloc, 5 realloc, capacity 128
```

▶ Run: `cargo run -p advanced-11-no-std --example quiz_s07_push_growth`

</details>

**Quiz:** You write a no_std driver crate for a sensor and want panics to blink an LED. Where does `#[panic_handler]` go?

- **A.** In the driver crate, so every user gets the LED behaviour.
- **B.** In the final binary (the firmware), never in a library.
- **C.** In both: the binary's handler overrides the library's.

<details>
<summary>Answer</summary>

**B.** In the final binary (the firmware), never in a library.

Right. A program has exactly one panic handler, and a second definition is error E0152, whether it collides with `std`'s or with another crate's. The same rule applies to `#[global_allocator]`: only one per program, chosen by the binary. A driver that wants to signal errors returns them.

▶ Must fail with E0152: [snippets/s07_duplicate_panic_handler.rs](snippets/s07_duplicate_panic_handler.rs)

</details>

<a id="s8"></a>

## 8. Embedded targets and testing on the host

A target triple such as `thumbv7em-none-eabihf` (Cortex-M4F and M7F microcontrollers) has `none` where the operating system would be. Rustup ships `core` and `alloc` prebuilt for it, but no `std`, which makes it the definitive test of a no_std crate:

```sh
# Once per machine: the precompiled core and alloc for the target.
rustup target add thumbv7em-none-eabihf

# Build a library for it. Any accidental use of std, in your crate or in a
# dependency, fails here even if the host build is fine.
cargo build -p advanced-11-no-std --target thumbv7em-none-eabihf

# Your crate in its embedded configuration, if `std` is a default feature.
cargo build -p my-driver --target thumbv7em-none-eabihf --no-default-features

# Firmware binaries usually pin the target in .cargo/config.toml:
#   [build]
#   target = "thumbv7em-none-eabihf"
```

These commands are not run by this repository's checker. Other common targets: `thumbv6m-none-eabi` (Cortex-M0, no atomic compare-and-swap), `riscv32imac-unknown-none-elf`, `wasm32-unknown-unknown` (it has a `std`, but with no OS underneath, much of it returns errors or panics at run time, so many Wasm libraries are no_std too).

You cannot run `cargo test` for a bare-metal target: the test harness needs `std`, and there is no OS to run it on. Test on the host instead. A `#![no_std]` library is still an ordinary crate there:

- **Integration tests** in `tests/` are separate crates that link `std`; they call your library like any user would. This lesson's [tests/exercises.rs](tests/exercises.rs) works this way.
- **Unit tests** compile your crate with the test harness, which links `std` anyway. Inside the test module, `extern crate std;` lets you name it:

```rust
#[cfg(test)]
mod tests {
    extern crate std; // the test harness links std anyway; this lets the tests name it
    use super::*;
    use std::string::ToString;

    #[test]
    fn accepts_high_ports() {
        assert_eq!(parse_port(" 8080 "), Ok(8080));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(parse_port(""), Err(PortError::Empty));
        assert_eq!(parse_port("80"), Err(PortError::Reserved(80)));
        assert_eq!(
            parse_port("http").unwrap_err().to_string(),
            "port is not a number"
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn converts_to_io_error() {
        let e: std::io::Error = PortError::Reserved(80).into();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
        assert_eq!(e.to_string(), "port 80 is reserved");
    }
}
```

▶ This is the test module at the end of [src/port.rs](src/port.rs); `cargo test -p advanced-11-no-std --lib` runs the first two tests, and `cargo test -p advanced-11-no-std --lib --features std` all three.

Some crates write `#![cfg_attr(not(test), no_std)]` so unit tests get the std prelude. It saves the `extern crate std;` line, at the cost of the test build no longer checking the no_std prelude. Code that touches hardware is tested by putting the logic behind a trait (an `embedded-hal` trait, or your own) and passing a fake implementation in host tests; the real implementation is exercised on the device with tools such as `probe-rs`.

**Quiz:** Your `#![no_std]` library builds and passes its tests on x86_64 Linux. Does that prove it builds for `thumbv7em-none-eabihf`?

- **A.** Yes: `#![no_std]` guarantees that nothing in the build uses `std`.
- **B.** No: `#![no_std]` covers only your crate; a dependency (or a feature that unification turned on) can still use `std`, and some APIs such as 64-bit atomics or `Arc` depend on the target.
- **C.** No: core itself is different on every target, so all no_std code must be rewritten per target.

<details>
<summary>Answer</summary>

**B.** No: `#![no_std]` covers only your crate; a dependency (or a feature that unification turned on) can still use `std`, and some APIs such as 64-bit atomics or `Arc` depend on the target.

Right. On the host, `std` exists, so a dependency that links it builds without complaint. Only a build for a target that has no `std` catches it, which is why no_std crates add `cargo build --target thumbv7em-none-eabihf --no-default-features` (or similar) to CI. The code itself does not change between targets; the set of available items can.

</details>

<a id="s9"></a>

## Exercises

Ordered from warm-up to hard. Each exercise is a `todo!()` stub in [`src/exercises.rs`](src/exercises.rs), inside a `#![no_std]` crate: you can use `core` and `alloc` (already imported at the top of the file), but not `std`. Try each one before opening the hint, then the solution. Check your work with:

```sh
cargo test -p advanced-11-no-std                       # your code: fails until you replace every todo!()
cargo test -p advanced-11-no-std --features solutions  # the reference solutions in src/solutions.rs
```

The tests in [tests/exercises.rs](tests/exercises.rs) are an ordinary std program, so they compare your results against `std` behaviour such as `u32::to_string`.

### 1. Decimal digits into a byte buffer [Warm-up]

Write `pub fn u32_to_str(n: u32, buf: &mut [u8]) -> Option<&str>`: put the decimal digits of `n` at the start of `buf` and return them as a `&str` that borrows from `buf`, or `None` when `buf` is too short. `u32_to_str(4096, &mut [0; 10])` gives `Some("4096")`, and `u32_to_str(0, &mut [0; 1])` gives `Some("0")`. No `format!`, `write!` or `ToString`: this is the kind of routine that runs where even `core::fmt` is too big.

<details>
<summary>Hint</summary>

Count the digits first (dividing by 10 until the rest is 0, and remember that 0 has one digit), so you know where the number ends. `buf.get_mut(..digits)?` gives the output slice or returns `None`. Then fill it from the right with `b'0' + (n % 10) as u8`. `core::str::from_utf8` turns the ASCII bytes into a `&str` without `unsafe`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn u32_to_str(n: u32, buf: &mut [u8]) -> Option<&str> {
    let mut digits = 1;
    let mut rest = n / 10;
    while rest > 0 {
        digits += 1;
        rest /= 10;
    }
    let out = buf.get_mut(..digits)?;
    let mut n = n;
    for slot in out.iter_mut().rev() {
        *slot = b'0' + (n % 10) as u8;
        n /= 10;
    }
    core::str::from_utf8(out).ok()
}
```

▶ Checked by `cargo test -p advanced-11-no-std --features solutions` ([src/solutions.rs](src/solutions.rs))

The returned `&str` borrows `buf` (lifetime elision ties the output to the only reference parameter), so the caller cannot overwrite the buffer while still holding the string. The tests compare against `n.to_string()` for a range of values, including `0` and `u32::MAX`.

</details>

### 2. A stack vector without unsafe [Easy]

Finish `StackVec<T, const N: usize>`, a vector with a fixed capacity `N` that stores `[T; N]` inline. `new` fills the array with `T::default()`; `push` returns `Err(value)` when the vector is full; `pop` returns the last element; `as_slice` returns the elements as `&[T]`. `len`, `is_empty` and `Default` are written for you. The `T: Copy + Default` bound is the price of staying safe: unused slots must hold some valid `T`.

<details>
<summary>Hint</summary>

`[T::default(); N]` is allowed because `T: Copy`. Keep the invariant "`items[..len]` are the elements": `push` writes `items[len]` and then increments, `pop` decrements and then reads `items[len]` (a copy, since `T: Copy`), and `as_slice` is `&self.items[..self.len]`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub struct StackVec<T, const N: usize> {
    items: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> StackVec<T, N> {
    /// An empty vector with room for `N` elements.
    pub fn new() -> Self {
        Self {
            items: [T::default(); N],
            len: 0,
        }
    }

    /// Number of elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when there are no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Append `value`, or give it back as `Err(value)` when the vector is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.items[self.len] = value;
        self.len += 1;
        Ok(())
    }

    /// Remove and return the last element.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(self.items[self.len])
    }

    /// The elements, in push order.
    pub fn as_slice(&self) -> &[T] {
        &self.items[..self.len]
    }
}

impl<T: Copy + Default, const N: usize> Default for StackVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
```

▶ Checked by `cargo test -p advanced-11-no-std --features solutions` ([src/solutions.rs](src/solutions.rs))

Compare it with the `MaybeUninit` version in [Unsafe Rust and FFI](../09-unsafe-ffi/README.md#exercises): that one accepts any `T` (including `String`) and needs a `Drop` impl and `SAFETY` comments; this one needs neither, but cannot hold types without a cheap default.

</details>

### 3. A fixed-size string for write! [Medium]

Finish `FixedString<const N: usize>` so that `write!` can format into it: implement `core::fmt::Write::write_str` and `as_str`. `write_str` copies a chunk only if all of it fits, otherwise it copies nothing and returns `Err(fmt::Error)`. `as_str` returns the bytes written so far as a `&str`. `new`, `len`, `is_empty`, `clear` and `Default` are given. After `write!(s, "{}-{}", a, b)` with `a = 12`, `b = 34`, `s.as_str()` is `"12-34"`.

<details>
<summary>Hint</summary>

`self.buf.get_mut(self.len..end)` returns `None` when `end` is past the array, and `.ok_or(fmt::Error)?` turns that into the error. Use `checked_add` for `self.len + s.len()` if you want to be thorough. Because only whole `&str` chunks are copied, `core::str::from_utf8(&self.buf[..self.len])` can never fail, so `expect` with a reason is appropriate in `as_str`.

</details>

<details>
<summary>Show solution</summary>

```rust
use core::fmt;

pub struct FixedString<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> FixedString<N> {
    /// An empty string with room for `N` bytes.
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    /// Length in bytes.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when nothing has been written.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Forget the contents.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// The text written so far.
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).expect("only whole &str chunks are copied in")
    }
}

impl<const N: usize> Default for FixedString<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> fmt::Write for FixedString<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len.checked_add(s.len()).ok_or(fmt::Error)?;
        let dest = self.buf.get_mut(self.len..end).ok_or(fmt::Error)?;
        dest.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}
```

▶ Checked by `cargo test -p advanced-11-no-std --features solutions` ([src/solutions.rs](src/solutions.rs))

The tests include a 3-byte string that already holds `"a"` and is asked to take `"é€"` (5 bytes): the chunk is rejected as a whole, so the buffer never holds half a character, and a following `"é"` (2 bytes) still fits exactly.

</details>

### 4. Top words with alloc only [Harder]

Write `pub fn top_words(text: &str, k: usize) -> Vec<(String, usize)>`: split `text` on whitespace, trim ASCII punctuation from both ends of each word, skip words that become empty, and count the words lowercased. Return at most `k` `(word, count)` pairs, sorted by count (highest first), then alphabetically. `top_words("the cat and the hat. The END, and the cat!", 3)` gives `[("the", 4), ("and", 2), ("cat", 2)]`. There is no `HashMap` in no_std code: count in a `BTreeMap`.

<details>
<summary>Hint</summary>

`raw.trim_matches(|c: char| c.is_ascii_punctuation())` trims both ends; `str::to_lowercase` is in `alloc`. `counts.entry(word).or_insert(0)` works on `BTreeMap` exactly like on `HashMap`. Collecting the map gives the pairs in alphabetical order already, and `sort_by_key` (from `alloc`, because it is a stable sort) keeps equal counts in that order, so you only sort by count, highest first: `core::cmp::Reverse(count)` as the key. `truncate(k)` does the rest.

</details>

<details>
<summary>Show solution</summary>

```rust
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub fn top_words(text: &str, k: usize) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| c.is_ascii_punctuation());
        if word.is_empty() {
            continue;
        }
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    // BTreeMap yields the words in alphabetical order, and `sort_by_key` is
    // stable, so words with equal counts stay alphabetical.
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| Reverse(count));
    pairs.truncate(k);
    pairs
}
```

▶ Checked by `cargo test -p advanced-11-no-std --features solutions` ([src/solutions.rs](src/solutions.rs))

With a `HashMap` you would have to sort by `(Reverse(count), word)` because its iteration order is arbitrary; the `BTreeMap` plus stable sort gets the tie-break for free.

</details>

### 5. A bump allocator over a byte array [Hard]

Implement `GlobalAlloc::alloc` for `BumpArena<const N: usize>`, which owns `N` bytes in an `UnsafeCell<[u8; N]>` and an `AtomicUsize` offset of the first free byte. Each call hands out the next free bytes, aligned to `layout.align()`, and returns a null pointer when they do not fit. `dealloc` is already a no-op (a bump allocator frees everything at once, by dropping the arena), and `unsafe impl Sync` is given with its `SAFETY` argument, which your code must make true: several threads may call `alloc` at the same time, and no two may receive overlapping memory. The tests call `alloc` directly; the same type could be registered with `#[global_allocator]` in a no_std binary.

<details>
<summary>Hint</summary>

Align the address, not the offset: the array itself is only 1-aligned. With `base = self.memory.get().cast::<u8>()`, the start offset is `(base.addr() + current).checked_next_multiple_of(align)` minus `base.addr()`. Check `start + size <= N` (with `checked_add`), then claim `current..end` with `compare_exchange_weak(current, end, ...)` in a loop: on failure another thread moved `next`, so retry from the value it returns. Return `base.add(start)`, which keeps the pointer's provenance inside the array.

</details>

<details>
<summary>Show solution</summary>

```rust
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};

pub struct BumpArena<const N: usize> {
    memory: UnsafeCell<[u8; N]>,
    /// Offset of the first free byte in `memory`.
    next: AtomicUsize,
}

// SAFETY: the only state shared between threads is `next`, which is atomic.
// Every successful `alloc` claims a byte range of `memory` with a single
// compare-exchange, so no two callers ever receive overlapping memory.
unsafe impl<const N: usize> Sync for BumpArena<N> {}

impl<const N: usize> BumpArena<N> {
    /// An empty arena of `N` bytes.
    pub const fn new() -> Self {
        Self {
            memory: UnsafeCell::new([0; N]),
            next: AtomicUsize::new(0),
        }
    }

    /// Bytes claimed so far, including alignment padding.
    pub fn used(&self) -> usize {
        self.next.load(Ordering::Relaxed)
    }
}

impl<const N: usize> Default for BumpArena<N> {
    fn default() -> Self {
        Self::new()
    }
}

unsafe impl<const N: usize> GlobalAlloc for BumpArena<N> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let base = self.memory.get().cast::<u8>();
        let mut current = self.next.load(Ordering::Relaxed);
        loop {
            // Align the address, not the offset: the array itself is only 1-aligned.
            let Some(start_addr) = (base.addr() + current).checked_next_multiple_of(layout.align())
            else {
                return ptr::null_mut();
            };
            let start = start_addr - base.addr();
            let end = match start.checked_add(layout.size()) {
                Some(end) if end <= N => end,
                _ => return ptr::null_mut(),
            };
            match self.next.compare_exchange_weak(
                current,
                end,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                // SAFETY: start + size <= N, so the pointer stays inside `memory`,
                // and the compare-exchange gave this caller sole use of start..end.
                Ok(_) => return unsafe { base.add(start) },
                Err(actual) => current = actual,
            }
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // A bump allocator never frees a single block.
    }
}
```

▶ Checked by `cargo test -p advanced-11-no-std --features solutions` ([src/solutions.rs](src/solutions.rs))

The compare-exchange loop is what makes the `Sync` impl sound: computing `start` and `end` from a stale `current` is harmless, because the exchange only succeeds if nobody moved `next` in between. `Relaxed` ordering is enough here: the atomic only partitions the address range and publishes no other data. The concurrent test has 8 threads take 8 blocks each and checks that all 64 addresses are distinct, aligned and at least 8 bytes apart.

</details>

<a id="s10"></a>

## Cheat sheet

| You want | In no_std write | Needs |
|---|---|---|
| Opt out of std | `#![no_std]` in `lib.rs` / `main.rs` | |
| Heap types | `extern crate alloc;` then `use alloc::{vec::Vec, string::String, boxed::Box};` | a global allocator in the final binary |
| `vec!`, `format!` | `use alloc::vec;`, `use alloc::format;` | alloc |
| A map | `alloc::collections::BTreeMap` (or `hashbrown`) | alloc |
| Optional std API | `std = []` feature, `#[cfg(feature = "std")] extern crate std;`, gate whole items | additive features only |
| Print or format | `impl core::fmt::Write` for a buffer, then `write!` | core |
| Fixed capacity | `[Option<T>; N]` with `[const { None }; N]`, or `[T; N]` with `T: Copy + Default`, or `heapless` | core |
| An error type | enum + `core::fmt::Display` + `core::error::Error` (Rust 1.81+) | core |
| Boxed errors | `alloc::boxed::Box<dyn core::error::Error + Send + Sync>` | alloc |
| Float math | `libm::sqrt(x)`; `abs`, `min`, `max`, `clamp` are in core | the `libm` crate |
| Sorting | `sort_unstable` (core), `sort` (alloc) | |
| A binary | `#![no_main]`, `#[panic_handler]`, `panic = "abort"`, an entry point | a no_std target |
| An allocator | `#[global_allocator] static A: MyAlloc = ...;` with `unsafe impl GlobalAlloc` | one per program |
| Prove it builds | `cargo build --target thumbv7em-none-eabihf --no-default-features` | `rustup target add` |
| Test it | host: `tests/` crates, or `extern crate std;` in `#[cfg(test)] mod tests` | |

---

Further reading: [The `core` library](https://doc.rust-lang.org/core/index.html) · [The `alloc` library](https://doc.rust-lang.org/alloc/index.html) · [The Reference: preludes](https://doc.rust-lang.org/reference/names/preludes.html) · [The Reference: the `no_std` attribute](https://doc.rust-lang.org/reference/names/preludes.html#the-no_std-attribute) · [`#[panic_handler]`](https://doc.rust-lang.org/reference/runtime.html#the-panic_handler-attribute) · [`GlobalAlloc`](https://doc.rust-lang.org/core/alloc/trait.GlobalAlloc.html) · [Cargo features: feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification) · [Platform support](https://doc.rust-lang.org/rustc/platform-support.html) · [heapless](https://docs.rs/heapless) · [libm](https://docs.rs/libm)

[Back to the Advanced Rust overview](../README.md) · [Next: Memory layout and performance](../12-performance/README.md)
