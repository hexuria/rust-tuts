# Primer: Unsafe Rust and FFI

*This primer explains what the `unsafe` keyword is for, how to think about the line between code the compiler proves and code you prove, and the ownership, pointer and panic tools the exercises use without the lesson stopping to explain them. The lesson follows.*

## The big picture

Safe Rust gives strong guarantees: no dangling references, no data races, no reading uninitialised memory. The compiler proves them with a conservative set of rules. Conservative means some correct programs are rejected. Two `&mut` into different halves of one slice, a vector that manages its own buffer, a call into a C library: the compiler cannot see why these are fine, so it refuses them.

`unsafe` is the escape hatch. It does not turn checking off. It unlocks a handful of extra operations (lesson section 1 lists them) and moves the proof obligation for those operations from the compiler to you. The idea is that this happens in small, well-marked places, wrapped in safe APIs, so that the rest of the program keeps every guarantee. The standard library itself works this way: `Vec`, `String`, `Rc`, `Mutex` and `HashMap` are all safe interfaces over unsafe code.

FFI, the foreign function interface, is the main reason ordinary applications meet `unsafe`. The C ABI is the common language of operating systems and libraries, and the compiler knows nothing about what a C function does, so every crossing is a promise you make.

## Mental model

Picture the program as safe ground with a few fenced islands:

```text
   safe Rust: the compiler proves memory safety
  +---------------------------------------------------------------+
  |   callers can only use the public, safe API                   |
  |                                                               |
  |      +---------------- module (privacy boundary) -----------+ |
  |      |  pub fn push(&mut self, v: T)     <- safe API        | |
  |      |  len: usize  (private invariant)                     | |
  |      |  unsafe { ... }   <- you prove: "len is correct here"| |
  |      +------------------------------------------------------+ |
  |                                                               |
  |      unsafe extern "C" { fn qsort(...); }  -> C: no checks    |
  +---------------------------------------------------------------+
```

Three things to keep in mind:

- **An unsafe block is a claim, not a mode.** `unsafe { *p }` says "I have checked that `p` is valid here". Everything else in the block is checked as usual.
- **The fence is the module, not the block.** The block's claim usually rests on an invariant (such as "the first `len` slots are initialised") that safe code in the same module maintains. The lesson's "The invariant boundary" section makes this concrete.
- **Soundness is about every possible safe caller.** A safe function is sound only if no safe code, however strange, can make it cause undefined behaviour. "My callers never do that" is not a proof; an `assert!` or a type that makes "that" impossible is.

At the FFI boundary, the picture adds one more rule: C understands none of Rust's types, lifetimes, ownership or panics. What crosses must be plain data (`#[repr(C)]` structs, integers, raw pointers, `extern "C"` function pointers), and you decide by hand who frees what.

## Why Rust does it this way

- **C and C++** are unsafe everywhere. Any line can corrupt memory, so a bug can be anywhere. Rust inverts the default: safe unless marked, so you can find every place that needs a proof with a text search for `unsafe`.
- **Java, Python and Go** are memory safe through a garbage collector and run-time checks, and reach C through heavier mechanisms (JNI, `ctypes` or `cffi`, cgo) that cross a runtime boundary on every call. Rust has no runtime to cross: a call to a C function is a direct call, as cheap as one from C.
- **The trade-off** is that Rust's optimiser trusts the rules completely. A `&mut T` is assumed unaliased, a `bool` is assumed to be 0 or 1. Break one of those inside an unsafe block and the consequences can show up anywhere (lesson section 3). Unsafe Rust is in some ways stricter than C, because references carry guarantees that C pointers never had.

## Before the exercises

### ptr::read copies, ptr::write forgets

Exercise 1 swaps through raw pointers with `ptr::read` and `ptr::write`. Their semantics are about ownership, not just bytes:

- `ptr::read(p)` returns a bitwise copy of `*p` and leaves the original in place. For a type with a destructor, you now have two values that both think they own the same resources. Exactly one of them may be dropped.
- `ptr::write(p, v)` moves `v` into `*p` without dropping what was there. If the old value owned something, it leaks.

```rust
use std::mem;
use std::ptr;
use std::rc::Rc;

fn main() {
    // ptr::read makes a bitwise copy: two Rc values, but no clone happened.
    let a = Rc::new("a");
    // SAFETY: &a is valid for reads. `dup` must never be dropped (see below).
    let dup = unsafe { ptr::read(&a) };
    println!("after read: 2 handles, strong_count = {}", Rc::strong_count(&a)); // after read: 2 handles, strong_count = 1
    mem::forget(dup); // dropping both copies would decrement the count twice

    // ptr::write overwrites without dropping the old value.
    let old = Rc::new("old");
    let mut slot = Rc::clone(&old); // count = 2
    // SAFETY: &mut slot is valid for writes.
    unsafe { ptr::write(&mut slot, Rc::new("new")) };
    println!("after write: old strong_count = {} (leaked)", Rc::strong_count(&old)); // after write: old strong_count = 2 (leaked)
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example p01_read_write_ownership`

