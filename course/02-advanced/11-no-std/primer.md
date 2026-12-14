# Primer: no_std, core and alloc

*This primer explains why Rust's standard library is split into layers, how to picture what each layer needs from the machine, and which byte, borrowing, atomic and allocator idioms the exercises rely on. The lesson follows.*

## The big picture

Most languages assume an operating system. Java and Python need a virtual machine, Go ships a runtime with a garbage collector and a scheduler, and JavaScript needs an engine. Rust has no runtime of that kind: a Rust function compiles to plain machine code. That makes it possible to write code for machines with no operating system at all (microcontrollers, kernels, bootloaders) or for environments where the operating system is hidden (WebAssembly in a browser).

The standard library is where the operating system would sneak back in, so Rust splits it by what each part needs:

- **`core`** needs only a CPU. Integers, slices, `str`, `Option`, iterators, formatting traits, atomics.
- **`alloc`** needs a heap: someone has to answer "give me 24 bytes aligned to 8". `Vec`, `String`, `Box`, `BTreeMap`.
- **`std`** needs an operating system: files, threads, clocks, stdout, OS randomness.

`#![no_std]` means "this crate only uses the first one or two". The lesson's first section lists what lives where. This primer is about the shape of the split and what it implies for the code you write.

## Mental model

Think of each layer as asking the platform for one more capability:

```text
            needs from the platform              gives you
          +------------------------------+
 std      | files, threads, clock, stdio |  HashMap, io, fs, thread, println!
          +------------------------------+
 alloc    | a global allocator           |  Box, Vec, String, Rc, Arc, BTreeMap
          +------------------------------+
 core     | a CPU (+ memcpy, memset...)  |  primitives, Option, slices, fmt, atomics
          +------------------------------+
```

Each layer re-exports the one below, so `std::vec::Vec` and `alloc::vec::Vec` are the same type, not two compatible ones. That is why a `#![no_std]` library can hand a `Vec` or a `core::error::Error` to a std application with no conversion at all.

Even `core` is not entirely free-standing: the compiler emits calls to a few memory routines such as `memcpy` and `memset`. On targets without a C library, the `compiler_builtins` crate that ships with the toolchain supplies them, so you rarely notice.

The second picture is about **singletons**. A program needs exactly one of each of these, and with `std` you never see them:

```text
                    std program          no_std binary          no_std library
panic handler       std's                you write one          never defines one
global allocator    System (malloc)      you pick one (if any)  never defines one
entry point         main (via C runtime) #![no_main] + target's  none
```

A library is a guest: it uses whatever the final binary chose. That is why the lesson's section 7 says a library must never define `#[panic_handler]` or `#[global_allocator]`, and why exercise 5 builds an allocator type without registering it.

Finally, `no_std` is a **property of one crate**, not of the build. Each crate in the graph decides for itself, and any dependency can link `std` back in. Only a build for a target that has no `std` proves the whole graph is clean (lesson section 8).

## Why Rust does it this way

C has the same idea under a different name: the C standard distinguishes a *hosted* implementation from a *freestanding* one, which only has to provide a few headers such as `<stdint.h>` and `<stddef.h>`. C++ copies this. Rust makes the split finer and more useful in three ways.

- **The middle layer.** Many embedded and kernel projects have a heap but no operating system. `alloc` lets them use the real `Vec` and `BTreeMap` instead of a parallel set of collections.
- **One set of types.** Because `std` is a facade over `core` and `alloc`, ecosystem crates written for `no_std` work unchanged in std programs. A parser, a codec or a math library can serve both worlds with one API.
- **Opt-out by attribute, not by compiler mode.** You do not need a special compiler or a different language subset; `#![no_std]` changes the prelude and unlinks one crate, and the ordinary name-resolution errors tell you what you used by mistake.

