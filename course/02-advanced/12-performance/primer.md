# Primer: Memory layout and performance

*This primer gives you a cost model for Rust code: where bytes live, what the CPU does with them, and why Rust exposes layout and allocation instead of hiding them. It also covers the I/O, borrowing and floating-point details the exercises take for granted. The lesson follows.*

## The big picture

Performance work in Rust is mostly about two questions: **how many bytes does the CPU have to touch**, and **how often do you ask the allocator for memory**. Rust makes both visible. A value of type `T` takes exactly `size_of::<T>()` bytes wherever it lives, inline in its parent, with no hidden header. Heap memory only appears when you write a type that owns some (`Box`, `Vec`, `String`, `Rc`). There is no garbage collector to move things around or to pay for later.

That visibility is the point of the lesson. It teaches the rules (size, alignment, padding, niches, growth policies, bounds checks) and how to measure. This primer explains why those rules matter to the hardware, how to picture a value in memory, and why Rust chose to show you all of it.

## Mental model

**Picture memory as cache lines, not bytes.** The CPU never fetches one byte from main memory; it fetches a whole cache line, 64 bytes on x86_64 and most ARM cores (128 on Apple's M-series). A load that hits the L1 cache costs a few cycles; one that goes all the way to main memory costs on the order of a hundred nanoseconds, hundreds of cycles. Hardware prefetchers hide much of that cost when you walk memory in order. So the questions behind every layout decision are: how many of the bytes in each fetched line do I actually use, and is my access pattern predictable?

```text
array of structs: [pos vel mass alive][pos vel mass alive][pos ...
                   ^^^^^^^^^^^^^^^^^^ 32 bytes; a mass-only loop uses 4 of them

struct of arrays: mass:  [m m m m m m m m m m m m m m m m]   one line = 16 masses
                  alive: [a a a a a a a a a a a a a a a a ...]
```

**Picture a value as a fixed-size box that may point elsewhere.** The box's size is known at compile time; anything that can grow lives behind a pointer:

```text
stack (or inline in a parent)          heap
+---------------------------+          +---+---+---+---+---+---+
| Vec<u32>: ptr | cap | len | -------> | 1 | 2 | 3 | . | . | . |   cap = 6, len = 3
+---------------------------+          +---+---+---+---+---+---+
  24 bytes, always

+--------------------------------+
| enum Event: tag | largest variant |   every value is as big as the largest variant
+--------------------------------+
```

Moving a `Vec` copies its 24-byte header, never the buffer. Moving a `[u8; 1024]` copies 1024 bytes. An enum is as large as its largest variant plus its tag, which is why exercise 3 boxes the one huge variant.

**Picture allocation as a function call with a cost.** Each `Box::new`, each `Vec` growth step, each `format!` calls the global allocator: bookkeeping, possibly a lock or a system call, and memory that is usually cold in the cache. The lesson's section "Counting allocations with a global allocator" turns that cost into a number you can assert on.

## Why Rust does it this way

Rust follows the C++ principle of zero-cost abstractions: what you do not use, you do not pay for, and what you do use costs no more than code you would write by hand. In practice that means values inline by default, monomorphized generics, and iterators that compile down to the same loop as indexing.

Compared with other languages:

- **C** must lay out struct fields in declaration order, so the programmer orders fields to avoid padding. Go's compiler also keeps declaration order. Rust's default `repr(Rust)` makes no promise about order, which lets the compiler reorder fields for you (exercise 2 computes what it can achieve), and `#[repr(C)]` restores C's rules when you need them (exercise 1).
- **Java** puts almost every object behind a reference, with a header of typically 12 or 16 bytes on a 64-bit JVM. An array of objects is an array of pointers, so "array of structs" in the C sense does not exist for user types. **Python** boxes even integers. In Rust a `Vec<Particle>` stores the particles themselves, contiguously.
- **Garbage-collected languages** make allocation cheap at the call site and pay later in collection pauses and memory overhead. Rust makes every allocation explicit and frees memory deterministically, so allocation counts are stable enough to test.

The trade-off is that Rust hands you the decisions: whether to box, whether to reserve, whether a type is laid out for the compiler or for C. The lesson's job is to make those decisions informed.

## Before the exercises

**Layouts as numbers (exercises 1 and 2).** The exercises model a field as a `(size, align)` tuple and a struct as a slice of them. `for &(size, align) in fields` destructures each `&(usize, usize)` in the loop pattern itself. `usize::next_multiple_of` (Rust 1.73) rounds an offset up. For exercise 2, `fields.to_vec()` makes an owned copy you can sort, and `sort_by_key(|&(_, align)| Reverse(align))` sorts descending: `std::cmp::Reverse` is a wrapper whose `Ord` is flipped. The tests define throwaway structs under `#[allow(dead_code)]` purely to ask the compiler for `size_of` and `align_of`.

**An enum with a boxed variant (exercise 3).** `Box::new(pixels)` moves the array to the heap. Rust has no guaranteed "construct in place", so the array may be built on the stack first and then copied, which is fine at 1 KiB. Inside `match self`, the binding `Event::Key(c)` gives `c: &char` (match ergonomics), and `c.len_utf8()` auto-derefs. `Event::Resize { .. }` ignores all fields. A `char` is 4 bytes, but only values up to `0x10FFFF` (minus the surrogates) are valid, so the compiler has spare bit patterns, a niche, for tags; the lesson's section on tags and niches shows how that keeps both `Event` and `Option<Event>` at 16 bytes.

**Zipping columns and borrowing fields separately (exercise 4).** `a.iter_mut().zip(&b)` walks two columns in lock step without indexing, so there are no bounds checks to remove. Chaining `zip` twice produces nested tuples, and the closure pattern mirrors them. This only works inside one function body, where the borrow checker can see that `c.pos` and `c.vel` are different places:

```rust
struct Columns {
    pos: Vec<f32>,
    vel: Vec<f32>,
}

fn main() {
    let mut c = Columns { pos: vec![0.0, 10.0], vel: vec![1.0, -2.0] };

    // One field borrowed mutably, another shared: the borrow checker sees two places.
    for (p, v) in c.pos.iter_mut().zip(&c.vel) {
        *p += v * 0.5;
    }
    println!("{:?}", c.pos); // [0.5, 9.0]

    // zip of zip gives nested tuples, and the pattern mirrors them.
    let total: f32 = c.pos.iter()
        .zip(&c.vel)
        .zip([true, false])
        .filter(|&(_, alive)| alive)
        .map(|((p, _v), _alive)| p)
        .sum();
    println!("{total}"); // 0.5
}
```

▶ Run: `cargo run -p advanced-12-performance --example p03_disjoint_field_borrows`

Go through a method instead and the signature `fn pos_mut(&mut self)` borrows **all** of `c`, so the shared borrow of `c.vel` is refused:

```rust
struct Columns {
    pos: Vec<f32>,
    vel: Vec<f32>,
}

impl Columns {
    fn pos_mut(&mut self) -> &mut Vec<f32> {
        &mut self.pos
    }
}

fn main() {
    let mut c = Columns { pos: vec![0.0, 10.0], vel: vec![1.0, -2.0] };
    // The signature says "borrows all of c", so c.vel is locked too.
    for (p, v) in c.pos_mut().iter_mut().zip(&c.vel) {
        *p += v * 0.5;
    }
    println!("{:?}", c.pos);
}
```

▶ Must fail with E0502: [snippets/p04_method_borrows_all_of_self.rs](snippets/p04_method_borrows_all_of_self.rs)

In `get(i)`, `*self.pos.get(i)?` copies the element out of the `Option<&[f32; 3]>`, which works because arrays of `f32` are `Copy`. `#[derive(Default)]` on `Particles` gives four empty `Vec`s (which allocate nothing), and the empty-input test compares `from_aos(&[])` against that value.

**Floating-point sums (exercise 4).** `f32` and `f64` addition is not associative, so the order of a sum changes the result. The optimizer is not allowed to reorder it either, which is why a float `.sum()` does not vectorize as freely as an integer one. The tests use halves and small integers, which add exactly, so `assert_eq!` on floats is safe there:

```rust
let (a, b, c) = (0.1_f64, 0.2, 0.3);
println!("{}", (a + b) + c); // 0.6000000000000001
println!("{}", a + (b + c)); // 0.6

// Exactly representable values (halves, quarters, small integers) add exactly.
println!("{}", [2.0_f32, 0.5].iter().sum::<f32>() == 2.5); // true
```

▶ Run: `cargo run -p advanced-12-performance --example p05_float_sum_order`

`f32` is `PartialEq` but not `Eq` (because `NaN != NaN`), which is why `Particle` derives only `PartialEq`.

**`BufRead::read_line` (exercise 5).** `read_line(&mut buf)` reads up to and including the next `\n` and **appends** it to `buf`; it never clears. It returns the number of bytes read, and `Ok(0)` means end of input. A `&[u8]` implements `BufRead`, which is how the tests feed text with `"...".as_bytes()`:

```rust
use std::io::BufRead;

fn main() -> std::io::Result<()> {
    let mut reader = "one\ntwo\n".as_bytes(); // &[u8] implements BufRead
    let mut buf = String::new();

    let n = reader.read_line(&mut buf)?;
    println!("{n} {buf:?}"); // 4 "one\n"
    let n = reader.read_line(&mut buf)?; // appends: it does not clear buf
    println!("{n} {buf:?}"); // 4 "one\ntwo\n"
    let n = reader.read_line(&mut buf)?; // 0 bytes read means end of input
    println!("{n} {buf:?}"); // 0 "one\ntwo\n"
    Ok(())
}
```

▶ Run: `cargo run -p advanced-12-performance --example p01_read_line_appends`

`String::clear` sets the length to zero and keeps the capacity, which is the whole trick of exercise 5. `BufRead::lines()`, by contrast, returns a fresh `String` per line.

**Why `LineReader` is not an `Iterator` (exercise 5).** `next_line(&mut self) -> io::Result<Option<&str>>` returns a slice of the reader's own buffer. The next call overwrites that buffer, so the borrow checker insists that each line is gone before you ask for the next:

```rust
struct Lines {
    text: String,
    buf: String,
}

impl Lines {
    // The returned &str borrows `self.buf`, so it borrows `self`.
    fn next_line(&mut self) -> Option<&str> {
        let (first, rest) = self.text.split_once('\n')?;
        self.buf.clear();
        self.buf.push_str(first);
        self.text = rest.to_string();
        Some(&self.buf)
    }
}

fn main() {
    let mut lines = Lines { text: "a\nb\n".to_string(), buf: String::new() };
    let first = lines.next_line();
    let second = lines.next_line(); // would overwrite the buffer `first` points into
    println!("{first:?} {second:?}");
}
```

▶ Must fail with E0499: [snippets/p02_line_outlives_next_call.rs](snippets/p02_line_outlives_next_call.rs)

`Iterator::next` cannot express this: its `Item` type is fixed and cannot borrow from the iterator, because `collect()` must be able to keep every item at once. A type like this is called a **lending iterator**, and the idiomatic way to drive one is `while let Some(line) = reader.next_line()? { ... }`, exactly what `word_counts` does.

**The test allocator.** The tests install a counting `#[global_allocator]` like the lesson's, with one change: the counter is a `thread_local!` `Cell<usize>` instead of a global atomic, because libtest runs tests on several threads at once and a global count would mix them up. The `const { Cell::new(0) }` initializer lets the standard library skip lazy initialization, so touching the counter does no setup work of its own, and `try_with` returns an error instead of panicking if the thread's locals are already gone (an allocator can still be called during thread shutdown).

## Words to know

- **size** and **alignment**: bytes per value, and the power of two its address must be a multiple of.
- **padding**: unused bytes the compiler inserts to keep fields aligned.
- **`repr(Rust)`** / **`repr(C)`**: compiler-chosen layout versus C's declaration-order layout.
- **niche**: invalid bit patterns of a type that an enum can use to store its tag for free.
- **cache line**: the unit the CPU moves between memory and cache, usually 64 bytes.
- **locality**: using bytes that are near each other in memory, and in a predictable order.
- **AoS / SoA**: array of structs (one `Vec<Particle>`) versus struct of arrays (one `Vec` per field).
- **amortized**: averaged over many operations; `Vec::push` is amortized O(1) because capacity doubles.
- **zero-cost abstraction**: a high-level construct that compiles to what you would have written by hand.
- **lending iterator**: an iterator whose items borrow from the iterator itself, so only one can be alive at a time.
- **monomorphization**: compiling a separate copy of a generic function for each concrete type it is used with.

## Common misconceptions

- **"Fewer instructions means faster."** A cache miss can cost more than hundreds of arithmetic instructions; bytes touched often matter more.
- **"Field order in my struct is the order in memory."** Only with `#[repr(C)]` (or a similar `repr`). `repr(Rust)` may reorder.
- **"`Box` makes things faster because it is smaller."** It makes the enum smaller, but every access through it is an extra pointer chase and every construction is an allocation. Box the rare, large variant, not everything.
- **"Iterators are slower than indexing."** They usually compile to the same loop, and `zip` often removes bounds checks that indexing keeps.
- **"`clear()` frees the memory."** It drops the elements and keeps the capacity; `shrink_to_fit` gives memory back.
- **"Debug-build timings tell me something."** Without optimization, abstractions are not removed; measure release builds (lesson section "Measuring honestly").
- **"Summing floats in any order gives the same answer."** It does not, so the compiler will not reorder it for you.

## Where to go next

- [The Rust Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html)
- [The Rustonomicon: Data representation in Rust](https://doc.rust-lang.org/nomicon/data.html)
- [std::io::BufRead](https://doc.rust-lang.org/std/io/trait.BufRead.html)
- [std::alloc::GlobalAlloc](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
- [The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