This is why the exercise 1 tests count `Rc` references: a swap that reads one value twice, or writes over a value it never read, shows up as a wrong count. Note that leaking (`mem::forget`, or the `write` above) is safe; dropping twice is undefined behaviour. Also note the stub's `let pa: *mut T = a;`: a `&mut T` coerces to `*mut T` implicitly, and `&T` to `*const T`.

### Arrays of MaybeUninit and inline const

Exercise 3 stores its elements in `[MaybeUninit<T>; N]`, where `N` is a **const generic**: a compile-time value that is part of the type, so `ArrayVec<String, 3>` and `ArrayVec<String, 4>` are different types. Building that array is the first hurdle. The repeat syntax `[expr; N]` copies one value `N` times, so it needs `Copy`, and `MaybeUninit<T>` is only `Copy` when `T` is:

```rust
use std::mem::MaybeUninit;

struct Slots<T, const N: usize> {
    data: [MaybeUninit<T>; N],
}

impl<T, const N: usize> Slots<T, N> {
    fn new() -> Self {
        // [expr; N] copies expr N times, so it needs MaybeUninit<T>: Copy.
        Self { data: [MaybeUninit::uninit(); N] }
    }
}

fn main() {
    let s: Slots<String, 2> = Slots::new();
    let _ = s.data.len();
}
```

▶ Must fail with E0277: [snippets/p02_uninit_array_needs_const.rs](snippets/p02_uninit_array_needs_const.rs)

The compiler's help points at the fix used in the lesson: an inline `const { MaybeUninit::uninit() }` block. A constant may be repeated without `Copy`, because each element is a fresh evaluation of the constant rather than a copy of one value.

The `MaybeUninit` methods each carry a different ownership story:

```text
method                   unsafe?  what happens to the slot
slot.write(v)            no       stores v; an old value there is NOT dropped
slot.assume_init_ref()   yes      borrows the value; slot still owns it
slot.assume_init_read()  yes      bitwise copy out; you must treat the slot as empty
slot.assume_init_drop()  yes      drops the value in place; slot is now empty
slot.assume_init()       yes      consumes the MaybeUninit, returns the T
```

In `pop`, decrementing `len` before `assume_init_read` keeps the invariant true at every step: once the value is copied out, no index below `len` refers to a slot that is now logically empty. `push` returns `Result<(), T>` so that a full vector hands the value back instead of dropping it; the caller still owns it, and one test checks that the caller drops it exactly once.

### How the tests catch double drops

The exercise 3 tests use `struct Noisy<'a>(&'a Cell<u32>)`, whose `Drop` adds one to a shared counter. `Cell` allows mutation through a shared reference, which is what lets many `Noisy` values bump the same counter. If your `Drop` for `ArrayVec` misses an element, or `pop` leaves a moved-out slot counted so that it is dropped again, the totals come out wrong (dropping an uninitialised slot is undefined behaviour, so it may also crash). Tests marked `#[should_panic]` pass only if the function panics, which is how exercise 2 checks that bad indices hit your `assert!` rather than undefined behaviour. The `Default` impls are there because Clippy's `new_without_default` lint asks for one whenever a type has a public `new()` with no arguments.

### Closures cannot be C function pointers

Exercise 4 hands a Rust closure to a C-style function that only accepts an `extern "C" fn` and a `void *`. A closure is an anonymous struct (its captures) plus a call method using the Rust ABI. Even a closure that captures nothing only coerces to a Rust-ABI `fn` pointer:

```rust
use std::ffi::c_void;

fn main() {
    // Even a closure that captures nothing coerces only to a Rust-ABI `fn`.
    let f: extern "C" fn(i32, *mut c_void) -> i32 = |x, _| x;
    let _ = f;
}
```

▶ Must fail with E0308: [snippets/p03_closure_is_not_extern_c.rs](snippets/p03_closure_is_not_extern_c.rs)

The standard workaround is a **trampoline**: a real `extern "C" fn` that receives the closure's address through the `void *` and calls it. The trampoline can be generic. A generic `extern "C" fn` is fine as long as you name one instantiation, and each instantiation is a separate function with its own address:

```rust
extern "C" fn size_of_t<T>() -> usize {
    size_of::<T>()
}

fn main() {
    // Name each instantiation with a turbofish; each one is a distinct C function.
    let table: [extern "C" fn() -> usize; 3] =
        [size_of_t::<u8>, size_of_t::<u32>, size_of_t::<u64>];
    let sizes: Vec<usize> = table.iter().map(|f| f()).collect();
    println!("{sizes:?}"); // [1, 4, 8]
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example p04_generic_extern_c`

You cannot write a closure's type, but inside `fn for_each_until<F: FnMut(i32) -> bool>` it has a name, `F`, so `trampoline::<F>` is a C function made for exactly that closure type. The data flow looks like this:

```text
 for_each_until(data, f)                          C side (for_each_i32)
   state = State { f, panic: None }
   (&raw mut state).cast::<c_void>()  ---- user ---->  stores the void *
   trampoline::<F>                    ---- f ------->  calls f(value, user)
                                                          |
 trampoline::<F>(value, user)  <--------------------------+
   user.cast::<State<F>>() -> &mut State<F>   (sound only because the types match)
   (state.f)(value)
```

