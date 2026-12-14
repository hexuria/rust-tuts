*Advanced Rust · Deep dive 9 of 12*

# Unsafe Rust and FFI

What `unsafe` really unlocks, what undefined behaviour means for your code, how to wrap raw pointers in sound safe APIs, and how to cross the boundary to C in both directions on edition 2024. Every code block is checked with rustc 1.97 on the 2024 edition by this repository's checker.

## How to use this lesson

This lesson is a Cargo package, `advanced-09-unsafe-ffi`, in this directory:

- `examples/`: every code block that compiles is a runnable example, named after its section (`s05_split_at_mut.rs`). Run one with `cargo run -p advanced-09-unsafe-ffi --example <name>`. Examples whose output is deterministic carry an `// expect-stdout:` block that the checker compares with the real output. Two quiz programs contain undefined behaviour on purpose; the checker only compiles them.
- `snippets/`: every code block that is meant to fail to compile, or to compile with a specific warning, is a standalone file whose header names the error or warning rustc must report. Try one with `rustc --edition 2024 snippets/<name>.rs`.
- `c/`: the C side of sections 6 and 7 (`geom.c`, the C caller of the counter library) and `run.sh`, which builds and runs both demos with a C compiler: `sh course/02-advanced/09-unsafe-ffi/c/run.sh`. The checker does not need a C compiler: `examples/s06_geom_rust_standin.rs` runs the section 6 program against Rust versions of the C functions, and `examples/s07_counter_ffi.rs` calls the exported functions from a Rust `main`.
- `src/exercises.rs`: the four exercises from Section 8, with `todo!()` bodies. Run `cargo test -p advanced-09-unsafe-ffi` to check your work. Reference solutions are in `src/solutions.rs` (`cargo test -p advanced-09-unsafe-ffi --features solutions`).
- `cargo xtask check course/02-advanced/09-unsafe-ffi` (from the repo root) validates all of the above except `c/run.sh`.

Each code block below is followed by a ▶ line that names the file backing it (for a quiz, that line is inside the answer). Lint messages from Clippy quoted in the text were checked by hand with the pinned toolchain's Clippy; the checker itself only runs rustc on snippets.

**Sections:** [1 · What unsafe means](#s1) · [2 · Raw pointers](#s2) · [3 · Undefined behaviour](#s3) · [4 · Edition 2024](#s4) · [5 · Safe abstractions](#s5) · [6 · Calling C](#s6) · [7 · Exposing Rust to C](#s7) · [8 · Exercises](#s8) · [9 · Cheat sheet](#s9)

<a id="s1"></a>

## What unsafe means, and what it does not

`unsafe` does not switch Rust into a different language. It unlocks a short, fixed list of extra operations, and in exchange you, not the compiler, promise that their preconditions hold. Everything else about the program is checked exactly as before.

### The unsafe operations

- Dereference a raw pointer (`*const T` or `*mut T`).
- Call an `unsafe fn`, which includes most foreign functions and many intrinsics.
- Read or write a `static mut` (or an extern static).
- Implement an `unsafe trait` (written `unsafe impl`).
- Read a field of a `union`.

Edition 2024 also requires the keyword in two declarative places: on `extern` blocks and on a handful of attributes such as `no_mangle`. Section 4 covers those. Here are the five operations in one program:

```rust
// The five unsafe superpowers, each in one place.
static mut COUNTER: u32 = 0;

unsafe fn add_raw(p: *const i32, q: *const i32) -> i32 {
    // SAFETY: the caller promises p and q are valid for reads.
    unsafe { *p + *q }
}

unsafe trait Zeroable {}
// SAFETY: an all-zero bit pattern is a valid u64.
unsafe impl Zeroable for u64 {}

#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

fn main() {
    let (a, b) = (2, 3);
    let pa = &raw const a; // creating a raw pointer is safe
    let pb = &b as *const i32;

    // 1. dereference a raw pointer, 2. call an unsafe fn
    // SAFETY: pa and pb point to live locals.
    let sum = unsafe { add_raw(pa, pb) };

    // 3. access a mutable static
    // SAFETY: single-threaded program, no references to COUNTER exist.
    unsafe { COUNTER += 1 };
    let c = unsafe { COUNTER };

    // 5. read a union field
    let u = IntOrFloat { f: 1.0 };
    // SAFETY: every bit pattern is a valid u32.
    let bits = unsafe { u.i };

    println!("{sum} {c} {bits:#x}");
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s01_five_superpowers`

It prints `5 1 0x3f800000`. Notice that creating `pa` and `pb` needed no `unsafe`: only reading through them did.

### Two directions of the keyword

The keyword appears in two roles, and keeping them apart is most of the mental model:

- **Declaring an obligation:** `unsafe fn` and `unsafe trait` say "there is a contract the compiler cannot check; whoever calls this (or implements it) must uphold it". Document the contract in a `# Safety` section.
- **Discharging an obligation:** an `unsafe { }` block or an `unsafe impl` says "I checked the contract and it holds here". Explain why in a `// SAFETY:` comment directly above it.

When you forget the block, rustc reports E0133 and names the exact operation. These are the main lines rustc 1.97 prints for each kind:

```text
error[E0133]: call to unsafe function `danger` is unsafe and requires unsafe block
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
error[E0133]: use of mutable static is unsafe and requires unsafe block
error[E0133]: access to union field is unsafe and requires unsafe block
```

▶ Must fail with E0133 (all four of them): [snippets/s01_e0133_each_operation.rs](snippets/s01_e0133_each_operation.rs)

Two lints help keep the convention honest. Clippy's `missing_safety_doc` is on by default and fires with "unsafe function's docs are missing a `# Safety` section". Its `undocumented_unsafe_blocks` lint is opt in (`#![warn(clippy::undocumented_unsafe_blocks)]`) and reports "unsafe block missing a safety comment". At the other extreme, `#![forbid(unsafe_code)]` rejects any block with "usage of an `unsafe` block" ([snippets/s01_forbid_unsafe_code.rs](snippets/s01_forbid_unsafe_code.rs)), which is a cheap guarantee for crates that should never need it.

**Quiz:** This program calls an `unsafe fn` from `main` without a block. What happens?

```rust
unsafe fn danger() -> i32 { 7 }

fn main() {
    let x = danger();
    println!("{x}");
}
```

- **A.** It compiles and prints `7`, because the body of `danger` does nothing unsafe.
- **B.** It fails with `` error[E0133]: call to unsafe function `danger` is unsafe and requires unsafe block ``.
- **C.** It compiles with a warning, because `unsafe fn` is only advisory.

<details>
<summary>Answer</summary>

**B.** It fails with `` error[E0133]: call to unsafe function `danger` is unsafe and requires unsafe block ``.

Right. Calling an `unsafe fn` is itself the unsafe operation, whatever its body does. The `unsafe` on the declaration is a contract, and the caller has to acknowledge it with a block (ideally with a `// SAFETY:` comment saying why the contract holds).

▶ Must fail with E0133: [snippets/s01_quiz_call_unsafe_fn.rs](snippets/s01_quiz_call_unsafe_fn.rs)

</details>

**Quiz:** Does an `unsafe` block let you take two `&mut` borrows of the same vector?

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    unsafe {
        let a = &mut v;
        let b = &mut v;
        a.push(4);
        b.push(5);
    }
}
```

- **A.** No: E0499 "cannot borrow `v` as mutable more than once at a time", plus an `unused_unsafe` warning.
- **B.** Yes: inside `unsafe` the borrow checker is switched off, so it compiles and pushes both values.
- **C.** It compiles, but running it is undefined behaviour.

<details>
<summary>Answer</summary>

**A.** No: E0499 "cannot borrow `v` as mutable more than once at a time", plus an `unused_unsafe` warning.

Right. References are checked exactly as usual inside `unsafe`. The block contains no unsafe operation at all, so rustc also warns "unnecessary `unsafe` block". To get aliasing that the borrow checker cannot see, you need raw pointers, and then the aliasing rules become your responsibility.

▶ Must fail with E0499: [snippets/s01_quiz_two_mut_in_unsafe.rs](snippets/s01_quiz_two_mut_in_unsafe.rs) (plus the `unused_unsafe` warning)

</details>

### Pitfalls

- Wide `unsafe` blocks: once a block covers ten lines, neither the reader nor the compiler can tell which operation the promise is about. Keep one obligation per block.
- Believing `unsafe` turns checks off. Types, borrows, and the bounds checks of slice indexing all still run inside the block.
- Judging soundness by today's callers. A safe function is unsound if any safe caller could trigger UB through it, even if none does yet.

<a id="s2"></a>

## Raw pointers

`*const T` and `*mut T` are addresses with a type attached and nothing else: no lifetime, no guarantee of being non-null, aligned, initialised, or unaliased. That is why creating, copying, comparing, and printing them is safe, while dereferencing one is not.

```rust
use std::ptr::{self, NonNull};

