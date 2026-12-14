*Advanced Rust · Deep dive 12 of 12*

# Memory layout and performance

How big your types really are, where the padding goes, how enums hide their tags in niches, what each heap allocation costs and how to count them, how bounds checks and data layout affect the CPU, and how to measure without fooling yourself. Every size below is for a 64-bit target (the checker runs on x86_64 Linux); on a 32-bit target, pointers, `usize` and everything built from them are half as big. Every code block is checked with rustc 1.97 on the 2024 edition by this repository's checker.

## How to use this lesson

This directory is the Cargo package `advanced-12-performance`.

- Every runnable block is a program in [`examples/`](examples/). The line under the block gives the command, for example `cargo run -p advanced-12-performance --example s01_size_align`. Blocks that are fragments in the text are completed in the example file. Examples whose output is deterministic carry an `// expect-stdout:` block that the checker compares with the real output. Timings are never part of that output: they depend on the machine, so the benchmark harness in section 8 is only compiled.
- Every block that is meant to fail is in [`snippets/`](snippets/), with the expected error on its first lines. Try `rustc --edition 2024 snippets/<name>.rs` to see the full message.
- Quiz answers link to the program that proves them, inside the Answer block.
- The exercises in section 9 live in [`src/exercises.rs`](src/exercises.rs): `cargo test -p advanced-12-performance` runs the tests in [`tests/exercises.rs`](tests/exercises.rs) against your code, and `cargo test -p advanced-12-performance --features solutions` runs them against [`src/solutions.rs`](src/solutions.rs).
- `cargo xtask check course/02-advanced/12-performance` checks everything at once.

Claims about generated machine code (which loops keep a bounds check) were checked by hand with `rustc --edition 2024 -O --crate-type lib --emit asm` on the pinned toolchain for x86_64. The checker cannot verify those, so the text says when a claim is of that kind.