Two small syntax points. `.cast()` converts a raw pointer to another pointee type and infers the target from context; `.cast::<T>()` names it. And a closure stored in a field is called as `(state.f)(value)`; `state.f(value)` looks for a method named `f` and fails with E0599, whose help suggests the parentheses. Finally, `&mut *user.cast::<State<F>>()` creates a reference whose lifetime the compiler cannot check at all, so keep it inside the trampoline call.

### Panic payloads: catch, carry, resume

A panic must not unwind out of an `extern "C" fn` (it aborts the process, lesson section 7), but exercise 4 must still deliver the closure's panic to the Rust caller. The pieces:

- `panic::catch_unwind(f)` returns `Result<R, Box<dyn Any + Send>>`. The `Err` holds the **payload**: in current Rust, `panic!("literal")` carries a `&'static str` and `panic!("n = {n}")` carries a `String`.
- `catch_unwind` requires the closure to be `UnwindSafe`, a marker trait meaning "if this panics halfway, nobody will observe broken state". A closure that captures `&mut` is not. `AssertUnwindSafe(closure)` is your promise that it is fine, typically because the state is thrown away or checked afterwards.
- `panic::resume_unwind(payload)` starts unwinding again with the same payload, without running the panic hook a second time.

```rust
use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

fn main() {
    panic::set_hook(Box::new(|_| {})); // silence the default "panicked at" message

    // The payload is a Box<dyn Any + Send>; its concrete type depends on panic!'s form.
    let a: Box<dyn Any + Send> = panic::catch_unwind(|| panic!("plain literal")).unwrap_err();
    let n = 7;
    let b = panic::catch_unwind(|| panic!("n = {n}")).unwrap_err();
    println!("literal: {:?}", a.downcast_ref::<&str>()); // literal: Some("plain literal")
    println!("formatted: {:?}", b.downcast_ref::<String>()); // formatted: Some("n = 7")

    // resume_unwind re-raises a stored payload unchanged (and skips the hook).
    // A Box<dyn Any + Send> is not UnwindSafe, hence AssertUnwindSafe.
    let again = panic::catch_unwind(AssertUnwindSafe(|| panic::resume_unwind(a))).unwrap_err();
    println!("resumed: {:?}", again.downcast_ref::<&str>()); // resumed: Some("plain literal")
}
```

▶ Run: `cargo run -p advanced-09-unsafe-ffi --example p05_panic_payloads`

The exercise 4 test checks `payload.downcast_ref::<&str>()`, so the payload must arrive untouched: store the `Box` you caught and resume with it, rather than panicking again with a new message.

## Words to know

- **unsafe block**: a place where you may perform unsafe operations and where you claim their preconditions hold.
- **unsafe fn / unsafe trait**: a declaration that callers (or implementors) must uphold a documented contract.
- **undefined behaviour (UB)**: an operation the language gives no meaning to; the compiler assumes it never happens.
- **sound**: no safe code can cause UB through this API, however it is used.
- **invariant**: a property that is true whenever control is outside the module's code, such as "slots below `len` are initialised".
- **raw pointer**: `*const T` or `*mut T`; an address with no lifetime and no validity guarantee.
- **ABI**: the calling convention and layout rules at a function boundary; `extern "C"` selects C's.
- **`#[repr(C)]`**: lay out a struct or enum the way C would, so both sides agree on field order and padding.
- **trampoline**: a small `extern "C"` function that forwards a C callback to Rust code, usually through a `void *` user pointer.
- **panic payload**: the `Box<dyn Any + Send>` value a panic carries, returned by `catch_unwind`.
- **leak**: a value whose destructor never runs. Safe, unlike a double drop.

## Common misconceptions

- **"`unsafe` turns off the borrow checker."** References are checked as usual inside the block; only the listed operations are unlocked.
- **"If it runs correctly, it is fine."** UB can look correct today and break with a new compiler, another optimisation level, or an unrelated edit.
- **"Only the code inside `unsafe { }` needs review."** The block relies on invariants kept by safe code in the same module, so the whole module is in scope.
- **"Leaking memory is undefined behaviour."** It is not: `mem::forget` and `Box::leak` are safe functions. Double drops and use after free are UB.
- **"A raw pointer behaves like a C pointer."** Its target must still obey Rust's rules: no writes through a pointer derived from `&T` (outside `UnsafeCell`), and no use alongside a live `&mut` to the same place.
- **"`catch_unwind` catches every panic."** It catches unwinding panics only; with `panic = "abort"` there is nothing to catch, and a panic that hits an `extern "C"` frame aborts before reaching it.
- **"`extern "C"` makes a function unsafe to call."** Rust-defined `extern "C" fn`s are safe to call unless declared `unsafe`; only items in `extern` blocks start out unsafe.

## Where to go next

- [The Book: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/), especially the chapters on ownership-based resource management and FFI
- [Reference: Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
- [std::ptr](https://doc.rust-lang.org/std/ptr/index.html) and [std::mem::MaybeUninit](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html)
- [std::panic::catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)