The cost is a little ceremony: `extern crate alloc;`, explicit `use alloc::vec::Vec;`, and features that must be additive (the reason the lesson's crate has a `std` feature rather than a `no_std` one, explained in section 4). Go has no equivalent at all: its runtime always comes along, and bare-metal Go means a separate compiler such as TinyGo.

## Before the exercises

The exercises live in a `#![no_std]` crate, while `tests/exercises.rs` is an ordinary std program. Here is what they use that the lesson does not spell out.

**A `&str` carved out of a `&mut [u8]` (exercise 1).** `u32_to_str(n, buf: &mut [u8]) -> Option<&str>` returns text that borrows from `buf`. A shared reference derived from a mutable borrow keeps that mutable borrow alive, so you cannot read `buf` again while the `&str` exists:

```rust
// The &str is carved out of `buf`, so it keeps `buf` (mutably) borrowed.
fn fill(buf: &mut [u8]) -> &str {
    buf[0] = b'7';
    core::str::from_utf8(&buf[..1]).unwrap()
}

fn main() {
    let mut buf = [0u8; 4];
    let s = fill(&mut buf);
    println!("{}", buf[1]); // reading buf while `s` is alive
    println!("{s}");
}
```

▶ Must fail with E0502: [snippets/p01_str_keeps_buffer_borrowed.rs](snippets/p01_str_keeps_buffer_borrowed.rs)

The tests avoid this by comparing the result first and reading `buf` afterwards, once the `&str` is gone.

**Bytes, ranges and UTF-8 (exercises 1 and 3).** A byte literal `b'0'` is a `u8` (48), and the ASCII digits are consecutive, so `b'0' + d` is the digit `d`. `slice.get_mut(..n)` returns `None` instead of panicking when the range is out of bounds, which turns a size check into a `?`. `core::str::from_utf8` checks bytes and returns a `Result`, so `.ok()` makes it an `Option`:

```rust
let mut buf = [0u8; 3];
println!("{}", buf.get_mut(..4).is_none()); // true: out of range is None, not a panic

let head = buf.get_mut(..2).unwrap();
head[0] = b'0' + 4; // b'0' is the u8 48, and the ASCII digits are consecutive
head[1] = b'2';
println!("{:?}", core::str::from_utf8(head)); // Ok("42")
```

▶ Run: `cargo run -p advanced-11-no-std --example p02_bytes_and_get_mut`

`copy_from_slice` copies one slice into another and panics if the lengths differ, so take a sub-slice of exactly the right length first. In exercise 3, `checked_add` and `get_mut(range).ok_or(fmt::Error)?` make every overflow and bounds case an `Err` instead of a panic.

**Const generics and `Default` (exercises 2 and 3).** `StackVec<T, const N: usize>` carries its capacity in the type. `[T::default(); N]` is a repeat expression, which copies one value `N` times and therefore needs `T: Copy` (lesson section 5 shows the error). `N = 0` is legal: `[T; 0]` holds nothing and every `push` returns `Err(value)`. The `impl Default` that just calls `new()` exists because Clippy's `new_without_default` lint asks for it on any public `new()` without arguments. `FixedString::new` is a `const fn`, which lets you build one in a `static` initializer, the usual home for buffers on a device with a small stack. In the tests, `&[] as &[i32]` gives an empty slice literal a type so it can be compared.

**`write!` is a trait method call (exercise 3).** `write!(w, ...)` expands to `w.write_fmt(format_args!(...))`, and `write_fmt` is a provided method of `core::fmt::Write`. You implement only `write_str`; the formatting machinery splits the output into pieces and calls it once per piece. Like any trait method, it only resolves when the trait is in scope, which is why the tests start with `use std::fmt::Write;`:

```rust
struct Counter {
    bytes: usize,
}

impl core::fmt::Write for Counter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.bytes += s.len();
        Ok(())
    }
}

fn main() {
    let mut c = Counter { bytes: 0 };
    let _ = write!(c, "{}", 12345); // write! calls c.write_fmt(..), a trait method
    println!("{}", c.bytes);
}
```

▶ Must fail with E0599: [snippets/p03_write_needs_trait_in_scope.rs](snippets/p03_write_needs_trait_in_scope.rs)

rustc says "cannot write into `Counter`" and suggests importing `std::fmt::Write`. Inside `src/exercises.rs` the trait is reached as `fmt::Write`, through `use core::fmt;`.

**Strings and sorting in `alloc` (exercise 4).** `split_whitespace` and `trim_matches` with a `char` closure are in `core`; `to_lowercase` returns a new `String`, so it is in `alloc` (it is Unicode-aware, unlike `to_ascii_lowercase`). `core::cmp::Reverse` is a wrapper whose `Ord` is the opposite of its contents, so sorting by `Reverse(count)` puts the highest count first. A **stable** sort keeps equal elements in their existing order, which is what lets an alphabetical `BTreeMap` iteration survive as the tie-break.

**`UnsafeCell` and `Sync` (exercise 5).** `GlobalAlloc::alloc` takes `&self`, yet it must hand out different memory each time. Mutation through a shared reference is only allowed inside an `UnsafeCell`, the primitive under `Cell`, `RefCell` and every lock. `UnsafeCell` is deliberately not `Sync`, so a type containing it cannot be shared across threads or stored in a `static` until someone promises, with `unsafe impl Sync`, that access is coordinated:

```rust
use core::cell::UnsafeCell;

struct Arena {
    memory: UnsafeCell<[u8; 16]>,
}

static ARENA: Arena = Arena { memory: UnsafeCell::new([0; 16]) };

fn main() {
    let first = unsafe { (*ARENA.memory.get())[0] };
    println!("{first}");
}
```

▶ Must fail with E0277: [snippets/p04_unsafecell_not_sync.rs](snippets/p04_unsafecell_not_sync.rs)

The exercise gives you that `unsafe impl Sync` with a `SAFETY` comment; your `alloc` is what makes the comment true.

**The compare-exchange loop (exercise 5).** `compare_exchange_weak(current, new, ..)` stores `new` only if the atomic still holds `current`, and otherwise returns the value it found. Read, compute, try to publish, and retry on failure: whoever wins the exchange owns the range they computed. The `weak` version may also fail spuriously (some CPUs implement it with load-linked/store-conditional), which costs nothing inside a loop. `Relaxed` ordering is enough when the atomic only hands out disjoint ranges and does not publish other data:

```rust
use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Reserve `n` consecutive ids below `limit`, or None if they do not fit.
fn reserve(n: usize, limit: usize) -> Option<usize> {
    let mut current = NEXT_ID.load(Relaxed);
    loop {
        let end = current.checked_add(n).filter(|&end| end <= limit)?;
        match NEXT_ID.compare_exchange_weak(current, end, Relaxed, Relaxed) {
            Ok(_) => return Some(current),     // nobody moved NEXT_ID: the range is ours
            Err(actual) => current = actual, // someone did (or a spurious failure): retry
        }
    }
}

fn main() {
    println!("{:?}", reserve(4, 10)); // Some(0)
    println!("{:?}", reserve(4, 10)); // Some(4)
    println!("{:?}", reserve(4, 10)); // None
    println!("{}", NEXT_ID.load(Relaxed)); // 8
}
```

▶ Run: `cargo run -p advanced-11-no-std --example p05_cas_loop`

`fetch_update` wraps the same loop in a method, if you prefer a closure.

**Layouts and alignment (exercise 5).** A `Layout` is a size plus an alignment, and the alignment must be a power of two. Alignment is a property of the **address**, not of an offset into your buffer: a `[u8; N]` only promises alignment 1, so its first byte can sit at any address. `next_multiple_of` rounds up, and `checked_next_multiple_of` returns `None` instead of overflowing. `ptr.addr()` (Rust 1.84) gives a pointer's address as a `usize` without throwing away its provenance, and `base.add(offset)` makes the final pointer from the array's own pointer, so it stays tied to that allocation:

```rust
use core::alloc::Layout;

fn main() {
    let layout = Layout::new::<u64>();
    println!("{} {}", layout.size(), layout.align()); // 8 8
    println!("{}", Layout::from_size_align(8, 3).is_err()); // true: align must be a power of two

    // Round an address up to the next multiple of the alignment.
    println!("{}", 13usize.next_multiple_of(8)); // 16
    println!("{}", 16usize.next_multiple_of(8)); // 16
    println!("{:?}", (usize::MAX - 2).checked_next_multiple_of(8)); // None: would overflow

    // An array of u8 only promises alignment 1, so its address can be anything.
    let bytes = [0u8; 16];
    let addr = bytes.as_ptr().addr();
    let aligned = addr.next_multiple_of(8);
    println!("{}", aligned - addr < 8); // true: at most 7 bytes of padding
}
```

▶ Run: `cargo run -p advanced-11-no-std --example p06_alignment_math`

**Test idioms.** The concurrency test uses `std::thread::scope`, which lets spawned threads borrow `arena` from the enclosing stack frame because every thread is joined before `scope` returns. `windows(2)` yields overlapping pairs of neighbours, a quick way to check that sorted addresses are at least 8 apart.

## Words to know

- **`core`**: the dependency-free base of the standard library.
- **`alloc`**: heap types, usable once a global allocator exists.
- **`std`**: the operating-system layer; mostly re-exports plus OS-backed APIs.
- **prelude**: the names imported into every module implicitly; `#![no_std]` switches it from `std`'s to `core`'s.
- **facade**: a crate that re-exports items from others; `std` is one over `core` and `alloc`.
- **freestanding**: running without an operating system (C's term for the same idea).
- **target triple**: a name like `thumbv7em-none-eabihf`; `none` in the OS position means no `std`.
- **panic handler**: the one function (`#[panic_handler]`) that runs on `panic!` in a no_std binary.
- **global allocator**: the one `GlobalAlloc` implementation (`#[global_allocator]`) behind every `alloc` type.
- **`Layout`**: the size and power-of-two alignment of a requested block.
- **interior mutability**: changing data through `&T`, built on `UnsafeCell`.
- **compare-exchange (CAS)**: an atomic "store if unchanged" that is the basis of lock-free code.
- **provenance**: which allocation a pointer is allowed to access, beyond its numeric address.

## Common misconceptions

- **"no_std means no heap."** It means no `std`. With `extern crate alloc;` and an allocator you have `Vec`, `String` and `BTreeMap`.
- **"`std::vec::Vec` and `alloc::vec::Vec` need converting."** They are the same type under two paths.
- **"`extern crate std;` gives me `println!` and `Vec` again."** It links the crate, but the prelude stays `core`'s; import what you use (lesson section 4).
- **"My crate is no_std, so the build has no std in it."** Any dependency can link `std`; build for a std-less target to check.
- **"A library should provide a panic handler for convenience."** Only the final binary may; a second one is E0152.
- **"Align the offset into my buffer."** Alignment is about the address; a byte array can start anywhere.
- **"`Relaxed` atomics are unsafe or wrong."** They are always memory-safe; they are wrong only when the atomic is meant to publish other data to another thread.

## Where to go next

- [The Rust Reference: Preludes (and the `no_std` attribute)](https://doc.rust-lang.org/reference/names/preludes.html)
- [The Rustonomicon: Beneath std](https://doc.rust-lang.org/nomicon/beneath-std.html)
- [std::alloc::GlobalAlloc](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
- [std::sync::atomic](https://doc.rust-lang.org/std/sync/atomic/)
- [std::cell::UnsafeCell](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html)