**Sections:** [1 · Size and alignment](#s1) · [2 · Struct layout](#s2) · [3 · Enums and niches](#s3) · [4 · Allocation](#s4) · [5 · Counting allocations](#s5) · [6 · Bounds checks and hints](#s6) · [7 · Data layout](#s7) · [8 · Measuring](#s8) · [Exercises](#s9) · [Cheat sheet](#s10)

<a id="s1"></a>

## Size, alignment and size\_of\_val

Every sized type has two numbers fixed at compile time:

- its **size**: how many bytes one value takes, and the distance between consecutive elements of an array;
- its **alignment**: a power of two; every value of the type must live at an address that is a multiple of it.

The size is always a multiple of the alignment, so that the elements of `[T; N]` all stay aligned. `size_of`, `align_of` and `size_of_val` are in the prelude since Rust 1.80 (they also live in `std::mem`).

```rust
fn show<T>(name: &str) {
    // size_of and align_of are in the prelude since Rust 1.80.
    println!("{name:<10} size {:>2}  align {:>2}", size_of::<T>(), align_of::<T>());
}

fn main() {
    show::<u8>("u8");
    show::<u16>("u16");
    show::<u32>("u32");
    show::<u64>("u64");
    show::<u128>("u128");
    show::<usize>("usize");
    show::<f64>("f64");
    show::<bool>("bool");
    show::<char>("char");
    show::<[u16; 3]>("[u16; 3]");
    show::<(u8, u32)>("(u8, u32)");
}
```

▶ Run: `cargo run -p advanced-12-performance --example s01_size_align`

```text
u8         size  1  align  1
u16        size  2  align  2
u32        size  4  align  4
u64        size  8  align  8
u128       size 16  align 16
usize      size  8  align  8
f64        size  8  align  8
bool       size  1  align  1
char       size  4  align  4
[u16; 3]   size  6  align  2
(u8, u32)  size  8  align  4
```

`(u8, u32)` holds 5 bytes of data but takes 8: the `u32` must start at a multiple of 4, so 3 bytes of padding go somewhere. Padding bytes are not part of the value; they are uninitialized, which is why you cannot simply compare two structs byte by byte.

`u128` has 16-byte alignment on x86_64 since Rust 1.77 (it used to be 8, which disagreed with C's `__int128`). Alignments of the larger primitives are target-specific, so do not hard-code them in `unsafe` code; ask `align_of`.

### Dynamically sized values

`size_of::<T>()` needs `T: Sized`. For a slice, a `str` or a trait object the size is only known at run time, so you ask a value with `size_of_val`:

```rust
use std::fmt::Debug;

fn main() {
    let nums: &[u32] = &[1, 2, 3];
    let text: &str = "héllo";
    let shown: &dyn Debug = &42u64;

    println!("{}", size_of_val(nums));  // 3 elements of 4 bytes
    println!("{}", size_of_val(text));  // é takes 2 bytes in UTF-8
    println!("{}", size_of_val(shown)); // read from the vtable: a u64
    println!("{}", size_of_val(&nums)); // the &[u32] itself: pointer + length
}
```

▶ Run: `cargo run -p advanced-12-performance --example s01_size_of_val` (prints 12, 6, 8 and 16)

Note the last line: `size_of_val(&nums)` measures the reference, not the slice. It is an easy mistake, and Clippy's `size_of_ref` lint warns about it ("argument to `size_of_val()` is a reference to a reference"). For trait objects, the size comes from the vtable (see [Trait objects](../03-trait-objects/README.md) for what else lives there). Asking for the size of an unsized type at compile time is a type error:

```rust
fn main() {
    println!("{}", size_of::<str>());
}
```

▶ Must fail with E0277: [snippets/s01_size_of_str.rs](snippets/s01_size_of_str.rs) (``the size for values of type `str` cannot be known at compilation time``)

**Quiz:** On a 64-bit target, what does this print?

```rust
fn main() {
    println!("{}", size_of::<(u8, u64, u8)>());
}
```

- **A.** 10, the sum of the field sizes.
- **B.** 16
- **C.** 24: 1, then 7 bytes of padding, 8, 1, and 7 more bytes of padding.

<details>
<summary>Answer</summary>

**B.** 16

Tuples, like structs without a `repr` attribute, have an unspecified layout, and the compiler is free to reorder the fields. Putting the `u64` first leaves `u64, u8, u8` and 6 bytes of trailing padding to reach a multiple of 8. C is what the declared order would cost, which is exactly what `#[repr(C)]` gives you (section 2).

▶ Run: `cargo run -p advanced-12-performance --example quiz_s01_tuple_size`

</details>

### Pitfalls

- `size_of::<T>()` is the size of the value itself, never what it owns on the heap. `size_of::<Vec<u8>>()` is 24 whether the vector holds zero bytes or a gigabyte.
- Do not rely on the layout of a type without a `repr` attribute: not field order, not offsets, not even that two structs with the same fields have the same layout. Only the size and alignment you read with `size_of`/`align_of` are facts, and only for this compiler version.

<a id="s2"></a>

## Struct layout: repr(Rust), repr(C), packed and align

### The default representation

Without an attribute a struct uses `repr(Rust)`. The Reference guarantees only that fields are aligned and do not overlap. In practice rustc reorders fields to minimize padding, so you rarely need to order them by hand. `#[repr(C)]` switches to C's rules instead: fields in declaration order, each at the next offset that satisfies its alignment, and the total rounded up to the largest alignment. `std::mem::offset_of!` reports where a field ends up.

```rust
use std::mem::offset_of;

#[allow(dead_code)]
struct Rusty {
    a: u8,
    b: u32,
    c: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct InOrder {
    a: u8,
    b: u32,
    c: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct Sorted {
    b: u32,
    c: u16,
    a: u8,
}

fn main() {
    println!("Rusty:   {} bytes", size_of::<Rusty>());
    println!(
        "InOrder: {} bytes, a at {}, b at {}, c at {}",
        size_of::<InOrder>(),
        offset_of!(InOrder, a),
        offset_of!(InOrder, b),
        offset_of!(InOrder, c)
    );
    println!(
        "Sorted:  {} bytes, b at {}, c at {}, a at {}",
        size_of::<Sorted>(),
        offset_of!(Sorted, b),
        offset_of!(Sorted, c),
        offset_of!(Sorted, a)
    );
}
```

▶ Run: `cargo run -p advanced-12-performance --example s02_repr_rust_vs_c`

```text
Rusty:   8 bytes
InOrder: 12 bytes, a at 0, b at 4, c at 8
Sorted:  8 bytes, b at 0, c at 4, a at 6
```

`InOrder` pays 3 bytes of padding after `a` and 2 at the end. Sorting the fields by alignment, largest first, removes all internal padding; that is what rustc does for you with `repr(Rust)`, and what you do by hand with `repr(C)` (exercises 1 and 2 compute both layouts). Use `repr(C)` when the layout is part of a contract: FFI (see [Unsafe Rust and FFI](../09-unsafe-ffi/README.md)), memory-mapped hardware, file and network formats you read by casting, or `unsafe` code that computes field offsets.

**Quiz:** On a 64-bit target, what is `size_of::<Record>()`?

```rust
#[repr(C)]
struct Record {
    flag: u8,
    id: u64,
    kind: u8,
    count: u32,
}
```

- **A.** 14
- **B.** 16
- **C.** 24

<details>
<summary>Answer</summary>

**C.** 24

`flag` at 0, 7 bytes of padding, `id` at 8, `kind` at 16, 3 bytes of padding, `count` at 20, ending at 24, which is already a multiple of 8. The same fields without `#[repr(C)]` take 16 bytes, which is B: the compiler puts `id` first and packs the rest behind it. A is the sum of the field sizes, which no aligned layout can reach here.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s02_repr_c_size` (prints 24, then 16 for the `repr(Rust)` version)

</details>

### repr(packed): no padding, and no references

`#[repr(packed)]` (or `packed(N)`) lowers the alignment of the struct and its fields to 1 (or N), removing padding. Reading a field by value is fine: the compiler emits an unaligned load. Taking a reference is not, because a `&u32` must be 4-aligned even if you never dereference it.

```rust
#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 512 };
    println!("{} {}", size_of::<Header>(), align_of::<Header>()); // 5 1

    // Copying a field out by value is fine: the compiler emits an unaligned load.
    let len = h.len;
    println!("{} {len}", h.tag);
    // A block expression also copies, so the macro borrows the copy.
    println!("{}", { h.len });

    // For a pointer, use &raw const and an unaligned read.
    let p: *const u32 = &raw const h.len;
    // SAFETY: p points to a live, initialized u32; read_unaligned has no
    // alignment requirement.
    let v = unsafe { p.read_unaligned() };
    println!("{v}");
}
```

▶ Run: `cargo run -p advanced-12-performance --example s02_packed`

```text
5 1
1 512
512
512
```

Borrowing the field (`let r: &u32 = &h.len;` in the same program) is a hard error:

▶ Must fail with E0793: [snippets/s02_packed_field_ref.rs](snippets/s02_packed_field_ref.rs)

```text
error[E0793]: reference to field of packed struct is unaligned
  --> snippets/s02_packed_field_ref.rs:12:19
   |
12 |     let r: &u32 = &h.len;
   |                   ^^^^^^
   |
   = note: this struct is 1-byte aligned, but the type of this field may require higher alignment
   = note: creating a misaligned reference is undefined behavior (even if that reference is never dereferenced)
   = help: copy the field contents to a local variable, or replace the reference with a raw pointer and use `read_unaligned`/`write_unaligned` (loads and stores via `*p` must be properly aligned even when using raw pointers)
```

Unaligned loads are cheap on x86_64 but can be slow, or need several instructions, on other targets. Use `packed` for wire formats and FFI, not to save a few bytes in ordinary data.

**Quiz:** Does this compile?

```rust
#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 512 };
    let _ = h.tag;
    println!("{}", h.len);
}
```

- **A.** Yes, it prints `512`.
- **B.** No: `println!` takes a reference to its argument, so this is E0793.
- **C.** It compiles, but the read is undefined behaviour.

<details>
<summary>Answer</summary>

**B.** No: `println!` takes a reference to its argument, so this is E0793.

The formatting macros borrow their arguments, so `h.len` here means `&h.len`. Copy first: `let len = h.len;` or `println!("{}", { h.len })`. The `let _ = h.tag;` line is fine, and so is reading `h.tag` anywhere, because a `u8` field is always aligned.

▶ Must fail with E0793: [snippets/quiz_s02_packed_println.rs](snippets/quiz_s02_packed_println.rs)

</details>

### repr(align(N)): more alignment, on purpose

`#[repr(align(N))]` raises the alignment to N (a power of two), and the size grows to a multiple of N. The classic use is giving each thread's data its own cache line, so that two cores writing neighbouring values do not keep invalidating each other's copy of the line (false sharing, section 7).

```rust
use std::sync::atomic::AtomicU64;

// One counter per cache line, so threads that bump neighbouring counters
// do not keep stealing the same line from each other (false sharing).
#[allow(dead_code)]
#[repr(align(64))]
struct PaddedCounter(AtomicU64);

fn main() {
    println!("{} {}", size_of::<PaddedCounter>(), align_of::<PaddedCounter>());
    println!("{}", size_of::<[PaddedCounter; 4]>());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s02_repr_align`

```text
64 64
256
```

An array of four of them takes four full lines, 256 bytes, for 32 bytes of counters.

`packed` and `align` cannot be combined on one type:

▶ Must fail with E0587: [snippets/s02_packed_and_align.rs](snippets/s02_packed_and_align.rs) (`type has conflicting packed and align representation hints`)

### repr(u8) and repr(transparent)

`#[repr(u8)]` (or any integer type) fixes the size of an enum's discriminant, makes `as u8` casts meaningful, and gives enums with fields a defined layout too. `#[repr(transparent)]` gives a single-field wrapper exactly the layout and calling convention of its field, so a newtype can cross FFI or be reinterpreted in place of the inner type.

```rust
#[repr(u8)]
#[derive(Clone, Copy, Debug)]
enum Level {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
}

impl TryFrom<u8> for Level {
    type Error = u8;
    fn try_from(b: u8) -> Result<Level, u8> {
        Ok(match b {
            0 => Level::Trace,
            1 => Level::Debug,
            2 => Level::Info,
            3 => Level::Warn,
            4 => Level::Error,
            other => return Err(other),
        })
    }
}

#[repr(transparent)]
struct Meters(f64);

fn as_f64s(m: &[Meters]) -> &[f64] {
    // SAFETY: Meters is repr(transparent) over f64, so [Meters] and [f64]
    // have the same layout, and the lifetime is carried over.
    unsafe { std::slice::from_raw_parts(m.as_ptr().cast::<f64>(), m.len()) }
}

fn main() {
    println!("{}", size_of::<Level>());
    println!("{}", Level::Warn as u8);
    println!("{:?}", Level::try_from(4));
    println!("{:?}", Level::try_from(9));

    println!("{} {}", size_of::<Meters>(), align_of::<Meters>());
    let legs = [Meters(1.5), Meters(2.0), Meters(0.25)];
    println!("{}", as_f64s(&legs).iter().sum::<f64>());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s02_repr_int_transparent`

```text
1
3
Ok(Error)
Err(9)
8 8
3.75
```

Going from a `u8` to the enum needs a checked conversion like `TryFrom`: transmuting 9 into a `Level` would be undefined behaviour, because 9 is not a valid discriminant. A transparent struct may have at most one field with non-zero size or alignment greater than 1; the rest must be things like `PhantomData`:

```rust
#[repr(transparent)]
struct Tagged(u32, u16);

fn main() {
    let t = Tagged(1, 2);
    println!("{} {}", t.0, t.1);
}
```

▶ Must fail with E0690: [snippets/s02_transparent_two_fields.rs](snippets/s02_transparent_two_fields.rs)

```text
error[E0690]: transparent struct needs at most one field with non-trivial size or alignment, but has 2
```

### Pitfalls

- A `repr(Rust)` struct that happens to have the same size as a C struct still has no guaranteed field order. Anything that crosses FFI or is cast from bytes needs `repr(C)` (or `repr(transparent)`).
- `#[derive(Debug)]` and other derives on a `packed` struct need the fields to be `Copy` (they copy each field out instead of borrowing it).
- `repr(align(64))` on a type you store in a `Vec` multiplies its memory use. Use it only for data that is written concurrently.

<a id="s3"></a>

## Enums, niches, fat pointers and zero-sized types

### Tags and niches

An enum needs room for its largest variant plus a tag that says which variant is live, rounded up to the alignment. But many types have **niches**: bit patterns a valid value can never have. A `bool` only uses 0 and 1, a `char` stops at `0x10FFFF`, a reference or `Box` is never null, a `NonZeroU32` is never 0. The compiler stores the tag in a niche when it can, and then the tag costs nothing.

```rust
use std::num::NonZeroU32;

#[allow(dead_code)]
enum Direction { North, East, South, West }

#[allow(dead_code)]
enum Shape { Circle(f64), Rect(f64, f64), Empty }

#[allow(dead_code)]
enum Token { Word(String), Number(u32) }

fn main() {
    println!("Direction          {}", size_of::<Direction>());
    println!("Option<Direction>  {}", size_of::<Option<Direction>>());
    println!("Shape              {}", size_of::<Shape>());
    println!("Option<u32>        {}", size_of::<Option<u32>>());
    println!("Option<NonZeroU32> {}", size_of::<Option<NonZeroU32>>());
    println!("Option<bool>       {}", size_of::<Option<bool>>());
    println!("Option<char>       {}", size_of::<Option<char>>());
    println!("Option<String>     {}", size_of::<Option<String>>());
    println!("Token              {}", size_of::<Token>());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s03_enum_sizes`

```text
Direction          1
Option<Direction>  1
Shape              24
Option<u32>        8
Option<NonZeroU32> 4
Option<bool>       1
Option<char>       4
Option<String>     24
Token              24
```

- `Direction` uses tags 0 to 3 in one byte, so `Option<Direction>` uses 4 for `None`.
- `Shape` has no niche to borrow: every bit pattern of an `f64` is valid. It takes the 16 bytes of `Rect`, plus a tag, rounded up to 8: 24.
- `Option<u32>` needs a separate tag; `Option<NonZeroU32>` does not.
- `Token` is 24 bytes, the size of a `String`. A `String`'s capacity can never exceed `isize::MAX`, and rustc 1.97 uses those impossible capacity values for the tag, with the `u32` of `Number` stored in the other bytes.

Only some of these are promises. The `std::option` docs guarantee that `Option<T>` has the same size as `T` for `&T`, `&mut T`, `Box<T>`, `NonNull<T>`, function pointers, the `NonZero` integers, and `#[repr(transparent)]` wrappers around them. `Option<bool>`, `Option<char>`, `Option<String>` and `Token` are optimizations the compiler does today; do not write `unsafe` code that depends on them. The basics are in [Structs and enums](../../01-basics/07-structs-enums/README.md) and [Newtype](../../03-patterns/01-newtype/README.md), which shows how a `NonZero` field gives your own ID type a niche.

**Quiz:** What does this print?

```rust
fn main() {
    println!("{}", size_of::<Option<Option<Option<bool>>>>());
}
```

- **A.** 1
- **B.** 3, one tag byte per `Option`.
- **C.** 4

<details>
<summary>Answer</summary>

**A.** 1

A `bool` byte has 254 invalid values, and each layer of `Option` takes one of them for its `None`. Niches nest as long as there are values left.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s03_nested_options`

</details>

### One large variant makes every value large

Every value of an enum is as large as its largest variant. A queue of small commands with one rare 4 KiB variant pays 4 KiB per slot:

```rust
#[allow(dead_code)]
#[allow(clippy::large_enum_variant)] // the point of this example
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Upload([u8; 4096]),
}

#[allow(dead_code)]
enum BoxedCommand {
    Quit,
    Move { x: i32, y: i32 },
    Upload(Box<[u8; 4096]>),
}

fn main() {
    println!("{}", size_of::<Command>());
    println!("{}", size_of::<BoxedCommand>());
    // A queue of 1000 moves pays for the largest variant in every slot.
    println!("{}", 1000 * size_of::<Command>());
    println!("{}", 1000 * size_of::<BoxedCommand>());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s03_large_variant`

```text
4100
16
4100000
16000
```

Boxing the payload moves it to the heap: only `Upload` values pay an allocation, and every other value shrinks to 16 bytes (an 8-byte box plus a tag, since `Move`'s 8 bytes cannot share space with the box's null niche). Moving or copying a `Command` also gets cheaper: a 4 KiB enum is copied with `memcpy` every time it is passed by value. Clippy's `large_enum_variant` lint flags this pattern (warn by default; the threshold is a 200 byte difference between the two largest variants):

```text
warning: large size difference between variants
...
  | |_^ the entire enum is at least 1028 bytes
...
help: consider boxing the large fields or introducing indirection in some other way to reduce the total size of the enum
```

(Lines from the output for the unboxed `Event` of exercise 3, checked by hand with the pinned toolchain's `clippy-driver`.)

### Fat pointers and zero-sized types

A pointer to an unsized type carries a second word: the length for slices and `str`, the vtable for trait objects. Zero-sized types take no space at all: unit, empty structs, `PhantomData`, empty arrays. A `Vec` of a zero-sized type never allocates, and the standard library's `HashSet<T>` is a `HashMap<T, ()>` internally, so the `()` values cost nothing.

```rust
use std::fmt::Debug;
use std::marker::PhantomData;

#[derive(Clone)]
struct Marker;

fn main() {
    println!("&u8            {}", size_of::<&u8>());
    println!("&[u8]          {}", size_of::<&[u8]>());
    println!("&str           {}", size_of::<&str>());
    println!("&dyn Debug     {}", size_of::<&dyn Debug>());
    println!("*const [u8]    {}", size_of::<*const [u8]>());
    println!("Box<dyn Fn()>  {}", size_of::<Box<dyn Fn()>>());

    println!("()             {}", size_of::<()>());
    println!("Marker         {}", size_of::<Marker>());
    println!("PhantomData<String> {}", size_of::<PhantomData<String>>());
    println!("[u64; 0]       {} (align {})", size_of::<[u64; 0]>(), align_of::<[u64; 0]>());

    let markers = vec![Marker; 1_000_000]; // no heap allocation at all
    println!("{} {}", markers.len(), markers.capacity() == usize::MAX);
}
```

▶ Run: `cargo run -p advanced-12-performance --example s03_fat_pointers_zst`

```text
&u8            8
&[u8]          16
&str           16
&dyn Debug     16
*const [u8]    16
Box<dyn Fn()>  16
()             0
Marker         0
PhantomData<String> 0
[u64; 0]       0 (align 8)
1000000 true
```

A zero-sized type can still have an alignment: `[u64; 0]` is a handy way to force a struct's alignment to 8 without adding bytes. The two-word layout of `&dyn Trait` is covered in depth in [Trait objects](../03-trait-objects/README.md), and the sizes of `Box`, `Rc` and the cells in [Smart pointers](../05-smart-pointers/README.md).

**Quiz:** On a 64-bit target, what does this print?

```rust
fn main() {
    let v: Vec<()> = Vec::new();
    println!("{}", v.capacity());
}
```

- **A.** 0
- **B.** 18446744073709551615
- **C.** It panics: a `Vec` of a zero-sized type is not allowed.

<details>
<summary>Answer</summary>

**B.** 18446744073709551615

That is `usize::MAX`. The docs of `Vec::capacity` say so for every zero-sized element type: since no element needs memory, the vector never has to grow, and it never allocates.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s03_zst_capacity`

</details>

### Pitfalls

- Adding an `Option` around a type with no niche (`u64`, `f64`, a struct of those) doubles a small type: `Option<u64>` is 16 bytes. If "absent" is a real state, consider `NonZero` or a sentinel wrapped in a type.
- Boxing a large variant trades memory for an allocation per value of that variant. If the large variant is the common case, a box per value can cost more than it saves.

<a id="s4"></a>

## Allocation: Vec, String and boxed slices

A heap allocation is a call into the allocator: a lock-free fast path in a good allocator, but still tens of nanoseconds, possible cache misses, and memory that has to be freed later. Allocation-heavy code is the most common reason a Rust program is slower than expected. The tools are simple: allocate once with the right size, reuse buffers, and do not create owned values you do not need.

### How a Vec grows

A `Vec` is a pointer, a capacity and a length (24 bytes). When `push` finds `len == capacity`, it reallocates to a larger buffer and moves the elements. The amortized cost per push is constant, but every growth step is an allocator call plus a copy.

```rust
fn growth<T: Default>() -> Vec<usize> {
    let mut v: Vec<T> = Vec::new();
    let mut caps = vec![v.capacity()];
    for _ in 0..100 {
        v.push(T::default());
        if v.capacity() != *caps.last().unwrap() {
            caps.push(v.capacity());
        }
    }
    caps
}

fn main() {
    println!("u32: {:?}", growth::<u32>());
    println!("u8:  {:?}", growth::<u8>());

    let mut v: Vec<u32> = Vec::with_capacity(100);
    let start = v.capacity();
    v.extend(0..100);
    println!("with_capacity: {start} -> {}", v.capacity());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s04_vec_growth`

```text
u32: [0, 4, 8, 16, 32, 64, 128]
u8:  [0, 8, 16, 32, 64, 128]
with_capacity: 100 -> 100
```

`Vec::new()` allocates nothing. The first push allocates 8 elements for 1-byte types, 4 for elements up to 1 KiB and 1 for larger ones, and then the capacity doubles. That policy is an implementation detail of rustc 1.97's standard library, not a documented guarantee; what is guaranteed is amortized O(1) `push` and that `with_capacity(n)` gives a capacity of at least `n`. Pushing 100 `u32`s into `Vec::new()` took 6 allocations; with `with_capacity(100)` it takes one.

### reserve, clear and shrink\_to\_fit

```rust
fn main() {
    let mut a = vec![1, 2, 3];
    a.reserve(1); // room for at least 1 more; may grow further
    let mut b = vec![1, 2, 3];
    b.reserve_exact(1); // room for exactly 1 more (the allocator may still round)
    println!("reserve: {}  reserve_exact: {}", a.capacity(), b.capacity());

    let mut buf: Vec<u8> = Vec::with_capacity(64);
    buf.extend_from_slice(b"first message");
    buf.clear(); // length 0, the allocation stays
    println!("after clear: len {} cap {}", buf.len(), buf.capacity());
    buf.shrink_to_fit(); // gives the memory back
    println!("after shrink_to_fit: len {} cap {}", buf.len(), buf.capacity());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s04_reserve_clear_shrink`

```text
reserve: 6  reserve_exact: 4
after clear: len 0 cap 64
after shrink_to_fit: len 0 cap 0
```

`reserve` keeps the doubling policy, so a loop of `reserve(1); push(x)` stays amortized O(1). `reserve_exact` asks for exactly what you name, so the same loop with `reserve_exact(1)` reallocates on every push: use it only when you know the final size. `clear` keeps the buffer, which is the basis of buffer reuse: one `String` or `Vec` that lives outside the loop and is cleared at the top of each iteration, instead of a new one per iteration. `BufRead::read_line` appends to a `String` you pass in for exactly this reason; exercise 5 builds a line reader on it.

**Quiz:** What does this print?

```rust
fn main() {
    let mut names: Vec<String> = Vec::with_capacity(100);
    names.push("ferris".to_string());
    names.clear();
    println!("{} {}", names.len(), names.capacity());
}
```

- **A.** `0 0`
- **B.** `0 100`
- **C.** `0 1`

<details>
<summary>Answer</summary>

**B.** `0 100`

`clear` drops the elements (here, it frees the one `String`'s own buffer) but documents that it has no effect on the vector's allocated capacity. Call `shrink_to_fit` or `shrink_to` when you want the memory back.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s04_clear_capacity`

</details>

**Quiz:** How many of these three lines allocate on the heap?

```rust
let a = String::new();
let b: Vec<u64> = Vec::with_capacity(0);
let c = String::from("");
```

- **A.** None of them.
- **B.** One: `String::from` always copies into a new buffer.
- **C.** All three, but the allocations are tiny.

<details>
<summary>Answer</summary>

**A.** None of them.

Empty strings and vectors use a dangling, well-aligned pointer and capacity 0; the first allocation happens when something is pushed. That makes `Vec::new()` and `String::new()` free to call, even in a `const`. The example prints `0 0 0`.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s04_empty_no_alloc`

</details>

### Box\<[T]\>, Box\<str\> and Rc\<str\>

A collection that is built once and then only read does not need spare capacity, or the capacity field:

```rust
use std::rc::Rc;

fn main() {
    let mut v = Vec::with_capacity(10);
    v.extend([1u32, 2, 3]);
    println!("{} {}", v.len(), v.capacity());

    // into_boxed_slice drops the spare capacity (one reallocation here).
    let frozen: Box<[u32]> = v.into_boxed_slice();
    println!("{}", frozen.len());

    println!("Vec<u32> {}  Box<[u32]> {}", size_of::<Vec<u32>>(), size_of::<Box<[u32]>>());
    println!("String {}  Box<str> {}  Rc<str> {}", size_of::<String>(), size_of::<Box<str>>(), size_of::<Rc<str>>());

    // Many owners of one immutable string: clone the Rc, not the text.
    let name: Rc<str> = Rc::from("a long, shared, never-changing name");
    let copies: Vec<Rc<str>> = (0..3).map(|_| Rc::clone(&name)).collect();
    println!("{} {}", copies.len(), Rc::strong_count(&name));
}
```

▶ Run: `cargo run -p advanced-12-performance --example s04_boxed_slice`

```text
3 10
3
Vec<u32> 24  Box<[u32]> 16
String 24  Box<str> 16  Rc<str> 16
3 4
```

Saving 8 bytes per value matters when you have millions of them, for example the strings in a large in-memory index. `Rc<str>` (or `Arc<str>`) makes cloning a refcount bump instead of a copy of the text.

### Avoiding owned values you do not need

Most needless allocations come from creating owned values that are used once and dropped. The habits that matter most:

- Take `&str` and `&[T]` parameters. A function that takes `String` forces callers who keep their value to `.clone()` it.
- Use `write!` into an existing `String` (it implements `std::fmt::Write`) instead of `format!`, which always returns a new `String`.
- Clone at the point where you need ownership, not earlier "to be safe".
- Do not `collect()` just to iterate again or to call `.len()`. Iterator adapters are lazy (see [Closures and iterators](../04-closures-iterators/README.md)); `count`, `sum`, `any` and `for` loops consume them without a buffer.
- Return borrowed data or `Cow` when most inputs need no change (see `Cow` in [Smart pointers](../05-smart-pointers/README.md)).

### The small-string idea

Many strings in real programs are short: identifiers, keys, tags. A small-string type stores those inline in the value and only allocates for long ones:

```rust
// Short strings live inside the value; long ones go to the heap.
enum SmallStr {
    Inline { len: u8, buf: [u8; 22] },
    Heap(Box<str>),
}

impl SmallStr {
    fn new(s: &str) -> SmallStr {
        if s.len() <= 22 {
            let mut buf = [0u8; 22];
            buf[..s.len()].copy_from_slice(s.as_bytes());
            SmallStr::Inline { len: s.len() as u8, buf }
        } else {
            SmallStr::Heap(s.into())
        }
    }

    fn as_str(&self) -> &str {
        match self {
            // Only valid UTF-8 from a &str is ever copied in.
            SmallStr::Inline { len, buf } => std::str::from_utf8(&buf[..*len as usize]).unwrap(),
            SmallStr::Heap(s) => s,
        }
    }

    fn is_inline(&self) -> bool {
        matches!(self, SmallStr::Inline { .. })
    }
}

fn main() {
    println!("{}", size_of::<SmallStr>());
    for s in ["ferris", "a string that is longer than twenty-two bytes"] {
        let small = SmallStr::new(s);
        println!("{} {}", small.is_inline(), small.as_str());
    }
}
```

▶ Run: `cargo run -p advanced-12-performance --example s04_small_string`

```text
24
true ferris
false a string that is longer than twenty-two bytes
```

The whole type is 24 bytes, the size of a `String`, and strings up to 22 bytes never touch the allocator. With a 23-byte buffer the inline variant would take all 24 bytes and the tag would push the enum to 32. Production crates such as [`smol_str`](https://docs.rs/smol_str) and [`compact_str`](https://docs.rs/compact_str) squeeze in a few more bytes with unsafe tricks; the same idea for vectors is [`smallvec`](https://docs.rs/smallvec). Measure before you adopt one: the inline check adds a branch to every access.

### Pitfalls

- `Box::new([0u8; N])` with a large `N` builds the array on the stack first (see the pitfalls of [Smart pointers](../05-smart-pointers/README.md)). Use `vec![0u8; n].into_boxed_slice()`.
- `shrink_to_fit` itself reallocates and copies. Calling it in a loop that refills the vector throws away the buffer you meant to reuse.
- A reused buffer keeps its peak capacity forever. If one input is huge and the rest are small, shrink it occasionally (`shrink_to(limit)`).

<a id="s5"></a>

## Counting allocations with a global allocator

Guessing allocation counts is unreliable; counting them is easy. `#[global_allocator]` replaces the allocator for the whole program with any type that implements `GlobalAlloc`. A wrapper around `std::alloc::System` that bumps an atomic counter is enough. The trait is `unsafe` to implement because the allocator promises to return valid memory; forwarding to `System` keeps that promise (see [Unsafe Rust and FFI](../09-unsafe-ffi/README.md) for the rules).

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        // SAFETY: we forward the caller's contract unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr came from System.alloc or System.realloc with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed); // count a regrow as an allocation too
        // SAFETY: as for dealloc, plus the caller's new_size contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Runs f and returns how many allocations it made, plus its result.
fn count<T>(f: impl FnOnce() -> T) -> (usize, T) {
    let before = ALLOCS.load(Relaxed);
    let out = f();
    (ALLOCS.load(Relaxed) - before, out)
}
```

▶ The first half of [examples/s05_counting_allocator.rs](examples/s05_counting_allocator.rs); the run command is under the second half.

The allocator must not allocate itself (that would recurse), which is why the counter is a plain atomic. Each closure returns the value it built, so an optimized build cannot discard the work, and the printing happens outside `count`, because the first `println!` allocates stdout's buffer. The rest of the program measures the patterns from section 4:

```rust
fn main() {
    let (n, _) = count(|| { let mut v = Vec::new(); for i in 0..1000 { v.push(i); } v });
    println!("push 1000 into Vec::new():   {n}");
    let (n, _) = count(|| { let mut v = Vec::with_capacity(1000); for i in 0..1000 { v.push(i); } v });
    println!("push 1000 with_capacity:     {n}");
    let (n, _) = count(|| (0..1000).collect::<Vec<i32>>());
    println!("collect a range:             {n}");

    let words = ["alpha", "beta", "gamma", "delta"];
    let (n, _) = count(|| { let mut s = String::new(); for w in words { s = format!("{s}{w} "); } s });
    println!("format! in a loop:           {n}");
    let (n, _) = count(|| { let mut s = String::new(); for w in words { s.push_str(w); s.push(' '); } s });
    println!("push_str in a loop:          {n}");
    let (n, _) = count(|| words.join(" "));
    println!("join:                        {n}");

    let text = "a b\nc d e\nf\n".repeat(100); // 300 lines, 600 words
    let (n, words_seen) = count(|| {
        text.lines().map(|l| l.split(' ').map(str::to_string).collect::<Vec<_>>().len()).sum::<usize>()
    });
    println!("split, to_string, collect:   {n} ({words_seen} words)");
    let (n, words_seen) = count(|| text.lines().map(|l| l.split(' ').count()).sum::<usize>());
    println!("split and count:             {n} ({words_seen} words)");
}
```

▶ Run: `cargo run -p advanced-12-performance --example s05_counting_allocator`

```text
push 1000 into Vec::new():   9
push 1000 with_capacity:     1
collect a range:             1
format! in a loop:           7
push_str in a loop:          3
join:                        1
split, to_string, collect:   900 (600 words)
split and count:             0 (600 words)
```

These counts are the same in debug and release builds on the pinned toolchain, because they come from the library's growth policy, not from the optimizer. What they show:

- 1000 pushes into `Vec::new()` cost 9 allocations (4, 8, 16, ..., 1024); `with_capacity` costs 1.
- `collect` from a range allocates once: the range reports its exact length through `size_hint`, so `collect` sizes the vector up front.
- `format!` in a loop builds a fresh `String` every time; `push_str` into one `String` grows it 3 times; `join` computes the total length first and allocates once.
- Turning every word into a `String` and collecting each line costs one allocation per word plus one per line: 900. Counting the words costs nothing.

A test can assert counts like these, so a change that adds an allocation to a hot path fails CI. The exercise tests in [`tests/exercises.rs`](tests/exercises.rs) do that with a thread-local counter, because the test harness runs tests on several threads at once. For real programs, heap profilers show where allocations come from: [`dhat`](https://docs.rs/dhat) works as a global allocator like the one above, and `heaptrack` or Valgrind's DHAT tool need no code changes.

**Quiz:** With the same counting allocator, what does this print?

```rust
let (n, evens) = count(|| (0..1000).filter(|x| x % 2 == 0).collect::<Vec<i32>>());
println!("{} {n}", evens.len());
```

- **A.** `500 1`: `collect` sizes the vector up front, as for the plain range.
- **B.** `500 8`
- **C.** `500 500`: one allocation per element.

<details>
<summary>Answer</summary>

**B.** `500 8`

`filter` cannot know how many items will pass, so its `size_hint` has a lower bound of 0 and `collect` has to grow: it starts at 4 elements and doubles up to 512, which is 1 allocation and 7 reallocations. When you know a bound, `Vec::with_capacity(n)` followed by `extend` avoids the regrowth.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s05_filter_collect`

</details>

### Pitfalls

- A `#[global_allocator]` applies to the whole binary, including every dependency. Keep the wrapper trivial: no locks, no logging, no allocation.
- Counting with a global atomic in a multi-threaded program counts every thread. Use a thread-local counter (a `const`-initialized `Cell<usize>` does not allocate) when you measure one thread.
- Fewer allocations is a proxy, not the goal. An allocation outside the hot loop is irrelevant; time the code before and after (section 8).

<a id="s6"></a>

## Bounds checks, iterators, inline and cold

### Bounds checks

`v[i]` checks `i < v.len()` and panics otherwise. The check is a compare and a well-predicted branch, so it is usually cheap, but it can stop the compiler from vectorizing a loop. The optimizer removes checks it can prove redundant, so the practical skill is writing loops where the proof is easy.

```rust
// Indexing b[i]: the compiler cannot prove i < b.len(), so it checks
// every iteration (and panics if b is shorter).
fn dot_index(a: &[u64], b: &[u64]) -> u64 {
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

// Reslice once: a single check up front, none inside the loop.
fn dot_reslice(a: &[u64], b: &[u64]) -> u64 {
    let b = &b[..a.len()];
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

// zip stops at the shorter slice: no index, no check, no panic path.
fn dot_zip(a: &[u64], b: &[u64]) -> u64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn main() {
    let a: Vec<u64> = (1..=1000).collect();
    let b: Vec<u64> = (1..=1000).rev().collect();
    println!("{}", dot_index(&a, &b));
    println!("{}", dot_reslice(&a, &b));
    println!("{}", dot_zip(&a, &b));
}
```

▶ Run: `cargo run -p advanced-12-performance --example s06_bounds_checks` (all three print 167167000)

What the optimized code looks like (checked by hand in the generated assembly, rustc 1.97 `-O`, x86_64): `dot_index` keeps a call to `panic_bounds_check` for `b[i]`; the `a[i]` check is gone, because the loop runs over `0..a.len()`. `dot_reslice` has one length check before the loop and none inside it. `dot_zip` has no panic path at all. The same trick works for a loop bound that is not a slice length: `assert!(n <= a.len());` before `for i in 0..n { a[i] }` replaced the per-iteration bounds check with the single assert.

The three are not interchangeable when the lengths differ: indexing panics, reslicing panics before the loop starts, and `zip` silently stops at the shorter input. Pick the behaviour you want first, then the fastest way to get it. `get_unchecked` removes the check at the price of an `unsafe` block and a proof you write yourself; it is rarely needed once the loop is shaped like the ones above.

**Quiz:** What does this program do?

```rust
fn dot_index(a: &[u64], b: &[u64]) -> u64 {
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

fn main() {
    println!("{}", dot_index(&[1, 2, 3], &[1, 2]));
}
```

- **A.** Prints `5`, like the `zip` version.
- **B.** Panics with `index out of bounds: the len is 2 but the index is 2`.
- **C.** Reads past the end of `b` and prints an unpredictable number.

<details>
<summary>Answer</summary>

**B.** Panics with `index out of bounds: the len is 2 but the index is 2`.

That panic is the bounds check doing its job, in debug and release builds alike. C cannot happen in safe Rust. A is what `dot_zip` returns for the same inputs, which is why replacing indexing with `zip` is a behaviour change, not only an optimization.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s06_index_vs_zip` (exits with status 101)

</details>

### #[inline], #[cold] and cold\_path

```rust
use std::hint::cold_path;

// Small and called from other crates in a real library: make the body
// available for cross-crate inlining.
#[inline]
pub fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

// The error path: keep it out of line and tell the optimizer it is rare.
#[cold]
#[inline(never)]
fn bad_byte(pos: usize, b: u8) -> String {
    format!("unexpected byte {b:#04x} at {pos}")
}

fn parse_u32(s: &str) -> Result<u32, String> {
    let mut n: u32 = 0;
    for (pos, &b) in s.as_bytes().iter().enumerate() {
        if !is_digit(b) {
            return Err(bad_byte(pos, b));
        }
        n = match n.checked_mul(10).and_then(|n| n.checked_add(u32::from(b - b'0'))) {
            Some(n) => n,
            None => {
                cold_path(); // a hint for this one branch
                return Err("overflow".to_string());
            }
        };
    }
    Ok(n)
}

fn main() {
    println!("{:?}", parse_u32("4096"));
    println!("{:?}", parse_u32("40x6"));
    println!("{:?}", parse_u32("99999999999"));
}
```

▶ Run: `cargo run -p advanced-12-performance --example s06_cold_inline`

```text
Ok(4096)
Err("unexpected byte 0x78 at 2")
Err("overflow")
```

What each attribute means:

- **`#[inline]`** does not force inlining. A non-generic function is normally compiled once, in its own crate, and other crates can only call it. `#[inline]` also puts its body into the crate metadata, so callers in other crates can inline it if the optimizer judges it worthwhile. Inside one crate it is only a mild hint. Generic functions do not need it: they are instantiated in the calling crate anyway. Recent compilers also make very small functions available across crates automatically, and `lto` (section 8) inlines across crates at link time.
- **`#[inline(always)]`** and **`#[inline(never)]`** are stronger hints. `always` can bloat code and slow it down; reach for it only with a benchmark that shows a win.
- **`#[cold]`** says a function is rarely called. Branches that lead to a call of it are treated as unlikely, so the optimizer lays out and tunes the common path first. Panics and `unwrap` failures already go through cold paths in the standard library. Pairing `#[cold]` with `#[inline(never)]` keeps a bulky error path (here, `format!`) out of the hot loop's code.
- **`std::hint::cold_path()`** marks one branch as unlikely without moving code into a function.

**Quiz:** Which statement about `#[inline]` on a public, non-generic library function is true?

- **A.** It guarantees the function is inlined at every call site.
- **B.** It makes the body available to other crates, so their calls can be inlined if the optimizer decides to.
- **C.** It is required on generic functions, or they cannot be called from other crates.

<details>
<summary>Answer</summary>

**B.** It makes the body available to other crates, so their calls can be inlined if the optimizer decides to.

`#[inline]` is a hint plus a change in where code is generated. Not even `#[inline(always)]` is a hard guarantee. Generic functions are instantiated in the crate that uses them, so they are inlinable across crates without any attribute.

</details>

### Pitfalls

- Sprinkling `#[inline]` everywhere increases compile times and code size, and can make hot loops slower by pushing code out of the instruction cache. Add it to small functions on hot paths that cross a crate boundary.
- Debug builds keep every bounds check and overflow check and inline almost nothing. A loop that is 30 times slower in `cargo run` than in `cargo run --release` is normal; never draw performance conclusions from a debug build.

<a id="s7"></a>

## Data layout and cache locality

Memory moves between RAM and the CPU in cache lines of 64 bytes on x86_64 (and most ARM cores; Apple's M-series use 128). A loop that touches one field of each element still pulls in whole lines, so the useful fraction of every line it loads decides how fast it can go once the data no longer fits in cache.

### Array of structs versus struct of arrays

```rust
#[derive(Clone, Copy)]
struct Particle {
    pos: [f32; 3],
    vel: [f32; 3],
    mass: f32,
    alive: bool,
}

// Array of structs: the loop wants 5 bytes per particle but pulls in all 32.
fn alive_mass_aos(ps: &[Particle]) -> f32 {
    ps.iter().filter(|p| p.alive).map(|p| p.mass).sum()
}

// Struct of arrays: the loop streams through two dense columns.
struct Particles {
    pos: Vec<[f32; 3]>,
    vel: Vec<[f32; 3]>,
    mass: Vec<f32>,
    alive: Vec<bool>,
}

fn alive_mass_soa(ps: &Particles) -> f32 {
    ps.mass.iter().zip(&ps.alive).filter(|&(_, &a)| a).map(|(&m, _)| m).sum()
}

fn main() {
    let aos: Vec<Particle> = (0..1000)
        .map(|i| Particle { pos: [0.0; 3], vel: [1.0; 3], mass: 2.0, alive: i % 4 != 0 })
        .collect();
    let soa = Particles {
        pos: aos.iter().map(|p| p.pos).collect(),
        vel: aos.iter().map(|p| p.vel).collect(),
        mass: aos.iter().map(|p| p.mass).collect(),
        alive: aos.iter().map(|p| p.alive).collect(),
    };
    println!("Particle is {} bytes", size_of::<Particle>());
    println!("{} {}", alive_mass_aos(&aos), alive_mass_soa(&soa));
    println!("{} {}", soa.pos.len(), soa.vel.len());
}
```

▶ Run: `cargo run -p advanced-12-performance --example s07_aos_vs_soa`

```text
Particle is 32 bytes
1500 1500
1000 1000
```

Both functions compute the same answer. The struct-of-arrays version reads 5 bytes per particle instead of 32, and the dense `f32` column is also what SIMD instructions want. The cost is in the code: adding a particle means pushing to four vectors, and keeping them the same length is now your invariant (exercise 4). A struct of arrays wins when hot loops read a few fields of many elements; an array of structs wins when code works on whole elements one at a time.

Two lighter versions of the same idea:

- **Hot/cold splitting:** keep the fields every loop reads in the main struct and move rarely used ones (a description, debug info) behind a `Box` or into a parallel `Vec`, so the hot struct shrinks.
- **Indices instead of pointers:** a `Vec<Node>` with `u32` child indices is denser than a tree of `Box<Node>`, keeps nodes next to each other in memory, and avoids one allocation per node (the [Visitor](../../03-patterns/09-visitor/README.md) lesson mentions this arena layout).

**Quiz:** There are 1,000,000 particles. Roughly how many 64-byte cache lines does the struct-of-arrays loop pull in, reading `mass` (an `f32`) and `alive` (a `bool`) for every particle? The array-of-structs loop pulls in 500,000.

- **A.** 500,000: the same data has to be read either way.
- **B.** 78,125
- **C.** 62,500

<details>
<summary>Answer</summary>

**B.** 78,125

The `mass` column is 4,000,000 bytes, or 62,500 lines, and the `alive` column is 1,000,000 bytes, or 15,625 lines. The array-of-structs loop moves 32,000,000 bytes to use 5,000,000 of them. C forgets the `alive` column.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s07_cache_lines` (prints the arithmetic from `size_of`)

</details>

### False sharing

Caches keep lines coherent between cores: when one core writes to a line, other cores' copies of that line are invalidated. Two threads that write to different variables in the same line therefore slow each other down as if they shared one variable. That is what the `#[repr(align(64))]` counter in section 2 avoids. [`crossbeam_utils::CachePadded`](https://docs.rs/crossbeam-utils/latest/crossbeam_utils/struct.CachePadded.html) picks the padding per target (it uses 128 bytes on x86_64, because those CPUs prefetch adjacent lines in pairs). Atomics and threads themselves are covered in [Fearless concurrency](../06-concurrency/README.md).

**Quiz:** Four threads each increment their own element of a `[AtomicU64; 4]` a million times with `Relaxed` ordering. It is much slower than one thread doing the same work. What is the most likely cause?

- **A.** Atomic operations take a global lock, so the threads run one at a time.
- **B.** The four 8-byte counters share one cache line, so every increment invalidates the line in the other cores.
- **C.** `Relaxed` ordering inserts a full memory fence after each increment.

<details>
<summary>Answer</summary>

**B.** The four 8-byte counters share one cache line, so every increment invalidates the line in the other cores.

That is false sharing: the counters are independent, but the hardware tracks ownership per line, not per variable. Padding each counter to its own line, as `PaddedCounter` does, removes it. A and C are false: an atomic increment on x86_64 is one locked instruction on one cache line, and `Relaxed` adds no fences.

</details>

### Pitfalls

- Struct of arrays makes "give me particle 7" slower and the code more fragile. Convert only the loops a profile says are hot, and keep a function like `get(i)` for the rest.
- A `Vec<Box<T>>` puts every element in its own allocation, scattered across the heap. If `T` is small and sized, a `Vec<T>` is almost always faster to iterate.

<a id="s8"></a>

## Measuring honestly

### black\_box

An optimizing compiler deletes work whose result is unused and precomputes work whose inputs are constant. Both destroy benchmarks. `std::hint::black_box` is an identity function that the optimizer must treat as opaque: it cannot see the value passing through.

```rust
use std::hint::black_box;

fn sum_of_squares(n: u64) -> u64 {
    (1..=n).map(|x| x * x).sum()
}

fn main() {
    // Without black_box, an optimized build may compute this at compile time
    // and a timing loop around it would measure nothing.
    // black_box(input): the optimizer must treat the input as unknown.
    // black_box(output): it must assume the result is used.
    let result = black_box(sum_of_squares(black_box(1000)));
    println!("{result}");
}
```

▶ Run: `cargo run -p advanced-12-performance --example s08_black_box` (prints 333833500)

The docs call it best effort: it is a hint, not a guarantee, and it must not be relied on for correctness, only for benchmarks.

### A tiny benchmark harness

```rust
use std::hint::black_box;
use std::time::{Duration, Instant};

/// Times `f` and prints the median time per call over several samples.
fn bench<T>(name: &str, iters: u32, mut f: impl FnMut() -> T) -> Duration {
    // Warm up caches, the branch predictor and the CPU clock.
    for _ in 0..iters / 10 {
        black_box(f());
    }
    let mut samples: Vec<Duration> = (0..11)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..iters {
                black_box(f());
            }
            start.elapsed() / iters
        })
        .collect();
    samples.sort();
    let (min, median, max) = (samples[0], samples[5], samples[10]);
    println!("{name:<12} median {median:>10.2?}  (min {min:.2?}, max {max:.2?})");
    median
}

fn dot_index(a: &[u64], b: &[u64]) -> u64 {
    let mut sum = 0u64;
    for i in 0..a.len() {
        sum = sum.wrapping_add(a[i].wrapping_mul(b[i]));
    }
    sum
}

fn dot_zip(a: &[u64], b: &[u64]) -> u64 {
    a.iter().zip(b).fold(0u64, |s, (x, y)| s.wrapping_add(x.wrapping_mul(*y)))
}

fn main() {
    let a: Vec<u64> = (0..10_000).collect();
    let b: Vec<u64> = (0..10_000).rev().collect();
    // black_box the inputs too, or the compiler may specialise for these exact slices.
    bench("dot_index", 2_000, || dot_index(black_box(&a), black_box(&b)));
    bench("dot_zip", 2_000, || dot_zip(black_box(&a), black_box(&b)));
}
```

▶ Build: `cargo run --release -p advanced-12-performance --example s08_bench_harness` (the checker only compiles it, because the numbers depend on the machine)

The rules this harness follows, and every benchmark should:

- **Release builds only.** `--release`, or the numbers mean nothing.
- **Warm up**, then take several samples and report the median, plus the spread. One run is noise.
- **Hide inputs and outputs** with `black_box`, so the measured work cannot be constant-folded or deleted.
- **Measure enough work** per sample that `Instant`'s resolution and the loop overhead do not dominate.
- **Keep the machine quiet:** close other programs, plug in the laptop, and repeat runs before you believe a difference under about 5 percent.

On the machine this lesson was written on, the two functions above came out within noise of each other: the bounds check in `dot_index` is perfectly predicted. That is a typical result, and the reason to measure before rewriting.

For anything you keep, use a real harness with statistics and regression tracking: [`criterion`](https://docs.rs/criterion) or [`divan`](https://docs.rs/divan), run with `cargo bench`.

### Release profile knobs

Profiles live in the workspace root `Cargo.toml` (Cargo ignores them in member packages):

```toml
[profile.release]
opt-level = 3            # the default for release; "s" or "z" optimize for size
lto = "fat"              # link-time optimization across all crates ("thin" is faster to build)
codegen-units = 1        # one unit per crate: slower builds, more inlining (release default: 16)
panic = "abort"          # no unwinding: smaller and slightly faster, but catch_unwind stops working
debug = "line-tables-only"  # keep enough debug info for profilers to show source lines
# cargo bench uses the bench profile, which inherits these settings from release
```

- `lto` and `codegen-units = 1` often give a few percent, sometimes much more for code split across many small crates, at a large cost in build time.
- `panic = "abort"` changes behaviour: a panic kills the process immediately and destructors do not run. Tests and benchmarks ignore this setting and always unwind.
- `RUSTFLAGS="-C target-cpu=native"` lets the compiler use every instruction your CPU has (AVX2, for example), but the binary may crash on older CPUs. Use it for programs you run where you build them.

### Profilers

Find the hot spot before optimizing anything:

- [`perf`](https://perfwiki.github.io/main/) (Linux): `perf record --call-graph dwarf ./target/release/app`, then `perf report`. Build with debug line tables so it can show source lines.
- [`cargo flamegraph`](https://github.com/flamegraph-rs/flamegraph): runs `perf` (or DTrace on macOS) and draws a flame graph, where wide boxes are where the time goes.
- [`cargo-bloat`](https://github.com/RazrFalcon/cargo-bloat): which functions and crates take space in the binary, useful when generic code or `#[inline(always)]` blows up code size.
- [`cargo-show-asm`](https://github.com/pacak/cargo-show-asm) (`cargo asm`): the assembly for one function, which is how you confirm a bounds check is gone.

**Quiz:** You time `for _ in 0..1_000_000 { sum_of_squares(1000); }` in a release build, without `black_box`, and get 0 ns per iteration. What is the most likely explanation?

- **A.** The CPU computes `sum_of_squares(1000)` in under a nanosecond.
- **B.** The optimizer saw that the result is unused and the input is constant, and removed the calls.
- **C.** `Instant` cannot measure anything shorter than a millisecond.

<details>
<summary>Answer</summary>

**B.** The optimizer saw that the result is unused and the input is constant, and removed the calls.

The function has no side effects, so its calls can be deleted, and the loop with them. Wrap the argument and the result in `black_box`, as the harness does. `Instant` uses a nanosecond-resolution monotonic clock on Linux, so C is not the problem, and the sum of 1000 squares takes many instructions.

</details>

### Pitfalls

- Microbenchmarks run with hot caches and perfectly trained branch predictors. A function that is fast in a loop of a million identical calls can be slow in a real program where its data is cold. Confirm wins with a profile of the real workload.
- Comparing two versions in one process favours whichever runs second (warmer caches, higher CPU clock). Alternate them, or run each in its own process.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Work in [`src/exercises.rs`](src/exercises.rs), where each function and method is a `todo!()`, and check your work with:

```sh
cargo test -p advanced-12-performance                       # your code: fails until you replace every todo!()
cargo test -p advanced-12-performance --features solutions  # the reference solutions in src/solutions.rs
```

The tests in [`tests/exercises.rs`](tests/exercises.rs) install a counting global allocator like the one in section 5 (with a per-thread counter), so exercises 4 and 5 are checked for allocation counts as well as results. Try each exercise before opening the solution.

### 1. repr(C) layout by hand [Level 1]

Write `repr_c_layout(fields: &[(usize, usize)]) -> (usize, usize)`. Each field is `(size, align)` in declaration order; return the `(size, align)` of a `#[repr(C)]` struct with those fields. An empty struct is `(0, 1)`. For `[(1, 1), (4, 4), (2, 2)]` (a `u8`, a `u32`, a `u16`) the answer is `(12, 4)`, matching `InOrder` in section 2.

<details>
<summary>Hint</summary>

Keep a running offset. Before placing each field, round the offset up to the field's alignment; `usize::next_multiple_of` does that. At the end, round the total up to the largest alignment you saw.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn repr_c_layout(fields: &[(usize, usize)]) -> (usize, usize) {
    let mut offset: usize = 0;
    let mut align: usize = 1;
    for &(size, field_align) in fields {
        // Pad up to the field's alignment, then place it.
        offset = offset.next_multiple_of(field_align);
        offset += size;
        align = align.max(field_align);
    }
    // The size of a type is always a multiple of its alignment.
    (offset.next_multiple_of(align), align)
}
```

▶ Checked by `cargo test -p advanced-12-performance --features solutions` ([src/solutions.rs](src/solutions.rs))

The trailing rounding is the part people forget: `[(8, 8), (1, 1)]` holds 9 bytes but is 16, so that the second element of an array starts 8-aligned. One test compares the result with `size_of` of a real `#[repr(C)]` struct.

</details>

### 2. The best field order [Level 2]

Write `optimal_layout(fields)`, returning the `(size, align)` of the best order of the same fields. Every size is a multiple of its alignment, as for every Rust type. `[(1, 1), (4, 4), (2, 2)]` gives `(8, 4)`.

<details>
<summary>Hint</summary>

You do not need to try every permutation. Sort by alignment, largest first, and reuse exercise 1. Why is that optimal? After placing fields of alignment 8, the offset is a multiple of 8, so it is also a multiple of every smaller power of two that comes next.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::cmp::Reverse;

pub fn optimal_layout(fields: &[(usize, usize)]) -> (usize, usize) {
    let mut sorted = fields.to_vec();
    // Largest alignment first. Every size is a multiple of its own alignment,
    // so each offset stays a multiple of every alignment that follows.
    sorted.sort_by_key(|&(_, align)| Reverse(align));
    repr_c_layout(&sorted)
}
```

▶ Checked by `cargo test -p advanced-12-performance --features solutions` ([src/solutions.rs](src/solutions.rs))

With this order no padding is needed between fields, so the size is the sum of the sizes rounded up to the largest alignment, which is the smallest any order can reach. A test compares it with `size_of` of a `repr(Rust)` struct, where rustc made the same choice.

</details>

### 3. Box the large variant [Level 2]

`Event` in `src/exercises.rs` has a `Frame([u8; 1024])` variant, so every event takes over 1 KiB (the stub carries `#[allow(clippy::large_enum_variant)]` to keep Clippy quiet). Change the representation so that `size_of::<Event>()` and `size_of::<Option<Event>>()` are at most 16 bytes on a 64-bit target, remove the `allow`, and implement the constructors `key`, `resize` and `frame` and the method `byte_len` (the UTF-8 length of a key, 4 for a resize, 1024 for a frame). The tests only use the constructors, so the representation is yours to change.

<details>
<summary>Hint</summary>

`Box<[u8; 1024]>` is one pointer. `Box::new(pixels)` moves the array to the heap; 1 KiB is small enough that building it on the stack first is fine. `char::len_utf8` gives the length of a key.

</details>

<details>
<summary>Show solution</summary>

```rust
pub enum Event {
    Key(char),
    Resize { w: u16, h: u16 },
    Frame(Box<[u8; 1024]>),
}

impl Event {
    pub fn key(c: char) -> Event {
        Event::Key(c)
    }

    pub fn resize(w: u16, h: u16) -> Event {
        Event::Resize { w, h }
    }

    pub fn frame(pixels: [u8; 1024]) -> Event {
        Event::Frame(Box::new(pixels))
    }

    pub fn byte_len(&self) -> usize {
        match self {
            Event::Key(c) => c.len_utf8(),
            Event::Resize { .. } => 4,
            Event::Frame(pixels) => pixels.len(),
        }
    }
}
```

▶ Checked by `cargo test -p advanced-12-performance --features solutions` ([src/solutions.rs](src/solutions.rs))

The boxed `Event` is 16 bytes: an 8-byte pointer and a tag, padded to 8. `Option<Event>` stays 16 because the tag has unused values left for `None`. A `Vec` of a hundred resize events now takes 1.6 KB instead of about 100 KB.

</details>

### 4. Struct of arrays [Level 3]

Implement the `Particles` methods in `src/exercises.rs`: `from_aos(&[Particle])` splits a slice into four columns, allocating each column exactly once (the test counts: 4 allocations for 1000 particles); `len`, `is_empty`; `get(i)` rebuilds particle `i` or returns `None`; `alive_mass` sums the mass of live particles reading only the `mass` and `alive` columns; `step(dt)` adds `vel * dt` to `pos` for live particles only. The `Particle` and `Particles` structs are given in the stub; the solution below shows only the methods.

<details>
<summary>Hint</summary>

`Vec::with_capacity(n)` for each column, then one pass that pushes into all four. For `get`, `?` on `Option` keeps it short. For `alive_mass` and `step`, `zip` the columns you need; it also removes the bounds checks.

</details>

<details>
<summary>Show solution</summary>

```rust
impl Particles {
    pub fn from_aos(particles: &[Particle]) -> Particles {
        let n = particles.len();
        let mut out = Particles {
            pos: Vec::with_capacity(n),
            vel: Vec::with_capacity(n),
            mass: Vec::with_capacity(n),
            alive: Vec::with_capacity(n),
        };
        for p in particles {
            out.pos.push(p.pos);
            out.vel.push(p.vel);
            out.mass.push(p.mass);
            out.alive.push(p.alive);
        }
        out
    }

    pub fn len(&self) -> usize {
        self.mass.len()
    }

    pub fn is_empty(&self) -> bool {
        self.mass.is_empty()
    }

    pub fn get(&self, i: usize) -> Option<Particle> {
        Some(Particle {
            pos: *self.pos.get(i)?,
            vel: *self.vel.get(i)?,
            mass: *self.mass.get(i)?,
            alive: *self.alive.get(i)?,
        })
    }

    /// Reads only the `mass` and `alive` columns.
    pub fn alive_mass(&self) -> f32 {
        self.mass
            .iter()
            .zip(&self.alive)
            .filter(|&(_, &alive)| alive)
            .map(|(&m, _)| m)
            .sum()
    }

    /// Moves every live particle by `vel * dt`.
    pub fn step(&mut self, dt: f32) {
        for ((pos, vel), &alive) in self.pos.iter_mut().zip(&self.vel).zip(&self.alive) {
            if alive {
                for (p, v) in pos.iter_mut().zip(vel) {
                    *p += v * dt;
                }
            }
        }
    }
}
```

▶ Checked by `cargo test -p advanced-12-performance --features solutions` ([src/solutions.rs](src/solutions.rs))

Four `with_capacity` calls are the only allocations, however many particles there are. Collecting each column with `particles.iter().map(..).collect()` also allocates exactly once per column (a slice iterator knows its length), at the cost of four passes over the input instead of one.

</details>

### 5. A line reader that does not allocate per line [Level 4]

Implement `LineReader<R: BufRead>` with `new`, `next_line(&mut self) -> io::Result<Option<&str>>` and `capacity`, and then `word_counts(reader)`, which returns the number of whitespace-separated words on each line. `next_line` returns each line without its `"\n"` or `"\r\n"`, like `BufRead::lines`, but reuses one `String`. Once the buffer has grown for a long line, reading 1000 short lines must make zero allocations (a test counts them) and leave `capacity()` unchanged.

<details>
<summary>Hint</summary>

`clear()` the buffer, then `read_line` into it; it returns `Ok(0)` at the end of input. The returned `&str` borrows `self`, so the caller has to finish with one line before asking for the next; that is what makes reuse possible, and why this cannot be an `Iterator` (whose items cannot borrow from the iterator). Strip `'\n'` first and only then `'\r'`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::io::{self, BufRead};

pub struct LineReader<R> {
    reader: R,
    buf: String,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(reader: R) -> LineReader<R> {
        LineReader {
            reader,
            buf: String::new(),
        }
    }

    pub fn next_line(&mut self) -> io::Result<Option<&str>> {
        // clear() keeps the capacity, so short lines after a long one
        // need no new allocation.
        self.buf.clear();
        if self.reader.read_line(&mut self.buf)? == 0 {
            return Ok(None);
        }
        // Strip "\n" or "\r\n", like BufRead::lines.
        let line = match self.buf.strip_suffix('\n') {
            Some(rest) => rest.strip_suffix('\r').unwrap_or(rest),
            None => &self.buf,
        };
        Ok(Some(line))
    }

    pub fn capacity(&self) -> usize {
        self.buf.capacity()
    }
}

pub fn word_counts<R: BufRead>(reader: R) -> io::Result<Vec<usize>> {
    let mut lines = LineReader::new(reader);
    let mut counts = Vec::new();
    while let Some(line) = lines.next_line()? {
        counts.push(line.split_whitespace().count());
    }
    Ok(counts)
}
```

▶ Checked by `cargo test -p advanced-12-performance --features solutions` ([src/solutions.rs](src/solutions.rs))

`BufRead::lines()` would be simpler, but it returns a new `String` for every line: for 1000 lines, at least 1000 allocations. Here the only allocations are the buffer's growth to the longest line and the `counts` vector. Counting with `split_whitespace().count()` also avoids collecting the words.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Size and alignment:** size is a multiple of alignment; arrays have no gaps between elements. `size_of_val` for slices, `str` and trait objects. All sizes here assume a 64-bit target.
- **repr(Rust):** unspecified layout, fields reordered to cut padding. **repr(C):** declaration order with C padding; sort fields by alignment yourself. `offset_of!` shows where fields are.
- **repr(packed):** no padding, alignment 1; reading fields by value is fine, references are E0793 (including the implicit one in `println!`). **repr(align(N)):** raise alignment, for cache-line padding. **repr(u8):** a one-byte discriminant. **repr(transparent):** same layout and ABI as the single non-ZST field.
- **Niches:** guaranteed for `&T`, `Box<T>`, `NonNull<T>`, `NonZero*`, `fn` pointers; `bool`, `char`, enums and `String`'s capacity give niches today without a guarantee. Box large enum variants (`clippy::large_enum_variant`).
- **Allocation:** `with_capacity` and `reserve` when you know the size, `clear` to reuse, `into_boxed_slice` or `Box<str>`/`Rc<str>` for frozen data, `&str` parameters, `write!` instead of `format!`, no `collect` just to count.
- **Counting:** a `#[global_allocator]` wrapper around `System` with an atomic (or thread-local) counter turns allocation counts into test assertions.
- **CPU:** iterators and `zip` avoid bounds checks; reslice or `assert!` to hoist them. `#[inline]` enables cross-crate inlining, `#[cold]` and `cold_path` mark rare paths. Struct of arrays for loops over a few fields; pad shared counters to a cache line.
- **Measuring:** release builds, `black_box` on inputs and outputs, warm-up and medians, `criterion` or `divan` for real benchmarks, `perf` and flame graphs to find the hot spot first.

| Type | Size (64-bit) | Why |
|---|---|---|
| `(u8, u32)` | 8 | 3 bytes of padding |
| `#[repr(C)] { u8, u32, u16 }` | 12 | declaration order; 8 with `repr(Rust)` |
| `#[repr(C, packed)] { u8, u32 }` | 5 | no padding, alignment 1 |
| `#[repr(align(64))] (AtomicU64)` | 64 | one cache line |
| `Option<u32>` / `Option<NonZeroU32>` | 8 / 4 | no niche / zero niche |
| `Option<bool>`, `Option<Option<Option<bool>>>` | 1 | 254 unused byte values |
| `Option<String>`, `enum { Word(String), Number(u32) }` | 24 | capacity niche |
| `enum` with a `[u8; 4096]` variant | 4100 | 16 after boxing the variant |
| `&[T]`, `&str`, `&dyn Trait`, `Box<[T]>`, `Rc<str>` | 16 | pointer plus length or vtable |
| `Vec<T>`, `String` | 24 | pointer, capacity, length |
| `()`, `PhantomData<T>`, `[T; 0]` | 0 | zero-sized |

**Quiz:** Final check. On a 64-bit target, what does this print?

```rust
use std::num::NonZeroU8;

fn main() {
    println!("{}", size_of::<Option<(u32, NonZeroU8)>>());
}
```

- **A.** 8
- **B.** 12
- **C.** 16

<details>
<summary>Answer</summary>

**A.** 8

The tuple holds 5 bytes and is padded to 8 for the `u32`'s alignment. The `NonZeroU8` can never be 0, so `None` is stored as a 0 in that byte and needs no extra tag. B would be the tuple plus a separately aligned tag, and C forgets that the alignment is 4, not 8.

▶ Run: `cargo run -p advanced-12-performance --example quiz_s10_padding_and_niche`

</details>

---

Further reading: [Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html) · [Nomicon: Data representation](https://doc.rust-lang.org/nomicon/data.html) · [Nomicon: Alternative representations](https://doc.rust-lang.org/nomicon/other-reprs.html) · [std::mem](https://doc.rust-lang.org/std/mem/index.html) · [std::option: Representation](https://doc.rust-lang.org/std/option/index.html#representation) · [Vec: Capacity and reallocation](https://doc.rust-lang.org/std/vec/struct.Vec.html#capacity-and-reallocation) · [std::alloc::GlobalAlloc](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html) · [std::hint::black\_box](https://doc.rust-lang.org/std/hint/fn.black_box.html) · [Reference: inline and cold attributes](https://doc.rust-lang.org/reference/attributes/codegen.html) · [Cargo: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) · [Error index: E0793](https://doc.rust-lang.org/error_codes/E0793.html)

[Back to the Advanced Rust overview](../README.md)

[Review: the Rust Basics overview](../../01-basics/README.md)