fn main() {
    let mut x = 10_i32;

    // Creating raw pointers is safe.
    let p: *mut i32 = &raw mut x;
    let q: *mut i32 = p; // a copy: same address, same permission
    let r: *const i32 = p.cast_const();
    let null: *const i32 = ptr::null();
    let addr = 0x1234usize as *const i32; // safe to create, never safe to deref
    let y = 3_i32;
    let py = &y as *const i32; // the older `as` cast spelling

    assert!(null.is_null());
    assert!(!r.is_null());
    let _ = addr;

    // Dereferencing needs unsafe. Several raw pointers to one place are fine,
    // as long as no & or &mut to x is used while they are in play.
    // SAFETY: p, q, r and py point to live, aligned, initialised locals.
    unsafe {
        *p += 1;
        *q += 1;
        println!("{} {}", *r, *py);
    }

    // Pointer arithmetic: add counts in elements, not bytes.
    let arr = [10_u16, 20, 30, 40];
    let base = arr.as_ptr();
    // SAFETY: base.add(2) stays inside arr.
    let third = unsafe { *base.add(2) };
    println!("{third}");
    // Computing an out-of-bounds address is safe with wrapping_add (never deref it).
    let far = base.wrapping_add(100);
    let _ = far;

    // NonNull: a non-null *mut T, covariant in T, and it gives Option a niche.
    let mut z = 5_u8;
    let nn = NonNull::from(&mut z);
    // SAFETY: nn points to z, live and not otherwise borrowed here.
    unsafe { *nn.as_ptr() = 6 };
    println!("{z}");
    assert!(NonNull::new(ptr::null_mut::<u8>()).is_none());
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s02_raw_pointer_basics`

This prints `12 3`, then `30`, then `6`. A few details are worth slowing down for:

- `&raw const place` and `&raw mut place` create a raw pointer directly, without first creating a reference. The `as` cast spelling (`&y as *const i32`) works too, but it creates a reference first.
- `add(n)` counts in elements of `T`, not bytes, and is an `unsafe fn`: the result must stay inside the same allocation (one past the end is allowed). `wrapping_add` is safe because it only computes an address you must not dereference out of bounds.
- Raw pointers have no borrow rules, but the references you create from them do. A simple rule that keeps you out of trouble: derive every raw pointer you interleave from one source, and do not create a fresh `&` or `&mut` to the same place while you still use them.
- `*const T` is covariant in `T` and `*mut T` is invariant, exactly as `&T` and `&mut T` (see the [lifetimes deep dive](../01-lifetimes/README.md)). A function returning `*mut &'a str` from a `*mut &'static str` is rejected with "lifetime may not live long enough" ([snippets/s02_mut_ptr_invariant.rs](snippets/s02_mut_ptr_invariant.rs)); the same function with `*const` compiles.
- Raw pointers are neither `Send` nor `Sync`, so any struct holding one loses both auto traits (section 5).

`NonNull<T>` is a `*mut T` that is never null. It is covariant (so the standard collections use it with `PhantomData` for ownership), and the null value becomes a niche that `Option` can use.

**Quiz:** On a 64-bit target, what does this print?

```rust
use std::ptr::NonNull;

fn main() {
    println!(
        "{} {} {}",
        size_of::<*mut u8>(),
        size_of::<Option<*mut u8>>(),
        size_of::<Option<NonNull<u8>>>()
    );
}
```

- **A.** `8 8 8`
- **B.** `8 16 16`
- **C.** `8 16 8`

<details>
<summary>Answer</summary>

**C.** `8 16 8`

Right. A plain raw pointer may legitimately be null, so `Option<*mut u8>` needs a separate tag and grows to 16 bytes. `NonNull` excludes null, so `None` is stored as the null address and `Option<NonNull<u8>>` stays at 8, just like `Option<&u8>` and `Option<Box<u8>>`.

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s02_quiz_nonnull_niche`

</details>

The `&raw` syntax exists because some places must never have a reference taken. A field of a packed struct may be misaligned, and a misaligned reference is undefined behaviour even if it is never read:

```rust
#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 0xABCD };
    let p = &raw const h.len; // fine: no reference is created
    // SAFETY: p is valid for reads; read_unaligned does not need alignment.
    let len = unsafe { p.read_unaligned() };
    println!("{} {len:#x}", h.tag);
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s02_packed_read_unaligned`

That prints `1 0xabcd`. `read_unaligned` is the correct way to load through a pointer that may be misaligned.

**Quiz:** Same struct, but now taking a normal reference to the field. What happens?

```rust
#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 0xABCD };
    let r = &h.len;
    println!("{} {r}", h.tag);
}
```

- **A.** `error[E0793]: reference to field of packed struct is unaligned`
- **B.** It compiles and prints `1 43981`.
- **C.** It compiles with a warning, since the read happens through `println!`.

<details>
<summary>Answer</summary>

**A.** `error[E0793]: reference to field of packed struct is unaligned`

Right. Creating a misaligned reference is itself UB, so rustc makes it a hard error. Its help text suggests copying the field into a local, or using `&raw const` with `read_unaligned`.

▶ Must fail with E0793: [snippets/s02_quiz_packed_reference.rs](snippets/s02_quiz_packed_reference.rs)

</details>

### Pitfalls

- `p.add(n)` that lands more than one past the end of the allocation is UB even without a dereference. Use `wrapping_add` when you only need the address.
- `&mut *p` produces a reference with an unbounded lifetime. Tie it to an input lifetime in the function signature, or it can outlive the memory.
- Writing through a `*mut T` that was cast from a `&T` is UB, unless the data sits inside an `UnsafeCell`.
- Unaligned access: `*p` requires alignment even for raw pointers. Use `read_unaligned`/`write_unaligned` for packed or byte-buffer data.

<a id="s3"></a>

## Undefined behaviour

Undefined behaviour (UB) does not mean "crashes" or "gives a random value". It means the program has no meaning at all. The compiler optimises on the assumption that UB never happens, so a single UB operation can corrupt reasoning about code that runs before it, after it, or in a different function.

### The main entries in the list

The Reference keeps the authoritative list. The entries you will meet in practice:

- **Data races:** two threads access the same location, at least one writes, and they are not synchronised.
- **Bad memory access:** loading or storing through a dangling, null, or misaligned pointer.
- **Breaking the aliasing rules:** mutating through or reading around a live `&mut T`, or mutating memory a live `&T` points to (outside `UnsafeCell`).
- **Producing an invalid value**, even without using it: a `bool` other than 0 or 1, a `char` that is not a Unicode scalar value, a null or dangling reference or `Box`, an enum with an invalid discriminant, or an uninitialised integer, float, or pointer.
- **Calling a function with the wrong ABI**, or unwinding out of a function whose ABI does not allow it.
- **Mutating immutable data**, such as a non-`mut` static or bytes reached through a shared reference.

Because references carry these guarantees, the compiler can, for example, assume a `&mut i32` argument does not alias any other argument and keep its value in a register across calls. Your unsafe code is what makes those assumptions true.

**Quiz:** What does this program print?

```rust
fn main() {
    let byte: u8 = 2;
    let b: bool = unsafe { std::mem::transmute(byte) };
    if b { println!("true") } else { println!("false") }
}
```

- **A.** `true`, since any nonzero byte counts as true.
- **B.** Nothing can be said: producing a `bool` with value 2 is undefined behaviour, so the program has no meaning.
- **C.** `false`, because the comparison checks for exactly 1.

<details>
<summary>Answer</summary>

**B.** Nothing can be said: producing a `bool` with value 2 is undefined behaviour, so the program has no meaning.

Right. A `bool` must be 0 or 1. The transmute creates an invalid value, and that alone is UB, before any `if` runs. Any output, or none, would be consistent with the language. Use a safe conversion such as `match byte { 0 => false, 1 => true, _ => ... }`.

▶ Build only: `cargo build -p advanced-09-unsafe-ffi --example s03_quiz_invalid_bool` (the checker only builds it, because running UB proves nothing)

</details>

### Uninitialised memory: use MaybeUninit

`MaybeUninit<T>` has the same size as `T` but makes no promise that its bytes are valid. You write into it through raw pointers or `MaybeUninit::write`, and call `assume_init` only once every byte is initialised.

```rust
use std::mem::MaybeUninit;

fn fill(out: &mut MaybeUninit<[u32; 4]>) {
    // Write through a raw pointer; never create &mut [u32; 4] to uninit memory.
    let p = out.as_mut_ptr().cast::<u32>();
    for i in 0..4 {
        // SAFETY: p.add(i) is in bounds of the array; write does not read the old value.
        unsafe { p.add(i).write(i as u32 * 10) };
    }
}

fn main() {
    let mut buf = MaybeUninit::<[u32; 4]>::uninit();
    fill(&mut buf);
    // SAFETY: fill initialised every element.
    let arr = unsafe { buf.assume_init() };
    println!("{arr:?}");

    // Element-wise: an array of MaybeUninit needs no unsafe to create.
    let mut parts = [const { MaybeUninit::<String>::uninit() }; 3];
    for (i, slot) in parts.iter_mut().enumerate() {
        slot.write(format!("s{i}"));
    }
    // SAFETY: all three slots were written above.
    let strings: [String; 3] = parts.map(|m| unsafe { m.assume_init() });
    println!("{strings:?}");

    println!("{} {}", size_of::<MaybeUninit<u64>>(), size_of::<u64>());

    // Safe conversions instead of transmute where they exist.
    let f = 1.0_f32;
    assert_eq!(f.to_bits(), 0x3f80_0000);
    assert_eq!(u32::from_ne_bytes(7_u32.to_ne_bytes()), 7);
    let b: u8 = 2;
    let ok = match b { 0 => Some(false), 1 => Some(true), _ => None };
    assert_eq!(ok, None);
    assert_eq!(0x0102_0304_u32.to_be_bytes(), [1, 2, 3, 4]);
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s03_maybeuninit`

It prints `[0, 10, 20, 30]`, then `["s0", "s1", "s2"]`, then `8 8`. Two details: `[const { MaybeUninit::uninit() }; N]` builds an array of uninitialised slots without any `unsafe`, and `fill` writes through a raw pointer instead of creating a `&mut [u32; 4]` to memory that is not yet valid.

The old `mem::uninitialized` is deprecated ("use of deprecated function `std::mem::uninitialized`: use `mem::MaybeUninit` instead", [snippets/s03_deprecated_uninitialized.rs](snippets/s03_deprecated_uninitialized.rs)). rustc's `invalid_value` lint also catches the obvious misuses at compile time:

```text
warning: the type `&i32` does not permit zero-initialization
warning: the type `u8` does not permit being left uninitialized
```

The first comes from `mem::zeroed::<&i32>()`, the second from `MaybeUninit::uninit().assume_init()` for a `u8`. For the zeroed reference, the standard library also inserts a runtime check, and the process aborts with "attempted to zero-initialize type `&i32`, which is invalid". Do not rely on such checks: most UB has none.

▶ Compiles with a warning: [snippets/s03_invalid_value_zeroed.rs](snippets/s03_invalid_value_zeroed.rs) and [snippets/s03_invalid_value_uninit.rs](snippets/s03_invalid_value_uninit.rs)

▶ Run (aborts on purpose): `cargo run -p advanced-09-unsafe-ffi --example s03_zeroed_reference_aborts`

### transmute

`mem::transmute::<A, B>` reinterprets the bits of an `A` as a `B`. The compiler checks only one thing, that the sizes match. Everything else is your obligation: the bits must be a valid `B`, pointers and references must stay aligned and point to valid data, and lifetimes you change by transmuting are not checked at all.

**Quiz:** What happens when you transmute a `u32` into a `u64`?

```rust
fn main() {
    let x: u32 = 1;
    let y: u64 = unsafe { std::mem::transmute(x) };
    println!("{y}");
}
```

- **A.** It prints `1`, zero-extending the value.
- **B.** It compiles, but reading the upper four bytes is undefined behaviour.
- **C.** `error[E0512]: cannot transmute between types of different sizes, or dependently-sized types`

<details>
<summary>Answer</summary>

**C.** `error[E0512]: cannot transmute between types of different sizes, or dependently-sized types`

Right. The size check is the one guarantee `transmute` gives, and it happens at compile time: the notes say the source is 32 bits and the target 64 bits. For widening, use `u64::from(x)` or `x as u64`.

▶ Must fail with E0512: [snippets/s03_quiz_transmute_sizes.rs](snippets/s03_quiz_transmute_sizes.rs)

</details>

rustc 1.97 also warns when a transmute duplicates a safe standard method. Transmuting an `f32` to a `u32` produces "unnecessary transmute" from the `unnecessary_transmutes` lint, with a suggestion to call `f32::to_bits` instead ([snippets/s03_unnecessary_transmute.rs](snippets/s03_unnecessary_transmute.rs)). Reach for `to_bits`, `from_ne_bytes`, `pointer::cast`, and `as` casts before `transmute`.

> Miri, an interpreter for Rust's intermediate representation, detects many kinds of UB (invalid values, out-of-bounds and dangling accesses, many aliasing violations, data races) while your tests run. It cannot prove absence of UB, but running unsafe-heavy test suites under it is standard practice. It needs a nightly toolchain (`rustup +nightly component add miri`, then `cargo +nightly miri test`); this repository's checker does not run it.

### Pitfalls

- "It works in debug" proves nothing. UB can change behaviour with the optimisation level, the compiler version, or unrelated edits.
- Calling `assume_init` on partly initialised data, or creating `&mut T` to uninitialised memory. Write through `MaybeUninit::write` or `ptr::write` until the value is complete.
- `mem::zeroed` is only valid for types where all-zero bytes are a valid value: never for references, `Box`, `NonNull`, function pointers, or most enums.
- Transmuting between `repr(Rust)` types such as `Vec<T>` and `Vec<U>`: their layout is unspecified, so even equal sizes prove nothing.

<a id="s4"></a>

## Edition 2024 changes

Edition 2024 made several implicit promises explicit. Each change follows the same idea: if writing something can cause UB, the `unsafe` keyword should appear at the spot where you write it.

### Unsafe operations inside unsafe fn need their own block

An `unsafe fn` used to be one big implicit unsafe block. Now its signature only restricts callers, and its body is checked like safe code. The `unsafe_op_in_unsafe_fn` lint is warn-by-default in 2024:

```rust
/// # Safety
/// `p` must be non-null, aligned and valid for reads.
unsafe fn read_it(p: *const i32) -> i32 {
    *p
}

fn main() {
    let x = 5;
    // SAFETY: &raw const x is valid for reads.
    println!("{}", unsafe { read_it(&raw const x) });
}
```

**Quiz:** On edition 2024, what does rustc do with the bare `*p` in that body?

- **A.** It compiles with `warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block`, from the `unsafe_op_in_unsafe_fn` lint, and prints `5`.
- **B.** It is a hard error, so the program does not compile.
- **C.** It compiles silently: the body of an `unsafe fn` is still an unsafe context.

<details>
<summary>Answer</summary>

**A.** It compiles with `warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block`, from the `unsafe_op_in_unsafe_fn` lint, and prints `5`.

Right. It is a warning, not an error, and it carries the E0133 code. The note explains the new model: "an unsafe function restricts its caller, but its body is safe by default". The lint is part of the `rust_2024_compatibility` group.

▶ Compiles with a warning: [snippets/s04_unsafe_op_in_unsafe_fn.rs](snippets/s04_unsafe_op_in_unsafe_fn.rs) (it also runs and prints `5`: `rustc --edition 2024 snippets/s04_unsafe_op_in_unsafe_fn.rs && ./s04_unsafe_op_in_unsafe_fn`)

</details>

The fix is an inner block with its own justification:

```rust
/// # Safety
/// `p` must be non-null, aligned and valid for reads.
unsafe fn read_it(p: *const i32) -> i32 {
    // SAFETY: the caller upholds this function's contract.
    unsafe { *p }
}

fn main() {
    let x = 5;
    // SAFETY: &raw const x is valid for reads.
    println!("{}", unsafe { read_it(&raw const x) });
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s04_inner_unsafe_block`

### unsafe extern blocks, with safe and unsafe items

Declaring a foreign function is itself a promise: the signature you write must match the real symbol, or every call is UB. So in 2024 the block must be spelled `unsafe extern`. In return, each item may be marked `safe fn` (callable without a block) or `unsafe fn`; unmarked items stay unsafe.

```rust
use std::ffi::{c_char, c_double, c_int};

unsafe extern "C" {
    // `safe fn`: we promise sqrt is sound for every possible f64 (NaN in, NaN out).
    pub safe fn sqrt(x: c_double) -> c_double;
    // abs(INT_MIN) is undefined behaviour in C, so it must NOT be declared safe.
    pub unsafe fn abs(x: c_int) -> c_int;
    fn strlen(s: *const c_char) -> usize; // no qualifier: unsafe
}

fn main() {
    let r = sqrt(2.0); // no unsafe block needed
    let s = c"hello";
    // SAFETY: -7 is not INT_MIN; s is a valid NUL-terminated string.
    let (a, len) = unsafe { (abs(-7), strlen(s.as_ptr())) };
    println!("{r:.4} {a} {len}");
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s04_unsafe_extern_safe_items`

This prints `1.4142 7 5`. `safe fn` is a promise that the function is sound for every possible argument, so it fits `sqrt` (any `f64` in, a value or NaN out). It does not fit `abs`, because `abs(INT_MIN)` is undefined behaviour in C. Declaring it `safe fn abs(x: c_int) -> c_int` still compiles, but it is unsound: safe code could pass `i32::MIN`.

**Quiz:** On edition 2024, what happens with a plain `extern "C"` block?

```rust
extern "C" {
    fn abs(x: i32) -> i32;
}

fn main() {
    println!("{}", unsafe { abs(-3) });
}
```

- **A.** It compiles: the `unsafe` around the call is enough.
- **B.** A warning from a migration lint, but the program runs and prints `3`.
- **C.** An error: "extern blocks must be unsafe".

<details>
<summary>Answer</summary>

**C.** An error: "extern blocks must be unsafe".

Right. In 2024 the plain spelling is a hard error. `unsafe extern "C"` is also accepted on edition 2021, and there it is required as soon as an item uses `safe` or `unsafe` ("items in `extern` blocks without an `unsafe` qualifier cannot have safety qualifiers").

▶ Must fail to compile: [snippets/s04_quiz_plain_extern_block.rs](snippets/s04_quiz_plain_extern_block.rs) ("extern blocks must be unsafe")

</details>

### Unsafe attributes

`no_mangle`, `export_name`, and `link_section` can cause UB without any unsafe operation, for example by defining a symbol whose name collides with one that the C library or another crate already defines. In 2024 these must be wrapped as `#[unsafe(...)]`. The bare form fails with "unsafe attribute used without unsafe" and a help line suggesting `#[unsafe(no_mangle)]`.

```rust
#[unsafe(no_mangle)]
pub extern "C" fn answer() -> i32 { 42 }

#[unsafe(export_name = "rust_double")]
pub extern "C" fn double(x: i32) -> i32 { x * 2 }

fn main() { println!("{} {}", answer(), double(4)); }
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s04_unsafe_attributes`

▶ Must fail to compile: [snippets/s04_bare_no_mangle.rs](snippets/s04_bare_no_mangle.rs) (the bare `#[no_mangle]`: "unsafe attribute used without unsafe")

It prints `42 8`.

### References to static mut are denied

A `&` or `&mut` to a `static mut` is almost impossible to use soundly: any other access while it lives is UB. Method calls create such references implicitly.

**Quiz:** On edition 2024, what does rustc say about this program?

```rust
static mut LOG: Vec<&str> = Vec::new();

fn main() {
    unsafe {
        LOG.push("start");
        println!("{}", LOG.len());
    }
}
```

- **A.** Two errors, "creating a mutable reference to mutable static" and "creating a shared reference to mutable static", from the deny-by-default `static_mut_refs` lint.
- **B.** It compiles: everything is inside an `unsafe` block.
- **C.** Two warnings, then it prints `1`.

<details>
<summary>Answer</summary>

**A.** Two errors, "creating a mutable reference to mutable static" and "creating a shared reference to mutable static", from the deny-by-default `static_mut_refs` lint.

Right. `LOG.push(..)` takes `&mut LOG` and `LOG.len()` takes `&LOG`, and in 2024 `static_mut_refs` is deny-by-default. On edition 2021 the same lint only warns and the program prints `1`.

▶ Must fail to compile: [snippets/s04_quiz_static_mut_refs.rs](snippets/s04_quiz_static_mut_refs.rs) (two `static_mut_refs` errors)

</details>

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static mut RAW: u32 = 0;
static HITS: AtomicU32 = AtomicU32::new(0);
static LOG: Mutex<Vec<&str>> = Mutex::new(Vec::new());

fn main() {
    // Raw pointer access to a static mut: no reference is created.
    let p = &raw mut RAW;
    // SAFETY: single-threaded, and no reference to RAW exists anywhere.
    unsafe { *p += 1 };
    // SAFETY: as above.
    let v = unsafe { *p };

    // Usually better: no unsafe at all.
    HITS.fetch_add(1, Ordering::Relaxed);
    LOG.lock().unwrap().push("start");
    println!("{v} {} {}", HITS.load(Ordering::Relaxed), LOG.lock().unwrap().len());
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s04_static_mut_raw_pointer`

This prints `1 1 1`. Note that `&raw mut RAW` itself needs no `unsafe`: only the reads and writes through it do. Most of the time the right answer is to avoid `static mut` entirely and use atomics, `Mutex`, or `OnceLock`.

### std::env::set\_var and remove\_var are unsafe

On many platforms the C library's environment functions are not safe to call while another thread reads the environment, and Rust cannot know what C code in your process is doing. So in 2024 both functions require a block ("call to unsafe function `set_var` is unsafe and requires unsafe block", and the same for `remove_var`). Edition 2021 code still compiles without one.

```rust
fn main() {
    // SAFETY: no other threads exist yet, so nothing reads the environment concurrently.
    unsafe { std::env::set_var("MODE", "fast") };
    println!("{}", std::env::var("MODE").unwrap());
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s04_set_var_unsafe`

▶ Must fail with E0133: [snippets/s04_set_var_without_unsafe.rs](snippets/s04_set_var_without_unsafe.rs) (the same calls without a block)

### Pitfalls

- Wrapping a whole `unsafe fn` body in one block silences the lint but throws away its value. Give each operation its own block and reason.
- `safe fn` on any foreign function that takes a pointer, or that has any input it cannot handle, is unsound.
- `&raw const` or `&raw mut` on a `static mut` is safe to create, but reads through it still race if another thread writes. Prefer atomics.
- Calling `set_var` in a test harness or after spawning threads: the `SAFETY` comment must be true for the whole process, including C libraries.

<a id="s5"></a>

## Building safe abstractions

The point of `unsafe` is to build safe APIs on top of it. An abstraction is **sound** when no safe code, however strange, can use it to cause undefined behaviour. The classic first example is `split_at_mut`. The obvious safe version does not compile:

```rust
fn split_at_mut(v: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = v.len();
    assert!(mid <= len);
    (&mut v[..mid], &mut v[mid..])
}

fn main() {
    let mut a = [1, 2, 3, 4];
    let (l, r) = split_at_mut(&mut a, 2);
    l[0] = 9;
    r[0] = 8;
}
```

▶ Must fail with E0499: [snippets/s05_split_at_mut_safe_attempt.rs](snippets/s05_split_at_mut_safe_attempt.rs)

```text
error[E0499]: cannot borrow `*v` as mutable more than once at a time
```

The borrow checker cannot see that `..mid` and `mid..` never overlap. We can, so we prove it ourselves and build the two slices from a raw pointer:

```rust
use std::slice;

pub fn split_at_mut<T>(v: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = v.len();
    let ptr = v.as_mut_ptr();
    assert!(mid <= len, "mid out of bounds");
    // SAFETY:
    // - ptr comes from a valid &mut [T] of length len, so [0, len) is valid.
    // - mid <= len, so [0, mid) and [mid, len) are in bounds and do not overlap.
    // - the two slices borrow from `v` (same lifetime), so nobody else can
    //   touch the elements while they live.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut a = [1, 2, 3, 4, 5];
    let (l, r) = split_at_mut(&mut a, 2);
    l[0] = 10;
    r[0] = 30;
    println!("{a:?}");
    let (e, all) = split_at_mut(&mut a, 0);
    assert!(e.is_empty() && all.len() == 5);
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s05_split_at_mut`

It prints `[10, 2, 30, 4, 5]`. The `assert!` is not decoration: it is what makes the function sound. Without it, a safe caller could pass `mid > len` and get slices reaching past the allocation. The signature matters too: both returned slices borrow from `v`, so the borrow checker guarantees nothing else touches the elements while they live.

### The invariant boundary: unsafe plus privacy

Most unsafe code depends on an invariant that ordinary code maintains. In the buffer below, `as_slice` and `drop` are only correct if `len` counts exactly the initialised slots. That makes `len` part of the safety story, and privacy is what protects it:

```rust
use std::mem::MaybeUninit;

/// A stack buffer of up to N values.
/// Invariant: slots [0, len) are initialised, slots [len, N) are not.
pub struct FixedBuf<T, const N: usize> {
    data: [MaybeUninit<T>; N],
    len: usize, // private: outside code cannot break the invariant
}

impl<T, const N: usize> FixedBuf<T, N> {
    pub fn new() -> Self {
        Self { data: [const { MaybeUninit::uninit() }; N], len: 0 }
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.data[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: the first len slots are initialised (type invariant), and
        // MaybeUninit<T> has the same layout as T.
        unsafe { std::slice::from_raw_parts(self.data.as_ptr().cast::<T>(), self.len) }
    }
}

impl<T, const N: usize> Drop for FixedBuf<T, N> {
    fn drop(&mut self) {
        for slot in &mut self.data[..self.len] {
            // SAFETY: slots below len are initialised and dropped exactly once here.
            unsafe { slot.assume_init_drop() };
        }
    }
}

fn main() {
    let mut b: FixedBuf<String, 2> = FixedBuf::new();
    b.push("a".into()).unwrap();
    b.push("b".into()).unwrap();
    assert_eq!(b.push("c".into()), Err("c".to_string()));
    println!("{:?}", b.as_slice());
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s05_fixed_buf_invariant`

It prints `["a", "b"]`. The consequence is uncomfortable but important: the unsafe blocks are correct only if every line in the module that touches `len` is correct, including entirely safe lines like `self.len += 1`. The unit of audit is the module (the privacy boundary), not the `unsafe` block.

### Send and Sync for pointer wrappers

Because raw pointers are neither `Send` nor `Sync`, a struct holding one loses both auto traits (the [concurrency deep dive](../06-concurrency/README.md) covers the traits themselves):

**Quiz:** What happens when you move this handle into a thread?

```rust
struct Handle {
    ptr: *mut u8,
}

fn main() {
    let h = Handle { ptr: std::ptr::null_mut() };
    std::thread::spawn(move || {
        let h = h;
        println!("{:?}", h.ptr);
    });
}
```

- **A.** It compiles: a null pointer cannot cause a data race.
- **B.** It compiles, but panics at runtime when the thread starts.
- **C.** `` error[E0277]: `*mut u8` cannot be sent between threads safely ``, with a note that it appears within the type `Handle`.

<details>
<summary>Answer</summary>

**C.** `` error[E0277]: `*mut u8` cannot be sent between threads safely ``, with a note that it appears within the type `Handle`.

Right. The compiler cannot know what the pointer means, so it assumes the worst. If your type really does own or share its pointee safely, you say so with `unsafe impl Send` (and `Sync`), and that impl is the promise.

▶ Must fail with E0277: [snippets/s05_quiz_handle_not_send.rs](snippets/s05_quiz_handle_not_send.rs)

</details>

```rust
use std::ptr::NonNull;

/// Owns a heap-allocated u64 through a raw pointer.
pub struct OwnedCounter {
    ptr: NonNull<u64>,
}

impl OwnedCounter {
    pub fn new() -> Self {
        let b = Box::new(0u64);
        Self { ptr: NonNull::from(Box::leak(b)) }
    }
    pub fn bump(&mut self) -> u64 {
        // SAFETY: we own the allocation uniquely; &mut self gives exclusive access.
        unsafe {
            *self.ptr.as_ptr() += 1;
            *self.ptr.as_ptr()
        }
    }
}

impl Drop for OwnedCounter {
    fn drop(&mut self) {
        // SAFETY: ptr came from Box::leak and is freed exactly once.
        drop(unsafe { Box::from_raw(self.ptr.as_ptr()) });
    }
}

// SAFETY: OwnedCounter uniquely owns its u64 (like Box<u64>), and u64 is Send,
// so moving the owner to another thread moves the only access path with it.
unsafe impl Send for OwnedCounter {}
// SAFETY: &OwnedCounter exposes no way to read or write the u64, so sharing is fine.
unsafe impl Sync for OwnedCounter {}

fn main() {
    let mut c = OwnedCounter::new();
    c.bump();
    let n = std::thread::spawn(move || c.bump()).join().unwrap();
    println!("{n}");
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s05_owned_counter_send_sync`

It prints `2`. Read the two `SAFETY` comments as the actual proof obligations: `Send` because the struct is the only path to the `u64` (it behaves like a `Box<u64>`), and `Sync` because `&OwnedCounter` gives no access to the pointee at all. If you later added a `fn peek(&self) -> u64`, the `Sync` impl would still be fine because `u64` is `Sync`; a method that mutated through `&self` would make it unsound.

### unsafe trait versus unsafe fn

Use an `unsafe fn` when the *caller* must uphold something. Use an `unsafe trait` when *implementors* must, because other (possibly safe) code relies on every impl being correct. `Send`, `Sync`, and `GlobalAlloc` are unsafe traits for this reason.

```rust
/// # Safety
/// Implementors must be valid when every byte is zero.
pub unsafe trait Zeroable: Sized {
    fn zeroed() -> Self {
        // SAFETY: the trait's contract says all-zero bytes are a valid Self.
        unsafe { std::mem::zeroed() }
    }
}

// SAFETY: 0 is a valid u32.
unsafe impl Zeroable for u32 {}
// SAFETY: [0.0, 0.0] is a valid [f32; 2].
unsafe impl Zeroable for [f32; 2] {}

fn main() {
    let a = u32::zeroed();
    let b = <[f32; 2]>::zeroed();
    println!("{a} {b:?}");
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s05_unsafe_trait_zeroable`

It prints `0 [0.0, 0.0]`. The default method can call `mem::zeroed` soundly because the trait's contract makes every implementor promise that zero bytes are valid.

**Quiz:** What if an implementation forgets the `unsafe` keyword?

```rust
unsafe trait Zeroable {}
impl Zeroable for u32 {}
fn main() {}
```

- **A.** It compiles: `unsafe` on the trait is only documentation.
- **B.** `` error[E0200]: the trait `Zeroable` requires an `unsafe impl` declaration ``
- **C.** It compiles with a warning suggesting `unsafe impl`.

<details>
<summary>Answer</summary>

**B.** `` error[E0200]: the trait `Zeroable` requires an `unsafe impl` declaration ``

Right. Implementing an unsafe trait is itself the unsafe operation, so the impl must say `unsafe impl`, ideally with a `// SAFETY:` comment explaining why this type meets the contract.

▶ Must fail with E0200: [snippets/s05_quiz_missing_unsafe_impl.rs](snippets/s05_quiz_missing_unsafe_impl.rs)

</details>

### Pitfalls

- Making `len` public (or adding a safe `set_len`) makes `FixedBuf` unsound without touching a single unsafe line.
- `unsafe impl Send` on a type that holds an `Rc`, or a pointer into thread-local or non-thread-safe C state.
- Panic safety: if user code (a `Clone`, a closure, a `Drop`) can panic halfway through your unsafe sequence, the invariant must still hold at that point, or the destructor will drop garbage.
- Trusting safe traits for soundness: unsafe code must stay sound even if a caller's `Ord`, `Hash`, or `ExactSizeIterator::len` is wrong. Only an `unsafe trait` can be trusted.

<a id="s6"></a>

## Calling C from Rust

A foreign function is declared in an `unsafe extern "C"` block using the C type aliases from `std::ffi` (`c_int`, `c_char`, `c_double`, `c_void`, and friends). On Linux, where this course is checked, the standard library already links the C library, so `strlen`, `strdup`, and `free` resolve with no extra flags.

```rust
use std::ffi::{CStr, CString, c_char, c_void};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn strdup(s: *const c_char) -> *mut c_char; // returns malloc'd memory
    fn free(p: *mut c_void);
}

fn main() {
    // A C string literal is a &'static CStr with a trailing NUL added.
    let lit: &'static CStr = c"hi there";
    println!("{} {}", lit.to_bytes().len(), lit.to_bytes_with_nul().len());

    // Owned C string built at runtime.
    let owned = CString::new("from Rust").unwrap();
    // SAFETY: owned is NUL-terminated and outlives the call.
    let n = unsafe { strlen(owned.as_ptr()) };
    println!("{n}");

    // Interior NUL bytes are rejected.
    let bad = CString::new("a\0b");
    println!("{}", bad.is_err());

    // C allocates, so C must free.
    // SAFETY: lit is a valid C string; strdup returns a fresh malloc'd copy or null.
    let copy = unsafe { strdup(lit.as_ptr()) };
    assert!(!copy.is_null());
    // SAFETY: copy is a valid NUL-terminated string until we free it.
    let text = unsafe { CStr::from_ptr(copy) }.to_string_lossy().into_owned();
    // SAFETY: copy came from malloc (via strdup) and is freed once, after its last use.
    unsafe { free(copy.cast()) };
    println!("{text}");
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s06_c_strings_libc`

This prints `8 9`, `9`, `true`, and `hi there`. The string types map like this:

- `c"..."` is a C string literal of type `&'static CStr`, with the trailing NUL added for you (8 bytes of text, 9 with the NUL).
- `&CStr` is a borrowed C string, like `&str`. `CStr::from_ptr` wraps a pointer you received; the lifetime it returns is unbounded, so keep it short.
- `CString` is an owned C string, like `String`. `CString::new` returns an error if the input contains an interior NUL byte.
- Ownership crosses the boundary explicitly. Memory C allocated (here by `strdup`) must go back to C's `free`; memory Rust allocated (`CString::into_raw`) must come back with `CString::from_raw`. Never mix allocators.

**Quiz:** What does rustc do with this program?

```rust
use std::ffi::{CString, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let p = CString::new("temp").unwrap().as_ptr();
    let n = unsafe { strlen(p) };
    println!("{n}");
}
```

- **A.** It compiles with the `dangling_pointers_from_temporaries` warning ("this creates a dangling pointer because temporary `CString` is dropped at end of statement"), and running it would be UB.
- **B.** It fails to compile with a borrow checker error, since `p` outlives the `CString`.
- **C.** It compiles cleanly and prints `4`.

<details>
<summary>Answer</summary>

**A.** It compiles with the `dangling_pointers_from_temporaries` warning ("this creates a dangling pointer because temporary `CString` is dropped at end of statement"), and running it would be UB.

Right. `as_ptr` returns a raw pointer, which the borrow checker does not track, so this is not an error. The temporary `CString` is freed at the end of the `let` statement, and `strlen` then reads freed memory. Bind the `CString` to a variable first.

▶ Compiles with a warning: [snippets/s06_quiz_dangling_temporary.rs](snippets/s06_quiz_dangling_temporary.rs) (the checker only compiles it: running it reads freed memory)

</details>

**Quiz:** What happens with a C string literal containing `\0`?

```rust
fn main() {
    let s = c"a\0b";
    let _ = s;
}
```

- **A.** It compiles to a `&CStr` holding just `"a"`, since C stops at the first NUL.
- **B.** It compiles, then panics at runtime.
- **C.** A compile error: "null characters in C string literals are not supported".

<details>
<summary>Answer</summary>

**C.** A compile error: "null characters in C string literals are not supported".

Right. A `CStr` must not contain interior NULs, and for literals the compiler can check that at compile time. For runtime data, `CString::new` returns an `Err` instead.

▶ Must fail to compile: [snippets/s06_quiz_nul_in_c_literal.rs](snippets/s06_quiz_nul_in_c_literal.rs)

</details>

### Linking your own C code

Here is a small C file with a struct passed by value and a function that takes a callback plus an opaque `void *user` pointer, the standard C way to pass closure state:

```c
#include <stddef.h>
#include <stdint.h>

typedef struct { double x; double y; } Point;

double point_dist2(Point a, Point b) {
    double dx = a.x - b.x, dy = a.y - b.y;
    return dx * dx + dy * dy;
}

typedef int32_t (*visit_fn)(int32_t value, void *user);

/* Calls f on each element until it returns nonzero. Returns how many calls returned 0. */
size_t for_each_i32(const int32_t *data, size_t len, visit_fn f, void *user) {
    size_t ok = 0;
    for (size_t i = 0; i < len; i++) {
        if (f(data[i], user) != 0) break;
        ok++;
    }
    return ok;
}
```

<!-- not checked: needs libgeom.a built from c/geom.c; c/run.sh builds and runs it, and examples/s06_geom_rust_standin.rs is the checked version -->
```rust
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

#[link(name = "geom", kind = "static")]
unsafe extern "C" {
    safe fn point_dist2(a: Point, b: Point) -> f64;
    fn for_each_i32(data: *const i32, len: usize, f: VisitFn, user: *mut c_void) -> usize;
}

struct Totals {
    sum: i64,
    limit: i64,
}

extern "C" fn add_until(value: i32, user: *mut c_void) -> i32 {
    // SAFETY: `user` is the &mut Totals we passed below, alive for the whole call.
    let t = unsafe { &mut *user.cast::<Totals>() };
    if t.sum + value as i64 > t.limit {
        return 1; // stop
    }
    t.sum += value as i64;
    0
}

fn main() {
    let d = point_dist2(Point { x: 0.0, y: 0.0 }, Point { x: 3.0, y: 4.0 });
    println!("{d}");

    let data = [5, 10, 20, 40];
    let mut totals = Totals { sum: 0, limit: 30 };
    // SAFETY: data is valid for len reads; add_until matches the C signature;
    // the user pointer is a live &mut Totals that nothing else touches during the call.
    let visited = unsafe {
        for_each_i32(data.as_ptr(), data.len(), add_until, (&raw mut totals).cast())
    };
    println!("{visited} {}", totals.sum);
}
```

▶ With a C compiler: `sh course/02-advanced/09-unsafe-ffi/c/run.sh` (this file is [c/s6_link.rs](c/s6_link.rs)). Without one: `cargo run -p advanced-09-unsafe-ffi --example s06_geom_rust_standin`, the same program with the two C functions written in Rust behind the same `unsafe extern "C"` declarations (minus `#[link]`).

The Rust side is [c/s6_link.rs](c/s6_link.rs) and the C side [c/geom.c](c/geom.c). Build the C side as a static library and point rustc at it (`c/run.sh` runs these steps in a temporary directory):

```text
cc -c -O2 geom.c -o geom.o
ar rcs libgeom.a geom.o
rustc --edition 2024 -L . s6_link.rs
./s6_link
```

It prints `25` and then `2 15`: the callback accepted 5 and 10, then asked C to stop before 20 would push the total past 30. The `#[link]` attribute names the library; passing `-l static=geom` on the command line works too. `#[repr(C)]` gives `Point` the C layout, and `add_until` is an `extern "C" fn`, so its pointer matches C's `visit_fn`. Inside the callback, the cast from `*mut c_void` back to `&mut Totals` is only sound because we know exactly what we passed in.

Writing declarations by hand is fine for a few functions. For a real C header, generate them with bindgen, and still review the result: it cannot know which functions are safe for every input.

rustc helps with types that have no C equivalent. Passing a `&str` through an extern block warns "`extern` block uses type `str`, which is not FFI-safe" (`improper_ctypes`), and returning a `String` from an `extern "C" fn` warns "`extern` fn uses type `String`, which is not FFI-safe" (`improper_ctypes_definitions`). Both warnings come from [snippets/s06_improper_ctypes.rs](snippets/s06_improper_ctypes.rs).

### Pitfalls

- A declaration that does not match the C definition (say `u32` for `size_t`) is UB, and neither the compiler nor the linker checks it.
- Using `i8` for `char`: `c_char` is signed on some targets and unsigned on others. Always use `c_char`.
- `CStr::from_ptr` on a pointer that may be null, or that is not NUL-terminated.
- Freeing C memory with Rust's allocator, or Rust memory with `free`.

<a id="s7"></a>

## Exposing Rust to C

Going the other way, you export functions with `#[unsafe(no_mangle)] pub extern "C" fn` (or `pub unsafe extern "C" fn`, see below), describe shared data with `#[repr(C)]`, and hide Rust types behind opaque pointers. Ownership moves with `Box::into_raw` and returns with `Box::from_raw` in a matching free function.

```rust
//! A Rust library exposed to C through an opaque handle.
use std::ffi::{CStr, c_char, c_void};

/// Opaque to C: C only ever sees a pointer to it.
pub struct Counter {
    name: String,
    total: i64,
}

#[repr(C)]
pub struct Stats {
    pub total: i64,
    pub name_len: usize,
}

#[repr(C)]
#[derive(Debug, PartialEq)]
pub enum Status {
    Ok = 0,
    NullArg = 1,
    BadUtf8 = 2,
}

/// Returns an owned handle (null on error); free it with counter_free.
///
/// # Safety
/// `name` must be null or a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_new(name: *const c_char) -> *mut Counter {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller promises name is a valid NUL-terminated string.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(Counter { name: name.to_owned(), total: 0 }))
}

/// # Safety
/// `c` must be null or a live handle from counter_new, not used elsewhere during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_add(c: *mut Counter, by: i64) -> Status {
    // SAFETY: the caller passes null or a live handle from counter_new.
    let Some(c) = (unsafe { c.as_mut() }) else { return Status::NullArg };
    c.total += by;
    Status::Ok
}

/// # Safety
/// `c` must be null or a live handle; `out` must be null or valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_stats(c: *const Counter, out: *mut Stats) -> Status {
    // SAFETY: the caller passes null or a live handle, and null or a writable Stats.
    let (Some(c), false) = (unsafe { c.as_ref() }, out.is_null()) else {
        return Status::NullArg;
    };
    // SAFETY: out is non-null and the caller promises it is valid for writes.
    unsafe { out.write(Stats { total: c.total, name_len: c.name.len() }) };
    Status::Ok
}

/// Calls cb(user, total) once; shows a C callback plus opaque user data.
///
/// # Safety
/// `c` must be null or a live handle, and `user` must be what `cb` expects.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_report(
    c: *const Counter,
    cb: Option<extern "C" fn(user: *mut c_void, total: i64)>,
    user: *mut c_void,
) -> Status {
    // SAFETY: as in counter_stats.
    let (Some(c), Some(cb)) = (unsafe { c.as_ref() }, cb) else { return Status::NullArg };
    cb(user, c.total);
    Status::Ok
}

/// # Safety
/// `c` must be null or a live handle from counter_new; it is invalid afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn counter_free(c: *mut Counter) {
    if !c.is_null() {
        // SAFETY: c came from Box::into_raw in counter_new and is freed exactly once.
        drop(unsafe { Box::from_raw(c) });
    }
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s07_counter_ffi` (its `main` plays the C caller)

C sees `Counter` only as an incomplete type. `#[repr(C)]` makes `Stats` and `Status` match the C declarations, and `Option<extern "C" fn(..)>` is the idiomatic nullable function pointer: `None` is guaranteed to be the null pointer.

Every exported function that dereferences a pointer it was given is a `pub unsafe extern "C" fn` with a `# Safety` section. C cannot tell the difference (the symbol and the ABI are the same), but Rust callers can: a safe `pub extern "C" fn counter_add(c: *mut Counter, by: i64)` would let safe Rust code pass a dangling pointer and cause UB, which makes it unsound in the sense of Section 1. Clippy's deny-by-default `not_unsafe_ptr_arg_deref` lint rejects the safe version: "this public function might dereference a raw pointer but is not marked `unsafe`".

```c
#include <stdint.h>
#include <stdio.h>
#include <stddef.h>

typedef struct Counter Counter; /* opaque */
typedef struct { int64_t total; size_t name_len; } Stats;
typedef enum { STATUS_OK = 0, STATUS_NULL_ARG = 1, STATUS_BAD_UTF8 = 2 } Status;

Counter *counter_new(const char *name);
Status counter_add(Counter *c, int64_t by);
Status counter_stats(const Counter *c, Stats *out);
Status counter_report(const Counter *c, void (*cb)(void *, int64_t), void *user);
void counter_free(Counter *c);

static void on_total(void *user, int64_t total) {
    *(int64_t *)user = total * 10;
}

int main(void) {
    Counter *c = counter_new("clicks");
    counter_add(c, 3);
    counter_add(c, 4);
    Stats s;
    counter_stats(c, &s);
    int64_t seen = 0;
    counter_report(c, on_total, &seen);
    printf("total=%lld name_len=%zu seen=%lld null=%d\n",
           (long long)s.total, s.name_len, (long long)seen, counter_add(NULL, 1));
    counter_free(c);
    return 0;
}
```

Build the Rust file as a static library and link the C program against it. From this lesson's directory (`-A dead_code` because the example file also has a Rust `main`, unused in a library):

```sh
rustc --edition 2024 --crate-type staticlib --crate-name counter -O -A dead_code -o libcounter.a examples/s07_counter_ffi.rs
cc c/s7_counter_main.c -L. -lcounter -o counter_c
./counter_c
total=7 name_len=6 seen=70 null=1
```

`c/run.sh` builds the library from [examples/s07_counter_ffi.rs](examples/s07_counter_ffi.rs) and links it with [c/s7_counter_main.c](c/s7_counter_main.c). Adding `--print native-static-libs` to the rustc command lists the system libraries a static Rust library needs on your platform; on our Linux test machine it printed `-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`, and the plain `cc` line above was enough.

**Quiz:** A C caller frees the same handle twice: `counter_free(c); counter_free(c);`. What happens?

- **A.** Undefined behaviour: `c` is not null, so the second call runs `Box::from_raw` on memory that was already freed.
- **B.** Nothing: the null check in `counter_free` catches the second call.
- **C.** Rust detects the double free and panics with a clear message.

<details>
<summary>Answer</summary>

**A.** Undefined behaviour: `c` is not null, so the second call runs `Box::from_raw` on memory that was already freed.

Right. The null check only catches null. After the first call, `c` is a dangling but non-null pointer, and freeing it again is a double free. A C API cannot prevent this; document it, and consider an API like `void counter_free(Counter **c)` that nulls the caller's pointer.

</details>

### Panics must not cross extern "C"

Unwinding a Rust panic into C frames is undefined, so the ABI forbids it. With current Rust, a panic that tries to leave an `extern "C" fn` aborts the process instead.

**Quiz:** What does this program print?

```rust
extern "C" fn boom() {
    panic!("boom");
}

fn main() {
    let r = std::panic::catch_unwind(|| boom());
    println!("caught: {}", r.is_err());
}
```

- **A.** `caught: true`, because `catch_unwind` stops the panic.
- **B.** The panic message, then "panic in a function that cannot unwind", and the process aborts; `caught:` is never printed.
- **C.** Nothing reliable: unwinding through `extern "C"` is undefined behaviour.

<details>
<summary>Answer</summary>

**B.** The panic message, then "panic in a function that cannot unwind", and the process aborts; `caught:` is never printed.

Right. The panic reaches the `extern "C"` boundary, where rustc inserted an abort guard: you see "boom", then "panic in a function that cannot unwind", then "thread caused non-unwinding panic. aborting." The exit status is SIGABRT. Change the ABI to `extern "C-unwind"` and the same program prints `caught: true`.

▶ Run (panics on purpose): `cargo run -p advanced-09-unsafe-ffi --example s07_quiz_panic_in_extern_c` (it aborts with SIGABRT)

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s07_c_unwind_catches` (the same program with `extern "C-unwind"`)

</details>

Aborting is safe but rude to a host application. Catch panics at every entry point and turn them into error codes:

```rust
use std::panic::{self, AssertUnwindSafe};

fn risky(x: i32) -> i32 {
    if x < 0 { panic!("negative input") }
    x * 2
}

/// Returns 0 on success and writes the result to *out; returns -1 if Rust panicked.
///
/// # Safety
/// `out` must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checked_double(x: i32, out: *mut i32) -> i32 {
    match panic::catch_unwind(AssertUnwindSafe(|| risky(x))) {
        Ok(v) => {
            // SAFETY: the C caller promises out is valid for writes.
            unsafe { out.write(v) };
            0
        }
        Err(_) => -1,
    }
}

fn main() {
    let mut out = 0;
    // SAFETY: &mut out is valid for writes.
    assert_eq!(unsafe { checked_double(21, &mut out) }, 0);
    assert_eq!(out, 42);
    // SAFETY: as above.
    assert_eq!(unsafe { checked_double(-1, &mut out) }, -1);
    println!("ok {out}");
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example s07_catch_unwind_boundary`

The default panic hook still prints "negative input" to stderr, then the program prints `ok 42`. `AssertUnwindSafe` is fine here because nothing observes the closure's state after a panic. For the header side, cbindgen can generate a C header from these Rust declarations, the mirror image of bindgen.

### Pitfalls

- Taking a `#[repr(C)]` enum as a parameter from C: if C passes a value that is not a declared discriminant, Rust has an invalid value (UB). Take a `c_int` and convert with `match`.
- Forgetting that `#[unsafe(no_mangle)]` names are global across the whole program. Prefix them (`counter_`, `mylib_`).
- Exporting a safe `pub extern "C" fn` that dereferences a pointer argument. Mark it `unsafe` and document the contract.
- Letting a panic reach `extern "C"`: it aborts the process. Use `catch_unwind` at the boundary, or `extern "C-unwind"` when the caller really can unwind.
- Returning `CString::into_raw` memory and letting C call `free` on it. Export a matching `mylib_string_free`.

<a id="s8"></a>

## Exercises

Ordered from warm-up to harder. The exercises are real code in this package. Work in [`src/exercises.rs`](src/exercises.rs): each exercise is a function (Exercise 3 is a type) with a doc comment and a `todo!()` body. Check your work with:

```sh
cargo test -p advanced-09-unsafe-ffi                       # your code: fails until you replace every todo!()
cargo test -p advanced-09-unsafe-ffi --features solutions  # the reference solutions in src/solutions.rs
```

The tests in [`tests/exercises.rs`](tests/exercises.rs) count drops and reference counts, so a double drop or a leak fails them. They cannot detect every kind of UB: if you have Miri installed (`rustup +nightly component add miri`), `cargo +nightly miri test -p advanced-09-unsafe-ffi` checks your unsafe code much more thoroughly. Try each exercise before opening the solution.

### 1. Swap through raw pointers [Level 1]

Implement `swap_raw` without `std::mem::swap` or `ptr::swap`: use `ptr::read` and `ptr::write` on the two raw pointers. It must work for types with destructors, such as `String`, without double drops or leaks. Write the `SAFETY` comment.

```rust
pub fn swap_raw<T>(a: &mut T, b: &mut T) {
    let pa: *mut T = a;
    let pb: *mut T = b;
    let _ = (pa, pb);
    todo!("Exercise 1: swap through pa and pb with std::ptr::read / std::ptr::write")
}
```

▶ This is the stub in [src/exercises.rs](src/exercises.rs). Check your version with `cargo test -p advanced-09-unsafe-ffi`.

<details>
<summary>Hint</summary>

`ptr::read` makes a bitwise copy and leaves the source logically moved-from; `ptr::write` overwrites without dropping the old value. Two `&mut T` can never alias, which is the fact your `SAFETY` comment rests on.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::ptr;

pub fn swap_raw<T>(a: &mut T, b: &mut T) {
    let pa: *mut T = a;
    let pb: *mut T = b;
    // SAFETY: pa and pb come from two live &mut T, so both are valid, aligned,
    // initialised, and (because two &mut cannot alias) they do not overlap.
    // read() makes a bitwise copy; each value is written back exactly once,
    // so nothing is dropped twice or leaked.
    unsafe {
        let tmp = ptr::read(pa);
        ptr::write(pa, ptr::read(pb));
        ptr::write(pb, tmp);
    }
}
```

▶ Checked by `cargo test -p advanced-09-unsafe-ffi --features solutions` ([src/solutions.rs](src/solutions.rs))

Each of the two values is read exactly once and written exactly once, so ownership is conserved: nothing is dropped twice and nothing leaks. Non-overlap comes for free from the two `&mut` parameters, and nothing between the reads and writes can panic.

</details>

### 2. Two mutable elements of one slice [Level 2]

Implement `get_two_mut`, returning mutable references to `v[i]` and `v[j]` (in that order) from a raw pointer, without `split_at_mut` or `get_disjoint_mut`. It must panic (not cause UB) if `i == j` or either index is out of bounds.

```rust
/// Panics (never UB) if `i == j` or either index is out of bounds.
pub fn get_two_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    let _ = (v, i, j);
    todo!("Exercise 2: assert the preconditions, then build two &mut from a raw pointer")
}
```

▶ This is the stub in [src/exercises.rs](src/exercises.rs). Check your version with `cargo test -p advanced-09-unsafe-ffi`.

<details>
<summary>Hint</summary>

Check both conditions with `assert!` before any unsafe code. Then `&mut *p.add(i)` gives a reference whose lifetime is inferred from the return type, which ties it to `v`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn get_two_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    assert!(i != j, "indices must differ");
    assert!(i < v.len() && j < v.len(), "index out of bounds");
    let p = v.as_mut_ptr();
    // SAFETY: both indices are in bounds, so p.add(i) and p.add(j) point to live
    // elements; i != j, so the two &mut T never overlap; both borrow from `v`,
    // so nothing else can reach the slice while they live.
    unsafe { (&mut *p.add(i), &mut *p.add(j)) }
}
```

▶ Checked by `cargo test -p advanced-09-unsafe-ffi --features solutions` ([src/solutions.rs](src/solutions.rs))

The asserts are what make the function sound: they rule out out-of-bounds pointers and two `&mut` to the same element. The standard library offers the same operation safely as `slice::get_disjoint_mut` (stable since 1.86), which returns a `Result` instead of panicking.

</details>

### 3. A fixed-capacity ArrayVec [Level 3]

Finish `ArrayVec<T, const N: usize>` backed by `[MaybeUninit<T>; N]`: `new`, `push` (returning `Err(value)` when full), `pop`, and a `Drop` impl that drops only the initialised elements. The tests prove it with a type that counts its drops. (`len`, `is_empty` and `Default` are already written, so Clippy stays quiet.)

```rust
use std::mem::MaybeUninit;

/// Invariant: `data[..len]` is initialised, `data[len..]` is not.
pub struct ArrayVec<T, const N: usize> {
    #[allow(dead_code)] // used once you implement the methods
    data: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> ArrayVec<T, N> {
    /// An empty vector with room for `N` elements.
    pub fn new() -> Self {
        todo!("Exercise 3: an array of uninitialised slots and len 0")
    }

    /// Number of initialised elements.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when there are no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Append `value`, or give it back as `Err(value)` when the vector is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let _ = value;
        todo!("Exercise 3: write into the next slot")
    }

    /// Remove and return the last element.
    pub fn pop(&mut self) -> Option<T> {
        todo!("Exercise 3: shrink len first, then move the value out")
    }
}

impl<T, const N: usize> Default for ArrayVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

// Exercise 3: add `impl<T, const N: usize> Drop for ArrayVec<T, N>` here.
```

▶ This is the stub in [src/exercises.rs](src/exercises.rs). Check your version with `cargo test -p advanced-09-unsafe-ffi`.

<details>
<summary>Hint</summary>

In `pop`, decrement `len` before `assume_init_read`, so the slot is no longer counted as owned when its value is moved out. In `drop`, loop over `&mut self.data[..self.len]` and call `assume_init_drop`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::mem::MaybeUninit;

/// Invariant: `data[..len]` is initialised, `data[len..]` is not.
pub struct ArrayVec<T, const N: usize> {
    data: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> ArrayVec<T, N> {
    /// An empty vector with room for `N` elements.
    pub fn new() -> Self {
        Self {
            data: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    /// Number of initialised elements.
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
        self.data[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    /// Remove and return the last element.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1; // shrink first: the slot is no longer owned by the vec
        // SAFETY: slot `len` was initialised (it was below the old len), and
        // after the decrement nothing else will read or drop it.
        Some(unsafe { self.data[self.len].assume_init_read() })
    }
}

impl<T, const N: usize> Default for ArrayVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Drop for ArrayVec<T, N> {
    fn drop(&mut self) {
        for slot in &mut self.data[..self.len] {
            // SAFETY: every slot below len is initialised; each is dropped once.
            unsafe { slot.assume_init_drop() };
        }
    }
}
```

▶ Checked by `cargo test -p advanced-09-unsafe-ffi --features solutions` ([src/solutions.rs](src/solutions.rs))

The single invariant (slots below `len` are initialised, slots above are not) is kept by every method, and `len` is private, so `Drop` can trust it. The drop-counting tests prove that a popped value is moved out rather than dropped, and that the never-written slots are never touched.

</details>

### 4. A Rust closure as a C callback [Level 4]

C's `for_each_i32` from section 6 only takes an `extern "C" fn` plus a `void *`. Write a safe generic wrapper `for_each_until` that accepts any `FnMut(i32) -> bool`. A panic inside the closure must not unwind through the C frame, yet must still reach the Rust caller. `src/exercises.rs` provides `for_each_i32` as a Rust stand-in for the C function with the same ABI, so the exercise runs without a C compiler. The trampoline works unchanged against the real C function: replace the stand-in with the `#[link(name = "geom", kind = "static")] unsafe extern "C"` declaration from section 6 and link `libgeom.a` (we checked that version too).

```rust
use std::ffi::c_void;

/// The callback type of the C function `for_each_i32` (`visit_fn` in `c/geom.c`).
pub type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

/// A Rust stand-in for `for_each_i32` from `c/geom.c`, with the same C ABI, so that
/// this exercise runs without a C compiler. Calls `f(data[i], user)` for each element
/// until it returns nonzero, and returns how many calls returned 0.
///
/// # Safety
/// `data` must be valid for `len` reads, and `user` must be what `f` expects.
pub unsafe extern "C" fn for_each_i32(
    data: *const i32,
    len: usize,
    f: VisitFn,
    user: *mut c_void,
) -> usize {
    let mut ok = 0;
    for i in 0..len {
        // SAFETY: the caller promises data is valid for len reads.
        if f(unsafe { *data.add(i) }, user) != 0 {
            break;
        }
        ok += 1;
    }
    ok
}

/// Call `f` on each element of `data` through [`for_each_i32`] until it returns
/// `false`; return how many calls returned `true`. A panic inside `f` must not
/// unwind through the `extern "C"` frame, yet must still reach the caller with
/// its original payload.
pub fn for_each_until<F: FnMut(i32) -> bool>(data: &[i32], f: F) -> usize {
    let _ = (data, f);
    todo!("Exercise 4: a generic extern \"C\" trampoline plus catch_unwind / resume_unwind")
}
```

▶ This is the stub in [src/exercises.rs](src/exercises.rs). Check your version with `cargo test -p advanced-09-unsafe-ffi`.

<details>
<summary>Hint</summary>

Write a generic `extern "C" fn trampoline<F: FnMut(i32) -> bool>` and pass `trampoline::<F>` as the callback, with a pointer to a struct holding the closure as `user`. Inside it, use `catch_unwind`, stash the panic payload in that struct, and return nonzero to stop. After C returns, call `panic::resume_unwind`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::any::Any;
use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};

/// The callback type of the C function `for_each_i32` (`visit_fn` in `c/geom.c`).
pub type VisitFn = extern "C" fn(value: i32, user: *mut c_void) -> i32;

/// A Rust stand-in for `for_each_i32` from `c/geom.c`, with the same C ABI.
///
/// # Safety
/// `data` must be valid for `len` reads, and `user` must be what `f` expects.
pub unsafe extern "C" fn for_each_i32(
    data: *const i32,
    len: usize,
    f: VisitFn,
    user: *mut c_void,
) -> usize {
    let mut ok = 0;
    for i in 0..len {
        // SAFETY: the caller promises data is valid for len reads.
        if f(unsafe { *data.add(i) }, user) != 0 {
            break;
        }
        ok += 1;
    }
    ok
}

struct State<F> {
    f: F,
    panic: Option<Box<dyn Any + Send>>,
}

extern "C" fn trampoline<F: FnMut(i32) -> bool>(value: i32, user: *mut c_void) -> i32 {
    // SAFETY: user is the &mut State<F> passed by for_each_until, with this exact F.
    let state = unsafe { &mut *user.cast::<State<F>>() };
    match panic::catch_unwind(AssertUnwindSafe(|| (state.f)(value))) {
        Ok(true) => 0,  // keep going
        Ok(false) => 1, // stop
        Err(payload) => {
            state.panic = Some(payload); // never unwind through the C frame
            1
        }
    }
}

pub fn for_each_until<F: FnMut(i32) -> bool>(data: &[i32], f: F) -> usize {
    let mut state = State { f, panic: None };
    // SAFETY: data is valid for data.len() reads; trampoline::<F> matches VisitFn
    // and only casts user back to State<F>; state outlives the call.
    let n = unsafe {
        for_each_i32(
            data.as_ptr(),
            data.len(),
            trampoline::<F>,
            (&raw mut state).cast(),
        )
    };
    if let Some(payload) = state.panic {
        panic::resume_unwind(payload); // re-raise on the Rust side
    }
    n
}
```

▶ Checked by `cargo test -p advanced-09-unsafe-ffi --features solutions` ([src/solutions.rs](src/solutions.rs))

Monomorphising the trampoline gives one C-compatible function per closure type, so the cast from `*mut c_void` back to `State<F>` is always to the right type. The panic is caught inside the `extern "C"` frame (so the process never aborts) and re-raised on the Rust side once C has returned normally.

</details>

<a id="s9"></a>

## Recap cheat sheet

- **What unsafe is:** five extra operations plus your promise that their preconditions hold. Borrow checking, type checking, and bounds checks keep running.
- **Two roles:** `unsafe fn` and `unsafe trait` declare a contract (`# Safety` docs); `unsafe { }` and `unsafe impl` discharge it (`// SAFETY:` comments).
- **Raw pointers:** safe to create, unsafe to dereference. Prefer `&raw const`/`&raw mut`, `NonNull`, `read_unaligned`, and `wrapping_add` for addresses only.
- **UB:** no meaning at all. Invalid values, bad accesses, aliasing violations, data races, wrong ABI. Use `MaybeUninit`, avoid `transmute` when a safe method exists, and run tests under Miri.
- **Soundness:** no safe caller can cause UB. Asserts and private fields are part of the proof; audit the whole module.
- **FFI in:** `unsafe extern "C"`, `safe fn` only for functions sound on every input, `c".."`, `CStr`/`CString`, matching allocators, `#[repr(C)]`.
- **FFI out:** `#[unsafe(no_mangle)] pub extern "C" fn` (`pub unsafe extern "C" fn` when it dereferences pointer arguments), opaque `Box::into_raw` handles with a free function, `Option<extern "C" fn>`, `catch_unwind` at every entry point.

| Operation | Needs unsafe? | Notes |
|---|---|---|
| Create a raw pointer (`&raw const`, `&raw mut`, `as`) | No | Also safe for a `static mut`: `&raw mut STATIC`. |
| Dereference a raw pointer | Yes | Valid, aligned, initialised, and no aliasing violations. E0133. |
| Call an `unsafe fn`, or an unmarked or `unsafe fn` in an extern block | Yes | Read its `# Safety` section. |
| Call a `safe fn` from an `unsafe extern` block | No | The promise was made at the declaration. |
| Read or write a `static mut` | Yes | Taking `&` or `&mut` to it is denied in 2024 (`static_mut_refs`). |
| Read a union field | Yes | Writing a `Copy` field is safe. |
| Implement an unsafe trait | `unsafe impl` | E0200 without it. |
| `no_mangle`, `export_name`, `link_section` | `#[unsafe(...)]` in 2024 | "unsafe attribute used without unsafe". |
| `extern` block | `unsafe extern` in 2024 | "extern blocks must be unsafe". |
| `env::set_var`, `env::remove_var` | Yes in 2024 | Safe to call in 2021 code. |
| Unsafe op inside an `unsafe fn` body | Inner block in 2024 | `unsafe_op_in_unsafe_fn` warns. |

**Quiz:** On edition 2024, exactly one of these lines is rejected unless it is inside an `unsafe` block. Which one? (`RAW` is a `static mut u32`, and `sqrt` is declared `safe fn` in an `unsafe extern "C"` block.)

- **A.** `let p = &raw mut RAW;`
- **B.** `*p += 1;`
- **C.** `let r = sqrt(2.0);`

<details>
<summary>Answer</summary>

**B.** `*p += 1;`

Right. Creating the raw pointer, even to a `static mut`, is safe, and a `safe fn` foreign item was vouched for at its declaration. Writing through the raw pointer is the unsafe operation (E0133, "dereference of raw pointer is unsafe and requires unsafe block").

</details>

---

Further reading: [The Rustonomicon](https://doc.rust-lang.org/nomicon/) · [Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html) · [Rust 2024 edition guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html) · [std::ptr](https://doc.rust-lang.org/std/ptr/index.html) · [MaybeUninit](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html) · [std::ffi](https://doc.rust-lang.org/std/ffi/index.html) · [Miri](https://github.com/rust-lang/miri) · [bindgen guide](https://rust-lang.github.io/rust-bindgen/)

[Back to the Advanced Rust overview](../README.md) · [Next: Cargo features, cfg and build scripts](../10-cargo-features/README.md)
