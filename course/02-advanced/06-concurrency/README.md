*Advanced Rust · Deep dive 6 of 12*

# Fearless concurrency

What Send and Sync really promise, how locks, channels and atomics fit together, and which bugs the compiler still cannot catch. Every code block is checked with rustc 1.97 on the 2024 edition by this repository's checker.

## How to use this lesson

This lesson is a Cargo package, `advanced-06-concurrency`, in this directory:

- `examples/`: every code block that compiles is a runnable example, named after its section (`s04_poisoning.rs`). Run one with `cargo run -p advanced-06-concurrency --example <name>`. Most thread output is nondeterministic, so only examples whose output the program forces (through joins, ordered channels or sorting) carry an `// expect-stdout:` block that the checker compares with the real output. The others still have to exit successfully (or panic, where the lesson says so).
- `snippets/`: every code block that is meant to fail to compile is a standalone file whose header names the error rustc must report. Try one with `rustc --edition 2024 snippets/<name>.rs`.
- `src/exercises.rs`: the four exercises from Section 9, as functions and a type with `todo!()` bodies. Run `cargo test -p advanced-06-concurrency` to check your work. Reference solutions are in `src/solutions.rs` (`cargo test -p advanced-06-concurrency --features solutions`).
- `cargo xtask check course/02-advanced/06-concurrency` (from the repo root) validates all of the above in one go.

Each code block below is followed by a ▶ line that names the file backing it (for a quiz, that line is inside the answer). Two examples hang on purpose (a forgotten `Sender` and a lock-order deadlock); the checker only builds them.

**Sections:** [1 · Threads](#s1) · [2 · Scoped threads](#s2) · [3 · Send and Sync](#s3) · [4 · Mutex and RwLock](#s4) · [5 · Channels](#s5) · [6 · Atomics](#s6) · [7 · Coordination](#s7) · [8 · Hazards](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## Threads, spawn and join

`std::thread::spawn` starts an operating system thread that runs a closure, and hands back a `JoinHandle<T>` for the closure's return value. The interesting part is the bounds. A wrapper with exactly the same bounds as `spawn` compiles; remove `Send` from `T` and it fails with E0277 ("`T` cannot be sent between threads safely").

```rust
use std::thread::{self, JoinHandle};

fn my_spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    thread::spawn(f)
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s01_spawn_signature`

▶ Must fail with E0277: [snippets/s01_spawn_without_send.rs](snippets/s01_spawn_without_send.rs) (the same wrapper without `Send` on `T`)

- **`F: FnOnce() -> T`**: the closure runs once, on the new thread, so it may consume what it captured.
- **`F: Send`**: the closure value, including everything it captured, is moved to another thread.
- **`F: 'static`**: nothing forces you to join, so the thread may outlive the function that spawned it. The closure therefore cannot hold borrows of that function's locals.
- **`T: Send + 'static`**: the result travels back across threads through the handle, possibly long after the spawning frame is gone.

Borrowing a local without `move` runs straight into the `'static` bound:

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let handle = thread::spawn(|| {
        println!("{v:?}");
    });
    handle.join().unwrap();
}
```

▶ Must fail with E0373: [snippets/s01_borrow_without_move.rs](snippets/s01_borrow_without_move.rs)

```text
error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
```

With `move`, the vector is owned by the closure and the result comes back through `join`:

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        let sum: i32 = v.iter().sum();
        sum * 2
    });
    let doubled = handle.join().unwrap();
    println!("{doubled}");
    assert_eq!(doubled, 12);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s01_move_closure`

### join returns a Result, and panics travel through it

`JoinHandle::join` returns `std::thread::Result<T>`, which is `Result<T, Box<dyn Any + Send + 'static>>`. A panic in the spawned thread does not take down the process (unless `panic = "abort"`). The thread unwinds, the default hook prints a message to stderr, and `join` returns `Err` holding the panic payload. You recover the message by downcasting:

```rust
use std::thread;

fn main() {
    let h = thread::spawn(|| {
        panic!("boom");
    });
    let err = h.join().unwrap_err();
    let msg = err.downcast_ref::<&str>().unwrap();
    println!("caught: {msg}");
    assert_eq!(*msg, "boom");

    let h2 = thread::spawn(|| -> u32 {
        let n = 7;
        panic!("bad value {n}");
    });
    let err2 = h2.join().unwrap_err();
    assert!(err2.downcast_ref::<&str>().is_none());
    let s = err2.downcast_ref::<String>().unwrap();
    println!("caught: {s}");
    assert_eq!(s, "bad value 7");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s01_join_panic_payload`

The hook prints the thread name plus a numeric thread id in parentheses (the id differs every run):

```text
thread '<unnamed>' (<id>) panicked at src/main.rs:5:9:
boom
```

**Quiz:** What does this print after the panic message?

```rust
use std::thread;

fn main() {
    let h = thread::spawn(|| -> u32 {
        let n = 7;
        panic!("bad value {n}");
    });
    let err = h.join().unwrap_err();
    println!("{:?}", err.downcast_ref::<&str>());
}
```

- **A.** `Some("bad value 7")`
- **B.** `None`
- **C.** It does not compile: `downcast_ref` needs a `'static` type

<details>
<summary>Answer</summary>

**B.** `None`

Right. A `panic!` with formatting arguments builds a `String` payload, so downcasting to `&str` fails. Only a literal with no arguments, such as `panic!("boom")`, gives a `&'static str`. Robust code tries both.

▶ Run: `cargo run -p advanced-06-concurrency --example s01_quiz_formatted_panic_payload`

</details>

### Builder, names and parallelism

`thread::Builder` lets you name a thread and set its stack size. `Builder::spawn` returns `io::Result<JoinHandle<T>>` instead of panicking when the OS refuses. Names appear in panic messages (`thread 'worker-2' (<id>) panicked at ...`) and in debuggers. `thread::available_parallelism()` returns `io::Result<NonZero<usize>>`; treat it as a hint for sizing, not a guarantee.

```rust
use std::thread;

fn main() {
    let n = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("parallelism: {n}");

    let h = thread::Builder::new()
        .name("worker-1".into())
        .stack_size(64 * 1024)
        .spawn(|| {
            let me = thread::current();
            me.name().unwrap().to_string()
        })
        .expect("failed to spawn");
    let name = h.join().unwrap();
    assert_eq!(name, "worker-1");

    let h = thread::Builder::new()
        .name("worker-2".into())
        .spawn(|| panic!("oops"))
        .unwrap();
    assert!(h.join().is_err());
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s01_builder_names`

### Detached threads

Dropping a `JoinHandle` detaches the thread: it keeps running, but nobody waits for it. When `main` returns, the process exits and detached threads are stopped wherever they are, without running their remaining code or destructors.

**Quiz:** What does this program print?

```rust
use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(200));
        println!("background done");
    }); // JoinHandle dropped: the thread is detached
    println!("main done");
} // returning from main ends the process, killing the detached thread
```

- **A.** `main done`, then `background done`
- **B.** Nothing: the dropped handle cancels the thread before it starts
- **C.** Only `main done`

<details>
<summary>Answer</summary>

**C.** Only `main done`

Right. The handle is dropped, so the thread is detached. `main` returns immediately, the process exits, and the sleeping thread never reaches its `println!`. In our runs it printed only `main done` every time.

▶ Run: `cargo run -p advanced-06-concurrency --example s01_quiz_detached_thread`

</details>

### Pitfalls

- `let _ = h.join();` silently discards a panic. Decide explicitly whether a worker panic should propagate (`.unwrap()`, `resume_unwind`) or be handled.
- Downcasting a payload only to `&str` misses every formatted `panic!`. Check `String` too.
- Assuming detached threads finish. Join anything whose side effects matter, such as flushing a file.
- One OS thread per tiny task. Every thread has its own stack and scheduling cost; split work into a few chunks or use a pool (Exercise 4).

<a id="s2"></a>

## Scoped threads

`std::thread::scope` (stable since 1.63) removes the `'static` requirement for threads that are guaranteed to finish inside a block. `scope` does not return until every thread spawned on its `Scope` has been joined, so closures may borrow anything that outlives the call. `Scope::spawn` requires `F: FnOnce() -> T + Send + 'scope` instead of `'static`; a wrapper with those bounds compiles:

```rust
use std::thread::{Scope, ScopedJoinHandle};

fn my_scoped_spawn<'scope, 'env, F, T>(
    s: &'scope Scope<'scope, 'env>,
    f: F,
) -> ScopedJoinHandle<'scope, T>
where
    F: FnOnce() -> T + Send + 'scope,
    T: Send + 'scope,
{
    s.spawn(f)
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s02_scoped_spawn_signature`

No `Arc`, no clones: two threads read `words` while one of them writes `total`. After the scope ends, both borrows are over and `main` can use the variables again.

```rust
use std::thread;

fn main() {
    let words = vec!["alpha", "beta", "gamma"];
    let mut total = 0;

    thread::scope(|s| {
        s.spawn(|| {
            println!("first word: {}", words[0]);
        });
        s.spawn(|| {
            total = words.iter().map(|w| w.len()).sum();
        });
    });

    println!("total = {total}");
    assert_eq!(total, 14);
    println!("{words:?}");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s02_borrow_in_scope`

The borrow checker still runs across threads. A closure that mutates a captured variable holds a unique borrow of it for as long as the thread may run, so two such threads conflict:

**Quiz:** What happens?

```rust
use std::thread;

fn main() {
    let mut count = 0;
    thread::scope(|s| {
        s.spawn(|| count += 1);
        s.spawn(|| count += 1);
    });
    println!("{count}");
}
```

- **A.** Compile error E0499: `count` borrowed as mutable more than once
- **B.** Prints `2`
- **C.** Prints `1` or `2` depending on timing

<details>
<summary>Answer</summary>

**A.** Compile error E0499: `count` borrowed as mutable more than once

Right. Each closure captures `&mut count` for the lifetime `'scope`, and two live `&mut` to the same place is exactly what the borrow checker forbids. That is the data race being rejected at compile time. Use an `AtomicUsize` or a `Mutex` to share the counter.

▶ Must fail with E0499: [snippets/s02_quiz_two_mut_borrows.rs](snippets/s02_quiz_two_mut_borrows.rs)

</details>

### Splitting a slice across threads

The idiomatic way to let several threads mutate one buffer is to hand each thread a disjoint `&mut` piece. `chunks_mut` (and `split_at_mut`) produce non-overlapping mutable slices, which the type system can prove independent:

```rust
use std::thread;

fn main() {
    let mut data: Vec<u64> = (1..=10).collect();

    thread::scope(|s| {
        for chunk in data.chunks_mut(3) {
            s.spawn(move || {
                for x in chunk {
                    *x *= *x;
                }
            });
        }
    });

    println!("{data:?}");
    assert_eq!(data, [1, 4, 9, 16, 25, 36, 49, 64, 81, 100]);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s02_chunks_mut`

> The `move` here is optional. `for x in chunk` consumes the `&mut [u64]`, so the closure already captures `chunk` by value. We checked that the version without `move` compiles too; `move` just states the intent.

`scope` returns whatever its closure returns, and `ScopedJoinHandle::join` gives you each thread's result:

```rust
use std::thread;

fn main() {
    let nums = [3, 1, 4, 1, 5, 9, 2, 6];
    let (left, right) = nums.split_at(nums.len() / 2);

    let (a, b) = thread::scope(|s| {
        let h1 = s.spawn(|| left.iter().sum::<i32>());
        let h2 = s.spawn(|| right.iter().sum::<i32>());
        (h1.join().unwrap(), h2.join().unwrap())
    });

    println!("{a} + {b} = {}", a + b);
    assert_eq!(a + b, 31);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s02_scope_returns_results`

### Panics inside a scope

**Quiz:** What happens when this runs?

```rust
use std::thread;

fn main() {
    let status = thread::scope(|s| {
        s.spawn(|| panic!("worker failed"));
        s.spawn(|| 2 + 2);
        "done"
    });
    println!("{status}");
}
```

- **A.** Prints `done`; the panicking thread is ignored because its handle was dropped
- **B.** Both threads are joined, then `scope` itself panics with `a scoped thread panicked`, so `done` is never printed

<details>
<summary>Answer</summary>

**B.** Both threads are joined, then `scope` itself panics with `a scoped thread panicked`, so `done` is never printed

Right. Threads you did not join yourself are joined automatically at the end of the scope, and if any of them panicked, `scope` panics with the message `a scoped thread panicked` after all threads have finished. The process exits with status 101 here.

▶ Run (panics on purpose): `cargo run -p advanced-06-concurrency --example s02_quiz_scope_panic`

</details>

### Pitfalls

- Expecting background behaviour: the calling thread blocks at the end of the scope until every thread is done.
- Indexing one `Vec` mutably from two threads. Split it first with `chunks_mut` or `split_at_mut`.
- Forgetting that an unjoined panicking thread makes the whole `scope` call panic.
- Using `Arc` and `'static` clones out of habit when the data's lifetime is already a block. Scoped threads are often simpler and allocation-free.

<a id="s3"></a>

## Send and Sync: how data races become type errors

A data race is two threads accessing the same memory at the same time, at least one of them writing, with no synchronization. It is undefined behaviour. Safe Rust rules it out with two marker traits and the bounds on `spawn`:

- **`T: Send`**: it is safe to move a `T` to another thread (transfer ownership).
- **`T: Sync`**: it is safe for several threads to hold `&T` at once. Precisely, `T: Sync` if and only if `&T: Send`.

Both are `unsafe` auto traits with no methods. The compiler implements them for a struct or enum automatically when every field implements them, and you can only add them by hand with `unsafe impl`. The argument then goes like this: shared access is `&T`; mutating through `&T` requires interior mutability; the types whose interior mutability is unsynchronized (`Cell`, `RefCell`, `Rc`'s count) are not `Sync`, so their `&` cannot reach a second thread; `&mut T` is unique by construction; and moving values requires `Send`. No safe program can set up the racing access in the first place.

### A quick way to ask the compiler

```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    // Send and Sync
    assert_send::<Vec<String>>();
    assert_sync::<Vec<String>>();
    assert_send::<Arc<Mutex<Vec<i32>>>>();
    assert_sync::<Arc<Mutex<Vec<i32>>>>();

    // Send but not Sync
    assert_send::<Cell<i32>>();
    assert_send::<RefCell<i32>>();
    assert_send::<std::sync::mpsc::Receiver<i32>>();

    // Mutex<T> is Sync when T is only Send
    assert_sync::<Mutex<Cell<i32>>>();
    assert_send::<Arc<Mutex<Cell<i32>>>>();
    // RwLock<T> needs T: Send + Sync to be Sync
    assert_sync::<RwLock<Vec<i32>>>();

    // &T is Send iff T is Sync
    assert_send::<&Mutex<i32>>();
    // &mut T is Send iff T is Send
    assert_send::<&mut Cell<i32>>();

    // Sender is Sync since 1.72
    assert_sync::<std::sync::mpsc::Sender<i32>>();

    let _ = Rc::new(1);
    println!("all assertions compiled");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s03_assert_send_sync`

A few entries deserve a reason, because the reasons generalize:

- **`Rc<T>`: neither.** Its reference count is a plain integer. Two clones on two threads would increment it without synchronization. Moving even one clone lets the thread race with the others.
- **`Cell<T>`, `RefCell<T>`: `Send` but not `Sync`.** Moving the whole cell is fine (one owner). Sharing `&Cell` would let two threads `set` concurrently, and `RefCell`'s borrow flag is not atomic.
- **`Arc<T>`: `Send` and `Sync` only if `T: Send + Sync`.** Every clone hands out `&T` on its own thread, so `T` must be `Sync`; and the last clone to drop may run `T`'s destructor on any thread, so `T` must be `Send`.
- **`Mutex<T>`: `Sync` when `T: Send`.** It gives out `&mut T` to one thread at a time, which is a transfer, not sharing. That is why `Mutex<Cell<i32>>` is `Sync`.
- **`RwLock<T>`: `Sync` only when `T: Send + Sync`.** Several readers hold `&T` simultaneously, so `T` itself must tolerate sharing.
- **`MutexGuard<T>`: not `Send`** (and `Sync` when `T: Sync`). Some platform lock implementations require the unlock to happen on the thread that locked.
- **`*const T`, `*mut T`: neither.** Raw pointers carry no information about who else can reach the pointee, so the default is the conservative one.
- **`mpsc::Receiver<T>`: `Send`, not `Sync`.** There is one consumer. `Sender<T>` is both.

### What the errors look like

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let rc = Rc::new(5);
    let h = thread::spawn(move || {
        println!("{rc}");
    });
    h.join().unwrap();
}
```

▶ Must fail with E0277: [snippets/s03_rc_not_send.rs](snippets/s03_rc_not_send.rs)

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
  = help: within `{closure@src/main.rs:6:27: 6:34}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because it's used within this closure
```

The "within this closure" note is the auto trait at work: the closure type is `Send` only if all its captures are. Wrapping a `!Sync` type in `Arc` produces the other variant of the message, with a note naming the `Arc` impl that failed:

```text
error[E0277]: `Cell<i32>` cannot be shared between threads safely
  = help: the trait `Sync` is not implemented for `Cell<i32>`
  = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI32` instead
  = note: required for `Arc<Cell<i32>>` to implement `Send`
```

▶ Must fail with E0277: [snippets/s03_arc_cell_not_send.rs](snippets/s03_arc_cell_not_send.rs)

**Quiz:** Does this compile?

```rust
use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

fn main() {
    let shared = Arc::new(RefCell::new(vec![1]));
    let s2 = Arc::clone(&shared);
    thread::spawn(move || s2.borrow_mut().push(2)).join().unwrap();
}
```

- **A.** Yes, and it may panic at runtime with a `BorrowMutError` if both threads borrow at once
- **B.** No: E0277, `RefCell<Vec<i32>>` cannot be shared between threads safely

<details>
<summary>Answer</summary>

**B.** No: E0277, `RefCell<Vec<i32>>` cannot be shared between threads safely

Right. `Arc<T>: Send` requires `T: Sync`, and `RefCell` is not `Sync`. The compiler even suggests the fix: use `std::sync::RwLock` (or `Mutex`) instead.

▶ Must fail with E0277: [snippets/s03_quiz_arc_refcell.rs](snippets/s03_quiz_arc_refcell.rs)

</details>

**Quiz:** Which lines compile?

```rust
use std::cell::Cell;
use std::sync::{Mutex, RwLock};

fn assert_sync<T: Sync>() {}

fn main() {
    assert_sync::<Mutex<Cell<i32>>>();  // line A
    assert_sync::<RwLock<Cell<i32>>>(); // line B
}
```

- **A.** Both
- **B.** Only line B
- **C.** Only line A

<details>
<summary>Answer</summary>

**C.** Only line A

Right. `Mutex<T>: Sync` needs only `T: Send`, because the mutex serializes access. `RwLock<T>: Sync` needs `T: Sync` as well, because concurrent readers all see `&T`; line B fails with E0277 on `Cell<i32>`.

▶ Must fail with E0277: [snippets/s03_quiz_rwlock_cell.rs](snippets/s03_quiz_rwlock_cell.rs)

</details>

### Opting in and out

To make a type thread-bound, add a field that is neither `Send` nor `Sync`; `PhantomData<*const ()>` costs nothing at runtime. (Writing `impl !Send for T {}` is a negative impl, which is still unstable: E0658, see [snippets/s03_negative_impl_unstable.rs](snippets/s03_negative_impl_unstable.rs).) To opt in, write `unsafe impl Send`. That is a promise the compiler cannot check, covered properly in the [unsafe deep dive](../09-unsafe-ffi/README.md).

```rust
use std::marker::PhantomData;

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

// Auto traits: all fields Send + Sync, so the struct is too.
struct Config {
    name: String,
    retries: u32,
}

// Opt out of both by holding a marker that is neither.
struct ThreadBound {
    id: u32,
    _not_send_sync: PhantomData<*const ()>,
}

// A raw-pointer wrapper we promise is fine to move.
struct SendPtr(*mut u8);
// SAFETY: in this program the pointee is only touched by one thread at a time.
unsafe impl Send for SendPtr {}

fn main() {
    assert_send::<Config>();
    assert_sync::<Config>();
    assert_send::<SendPtr>();
    let c = Config { name: "x".into(), retries: 3 };
    let t = ThreadBound { id: 1, _not_send_sync: PhantomData };
    let mut byte = 0u8;
    let p = SendPtr(&mut byte);
    std::thread::spawn(move || {
        let p = p; // move the whole wrapper, not just the field
        // SAFETY: `byte` outlives this thread because we join below,
        // and main does not touch it until then.
        unsafe { *p.0 = 42 };
    })
    .join()
    .unwrap();
    assert_eq!(byte, 42);
    println!("{} {} {} {byte}", c.name, c.retries, t.id);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s03_opt_in_out`

Note the line `let p = p;` in that closure. It is load-bearing:

**Quiz:** Same idea without the rebinding. What happens?

```rust
struct SendPtr(*mut u8);
unsafe impl Send for SendPtr {}

fn main() {
    let mut byte = 0u8;
    let p = SendPtr(&mut byte);
    std::thread::spawn(move || {
        unsafe { *p.0 = 42 };
    })
    .join()
    .unwrap();
    println!("{byte}");
}
```

- **A.** Compile error E0277: `*mut u8` cannot be sent between threads safely
- **B.** Compiles: `SendPtr` is `Send`, so moving it is fine
- **C.** Compiles, but it is undefined behaviour

<details>
<summary>Answer</summary>

**A.** Compile error E0277: `*mut u8` cannot be sent between threads safely

Right. Since edition 2021, closures capture disjoint fields: `*p.0` makes the closure capture just the field `p.0`, a `*mut u8`, not the `SendPtr` wrapper. The `unsafe impl` never applies. Rebinding (`let p = p;`) or calling a method on `p` forces the whole wrapper to be captured.

▶ Must fail with E0277: [snippets/s03_quiz_disjoint_capture.rs](snippets/s03_quiz_disjoint_capture.rs)

</details>

### Pitfalls

- Adding `unsafe impl Send` or `Sync` to make an error go away. If the type has unsynchronized interior mutability, you have just written a data race.
- Wrapping a newtype around a raw pointer and then using only its field inside a closure: disjoint capture skips the wrapper.
- Reaching for `Arc<RefCell<T>>`. The thread-safe analogue is `Arc<Mutex<T>>` or `Arc<RwLock<T>>`.
- Reading E0277 bottom-up. The useful line is usually the first `note: required for ...`, which names the container whose impl needed the bound.

<a id="s4"></a>

## Shared state with Arc, Mutex and RwLock

`Arc<T>` is `Rc<T>` with an atomic reference count, which is what makes it `Send` and `Sync` (given `T: Send + Sync`). It shares; it does not allow mutation. For mutation you add a lock, and `Arc<Mutex<T>>` is the classic combination:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    println!("{}", *counter.lock().unwrap());
    assert_eq!(*counter.lock().unwrap(), 8000);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s04_arc_mutex_counter`

`Mutex::lock` blocks until the lock is free and returns `LockResult<MutexGuard<'_, T>>`. The guard dereferences to `T`, and dropping it unlocks. In `*counter.lock().unwrap() += 1;` the guard is a temporary, so it is dropped at the end of that statement. The final count is always 8000: the order in which threads take the lock varies, the total does not.

### Guard lifetime is lock duration

Everything you do while a guard is alive happens with the lock held. Keep critical sections short: copy out what you need, or drop the guard explicitly.

```rust
use std::sync::Mutex;

fn expensive(v: &[i32]) -> i32 {
    v.iter().sum()
}

fn main() {
    let data = Mutex::new(vec![1, 2, 3]);

    // Bad: guard alive during the slow work.
    {
        let guard = data.lock().unwrap();
        let total = expensive(&guard);
        assert!(data.try_lock().is_err()); // still locked here
        println!("total {total}");
    } // guard dropped here

    // Better: copy out what you need, then release.
    let snapshot = data.lock().unwrap().clone(); // temporary guard dropped at the `;`
    assert!(data.try_lock().is_ok());
    let total = expensive(&snapshot);
    println!("total {total}");

    // Explicit early drop.
    let mut guard = data.lock().unwrap();
    guard.push(4);
    drop(guard);
    assert!(data.try_lock().is_ok());
    assert_eq!(data.lock().unwrap().len(), 4);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s04_guard_lifetime`

Temporaries in a `match` scrutinee live until the end of the whole `match`. That includes a guard created there:

**Quiz:** What does this print?

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1, 2, 3]);
    match m.lock().unwrap().pop() {
        Some(x) => println!("popped {x}, lock free: {}", m.try_lock().is_ok()),
        None => {}
    }
}
```

- **A.** `popped 3, lock free: true`
- **B.** `popped 3, lock free: false`

<details>
<summary>Answer</summary>

**B.** `popped 3, lock free: false`

Right. The `MutexGuard` temporary from `m.lock().unwrap()` lives for the entire `match`, so the arm runs with the lock held. Had the arm called `m.lock()` instead of `try_lock()`, the thread would wait on itself. The std docs leave that case unspecified, saying only that the second call will not return normally (it might deadlock or panic).

▶ Run: `cargo run -p advanced-06-concurrency --example s04_quiz_match_scrutinee_guard`

</details>

> Edition 2024 changed this for `if let` only: temporaries in an `if let` scrutinee are now dropped before the `else` block (they still live through the `then` block). We checked the difference: in an `else` branch, `try_lock()` succeeds on edition 2024 and fails on edition 2021. `match` and `while let` keep the old rule.
>
> ▶ Run: `cargo run -p advanced-06-concurrency --example s04_if_let_rescope_2024`

### Poisoning

If a thread panics while holding a `MutexGuard`, the mutex is marked poisoned, because the data may be half-updated. Later `lock()` calls return `Err(PoisonError)`. The error still contains the guard, so you can decide the data is fine and carry on:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let m = Arc::new(Mutex::new(vec![1, 2, 3]));
    let m2 = Arc::clone(&m);

    let _ = thread::spawn(move || {
        let mut v = m2.lock().unwrap();
        v.push(4);
        panic!("died while holding the lock");
    })
    .join();

    assert!(m.is_poisoned());
    let result = m.lock();
    assert!(result.is_err());

    // Recover the guard anyway: the data is still there.
    let v = result.unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("{:?}", *v);
    assert_eq!(*v, [1, 2, 3, 4]);
    drop(v);

    m.clear_poison();
    assert!(m.lock().is_ok());
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s04_poisoning`

**Quiz:** What does the last line do?

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let _ = thread::spawn(move || {
        let _g = m2.lock().unwrap();
        panic!("first");
    })
    .join();
    let _g = m.lock().unwrap();
}
```

- **A.** Panics: `` called `Result::unwrap()` on an `Err` value: PoisonError { .. } ``
- **B.** Returns the guard normally, because the panicking thread has already been joined
- **C.** Blocks forever, because the panicking thread never unlocked

<details>
<summary>Answer</summary>

**A.** Panics: `` called `Result::unwrap()` on an `Err` value: PoisonError { .. } ``

Right. Unwinding drops the guard, so the mutex is unlocked, but it is also poisoned. `lock()` returns `Err`, and `unwrap()` turns one panic into two. That cascade is why some code recovers with `unwrap_or_else(|e| e.into_inner())`.

▶ Run (panics on purpose): `cargo run -p advanced-06-concurrency --example s04_quiz_poison_unwrap`

</details>

### Exclusive access needs no lock

When you hold `&mut Mutex<T>` or own the mutex, the borrow checker has already proved exclusivity, so `get_mut` and `into_inner` skip locking entirely (they still report poisoning). `Arc::try_unwrap` gets the mutex back out once every other clone is gone. `RwLock` allows many readers or one writer:

```rust
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    let mut m = Mutex::new(String::from("a"));
    // &mut access proves exclusivity: no locking needed.
    m.get_mut().unwrap().push('b');
    let s = m.into_inner().unwrap();
    assert_eq!(s, "ab");

    let shared = Arc::new(Mutex::new(Vec::new()));
    let hs: Vec<_> = (0..4)
        .map(|i| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || shared.lock().unwrap().push(i))
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    // All clones are gone, so we can take the value out.
    let mut v = Arc::try_unwrap(shared).unwrap().into_inner().unwrap();
    v.sort();
    assert_eq!(v, [0, 1, 2, 3]);

    let cfg = RwLock::new(10);
    {
        let r1 = cfg.read().unwrap();
        let r2 = cfg.read().unwrap(); // many readers at once
        assert_eq!(*r1 + *r2, 20);
        assert!(cfg.try_write().is_err()); // writer must wait
    }
    *cfg.write().unwrap() += 1;
    assert_eq!(*cfg.read().unwrap(), 11);
    println!("ok {v:?}");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s04_exclusive_access_rwlock`

Whether waiting writers block new readers is up to the operating system's implementation, so do not rely on any particular fairness. `RwLock` pays off when reads dominate and hold the lock for a while; for short critical sections the extra bookkeeping may not pay off, so measure before switching.

### The Arc<Mutex<T>> everywhere smell

`Arc<Mutex<T>>` is correct, but when it appears around every piece of state, the threads mostly take turns. Alternatives worth trying first: split data so each thread owns its part (scoped threads, `chunks_mut`); accumulate per thread and merge at the end (Exercise 2); send messages to the one thread that owns the state (next section); or use atomics for single counters and flags.

### Pitfalls

- Holding a guard across I/O, a sleep, a channel `recv`, or a call into unknown code. Everyone else waits, and if that code locks the same mutex you deadlock.
- Locking in a `match` scrutinee and then calling something that locks again.
- `unwrap()` on every `lock()` turns one panic into a cascade. That is often what you want, but choose it.
- Using `RwLock` for write-heavy data, or expecting writer priority.

<a id="s5"></a>

## Message passing with channels

`std::sync::mpsc` is multi-producer, single-consumer. `channel()` gives an unbounded queue; `sync_channel(n)` gives a bounded one. Sending moves the value, so ownership itself is what crosses the thread boundary and no lock guards the data.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<String>();

    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for j in 0..2 {
                tx.send(format!("w{id}-{j}")).unwrap();
            }
        });
    }
    drop(tx); // without this, the loop below never ends

    let mut got: Vec<String> = rx.iter().collect(); // arrival order may vary
    got.sort();
    println!("{got:?}");
    assert_eq!(got.len(), 6);
    assert_eq!(got[0], "w0-0");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s05_mpsc_multi_producer`

Arrival order across producers may vary between runs, which is why the check sorts before asserting. Within a single sender, values arrive in the order they were sent.

### When does the receiving loop end?

`rx.iter()` (and `for x in rx`) yields until the channel is empty **and** every `Sender` has been dropped. The original `tx` counts.

**Quiz:** What happens?

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(id).unwrap());
    }
    // forgot: drop(tx);
    let total: i32 = rx.iter().sum();
    println!("{total}");
}
```

- **A.** Prints `3`
- **B.** Compile error: `tx` is moved into the first closure
- **C.** Hangs forever after receiving 0, 1 and 2

<details>
<summary>Answer</summary>

**C.** Hangs forever after receiving 0, 1 and 2

Right. The three clones are dropped when their threads finish, but `main` still holds the original `tx`, so the channel never disconnects and the iterator waits for more. Under `timeout 3` it was killed every time (exit status 124). Add `drop(tx);` before the loop.

▶ Build only: `cargo build -p advanced-06-concurrency --example s05_quiz_forgot_drop_tx` (running it hangs: try `timeout 3 cargo run -p advanced-06-concurrency --example s05_quiz_forgot_drop_tx`)

</details>

The non-blocking and timed variants make the states explicit. Disconnection is not data loss: values already in the queue are still delivered. And a failed `send` hands your value back inside `SendError`.

```rust
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
    assert_eq!(
        rx.recv_timeout(Duration::from_millis(10)),
        Err(RecvTimeoutError::Timeout)
    );
    tx.send(1).unwrap();
    drop(tx);
    assert_eq!(rx.recv(), Ok(1)); // buffered values still arrive after disconnect
    assert!(rx.recv().is_err()); // then RecvError
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));

    let (tx, rx) = mpsc::channel::<i32>();
    drop(rx);
    let err = tx.send(5).unwrap_err();
    assert_eq!(err.0, 5); // the value comes back to you
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s05_try_recv_states`

### Bounded channels, backpressure and rendezvous

`sync_channel(n)` blocks the sender when `n` values are queued, which keeps a fast producer from growing memory without limit. With `n = 0` it is a rendezvous: `send` returns only when a receiver takes the value.

```rust
use std::sync::mpsc::{self, TrySendError};
use std::thread;

fn main() {
    // Bounded buffer of 2: the third try_send would block, so it reports Full.
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    tx.try_send(1).unwrap();
    tx.try_send(2).unwrap();
    assert_eq!(tx.try_send(3), Err(TrySendError::Full(3)));
    assert_eq!(rx.recv().unwrap(), 1);
    tx.try_send(3).unwrap();

    // Capacity 0: a rendezvous. send blocks until a receiver takes the value.
    let (tx, rx) = mpsc::sync_channel::<&str>(0);
    assert_eq!(tx.try_send("nobody waiting"), Err(TrySendError::Full("nobody waiting")));
    let h = thread::spawn(move || {
        tx.send("handoff").unwrap(); // returns only once main has received
    });
    assert_eq!(rx.recv().unwrap(), "handoff");
    h.join().unwrap();
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s05_sync_channel_rendezvous`

### Ownership moves with the message

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    let report = vec![1, 2, 3];
    tx.send(report).unwrap();
    println!("{}", report.len());
    drop(rx);
}
```

▶ Must fail with E0382: [snippets/s05_send_moves_value.rs](snippets/s05_send_moves_value.rs)

```text
error[E0382]: borrow of moved value: `report`
```

A consumer thread can own all the state and just loop over the receiver:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<u64>();
    let consumer = thread::spawn(move || {
        let mut total = 0;
        for n in rx {
            total += n; // runs until every Sender is gone
        }
        total
    });
    for n in 1..=100 {
        tx.send(n).unwrap();
    }
    drop(tx);
    let total = consumer.join().unwrap();
    println!("{total}");
    assert_eq!(total, 5050);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s05_consumer_owns_state`

### Sharing a receiver

`Receiver` is `Send` but not `Sync`, so `Arc<Receiver<T>>` cannot cross threads ("`std::sync::mpsc::Receiver<i32>` cannot be shared between threads safely", E0277, see [snippets/s05_arc_receiver_not_send.rs](snippets/s05_arc_receiver_not_send.rs)). Several workers can pull from one queue with `Arc<Mutex<Receiver<T>>>`, but where the guard lives matters a lot. (`std::sync::mpmc` exists, but it is unstable in 1.97: E0658, see [snippets/s05_mpmc_unstable.rs](snippets/s05_mpmc_unstable.rs).)

**Quiz:** Four worker threads each run this loop over a shared `Arc<Mutex<Receiver<Job>>>`. How many jobs can run at the same time?

```rust
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

type Job = Box<dyn FnOnce() + Send + 'static>;

fn worker(receiver: Arc<Mutex<Receiver<Job>>>) {
    while let Ok(job) = receiver.lock().unwrap().recv() {
        job();
    }
}
```

- **A.** One at a time
- **B.** Up to four

<details>
<summary>Answer</summary>

**A.** One at a time

Right. `while let` keeps scrutinee temporaries alive for the body, even in edition 2024. Each job runs while its worker holds the lock, and the other workers block in `lock()`. Use `let msg = receiver.lock().unwrap().recv();` as its own statement so the guard dies at the `;`.

▶ Run: `cargo run -p advanced-06-concurrency --example s05_quiz_shared_receiver_worker` (with a small `main` that runs two jobs on one worker)

</details>

Both behaviours side by side, checked with `try_lock()` inside the loop body:

```rust
use std::sync::mpsc;
use std::sync::Mutex;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    let rx = Mutex::new(rx);
    tx.send(1).unwrap();
    drop(tx);

    // The MutexGuard temporary lives for the whole loop body, even in edition 2024,
    // so other workers could not receive while this job runs.
    while let Ok(job) = rx.lock().unwrap().recv() {
        assert!(rx.try_lock().is_err());
        println!("job {job} ran while still holding the receiver lock");
    }

    let (tx, rx) = mpsc::channel::<i32>();
    let rx = Mutex::new(rx);
    tx.send(2).unwrap();
    drop(tx);
    loop {
        let msg = rx.lock().unwrap().recv(); // guard dropped at the `;`
        let Ok(job) = msg else { break };
        assert!(rx.try_lock().is_ok());
        println!("job {job} ran with the lock released");
    }
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s05_guard_in_while_let_vs_let`

We also ran four workers over eight 20 ms jobs and tracked how many ran at once: the `while let` worker never exceeded 1, the separate-`let` worker reached 4.

▶ Run: `cargo run -p advanced-06-concurrency --example s05_worker_concurrency` (asserts the `while let` maximum of 1; the other maximum depends on timing)

### Pitfalls

- Keeping the original `Sender` alive in the receiving thread, so iteration never ends.
- Unbounded `channel()` with a producer faster than the consumer: memory grows until something gives. Use `sync_channel` for backpressure.
- `while let Ok(x) = shared_rx.lock().unwrap().recv()` serializes the workers.
- Ignoring the `Err` from `send`. It means the receiver is gone, which is usually your cue to stop producing.

<a id="s6"></a>

## Atomics and memory ordering

`std::sync::atomic` provides `AtomicBool`, the signed and unsigned integer atomics, and `AtomicPtr<T>`. Their methods take `&self`, so they are interior mutability that is safe to share. They are `Sync` and can live in a `static` without any lock. Every operation on one atomic is indivisible: `fetch_add` really is one read-modify-write. The `Ordering` argument is about something else: what **other** memory a thread is guaranteed to see.

### Relaxed: atomicity and nothing more

A shared hit counter is the textbook `Relaxed` use: eight scoped threads, ten thousand increments each, no other data depending on the count.

**Quiz:** Can this program print less than 80000?

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

static HITS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    HITS.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let n = HITS.load(Ordering::Relaxed);
    println!("{n}");
    assert_eq!(n, 80_000);
}
```

- **A.** Yes. `Relaxed` permits lost updates under contention
- **B.** No. It always prints 80000

<details>
<summary>Answer</summary>

**B.** No. It always prints 80000

Right. Each `fetch_add` is a single atomic read-modify-write, and all operations on one atomic variable have a single total modification order that every thread agrees on. `Relaxed` only means the counter imposes no ordering on other memory. Joining the scope then makes the final value visible.

▶ Run: `cargo run -p advanced-06-concurrency --example s06_quiz_relaxed_counter`

</details>

Integer atomics wrap on overflow instead of panicking, even in debug builds (`fetch_add` returns the old value):

```rust
use std::sync::atomic::{AtomicU8, Ordering};
fn main() {
    let a = AtomicU8::new(255);
    assert_eq!(a.fetch_add(1, Ordering::Relaxed), 255); // returns the old value
    assert_eq!(a.load(Ordering::Relaxed), 0); // wrapped, no panic even in debug
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s06_atomic_wraps`

### Release and Acquire: publishing data

The model is built on **happens-before**. Within one thread, earlier statements happen before later ones. Across threads, a `Release` store and an `Acquire` load that reads the value written by that store create a happens-before edge: everything the first thread did before its release is visible to the second thread after its acquire. Spawning, joining, and unlocking then locking a mutex create the same kind of edge, which is why data passed to `spawn` or returned through `join` is simply visible.

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

static DATA: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn main() {
    let producer = thread::spawn(|| {
        DATA.store(42, Ordering::Relaxed);
        READY.store(true, Ordering::Release); // publish
    });
    let consumer = thread::spawn(|| {
        while !READY.load(Ordering::Acquire) { // subscribe
            std::hint::spin_loop();
        }
        DATA.load(Ordering::Relaxed) // guaranteed to see 42
    });
    producer.join().unwrap();
    let seen = consumer.join().unwrap();
    println!("{seen}");
    assert_eq!(seen, 42);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s06_release_acquire`

`DATA` is accessed with `Relaxed`, yet the consumer is guaranteed to read 42, because the `Release`/`Acquire` pair on `READY` orders it. With `Relaxed` on `READY` there would be no such guarantee: the consumer could observe the flag before the data.

- **`Release`**: for stores. Memory accesses before it cannot be moved after it.
- **`Acquire`**: for loads. Memory accesses after it cannot be moved before it.
- **`AcqRel`**: for read-modify-write operations that both consume and publish.
- **`SeqCst`**: everything `Acquire`/`Release` gives, plus one global total order of all `SeqCst` operations that all threads agree on.

### When SeqCst actually matters

The classic case is "store buffering": each thread writes its own flag, then reads the other's. With `SeqCst` the operations sit in one total order, so at least one thread must see the other's store, and both can never enter. With only `Release` stores and `Acquire` loads, the model allows both loads to return `false`, because no load reads from the other thread's store and so no happens-before edge forms.

```rust
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::thread;

// Each thread raises its own flag, then checks the other's.
// With SeqCst, at least one thread must see the other's flag,
// so both can never enter. With Acquire/Release that is not guaranteed.
static A: AtomicBool = AtomicBool::new(false);
static B: AtomicBool = AtomicBool::new(false);
static ENTERED: AtomicUsize = AtomicUsize::new(0);

fn main() {
    for _ in 0..1000 {
        A.store(false, SeqCst);
        B.store(false, SeqCst);
        ENTERED.store(0, SeqCst);
        thread::scope(|s| {
            s.spawn(|| {
                A.store(true, SeqCst);
                if !B.load(SeqCst) {
                    ENTERED.fetch_add(1, SeqCst);
                }
            });
            s.spawn(|| {
                B.store(true, SeqCst);
                if !A.load(SeqCst) {
                    ENTERED.fetch_add(1, SeqCst);
                }
            });
        });
        assert!(ENTERED.load(SeqCst) <= 1);
    }
    println!("never both");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s06_seqcst_store_buffering`

> A run that never fails proves nothing about weaker orderings: an outcome the model allows may still be rare or absent on a given machine. Reason from the memory model, not from experiments.

### Invalid orderings

**Quiz:** What happens with this program?

```rust
use std::sync::atomic::{AtomicBool, Ordering};

fn main() {
    let ready = AtomicBool::new(false);
    ready.store(true, Ordering::Acquire);
    println!("{}", ready.load(Ordering::SeqCst));
}
```

- **A.** It runs and prints `true`; `Acquire` on a store is treated as `SeqCst`
- **B.** It compiles, then panics at runtime
- **C.** It does not compile

<details>
<summary>Answer</summary>

**C.** It does not compile

Right. The deny-by-default `invalid_atomic_ordering` lint rejects it: `` error: atomic stores cannot have `Acquire` or `AcqRel` ordering ``. If the ordering comes from a variable, the lint cannot see it and the store panics at runtime with `there is no such thing as an acquire store`.

▶ Must fail to compile: [snippets/s06_quiz_acquire_store.rs](snippets/s06_quiz_acquire_store.rs) (lint error, no error code)

▶ Run (panics on purpose): `cargo run -p advanced-06-concurrency --example s06_acquire_store_runtime_panic` (the ordering hidden behind `black_box`, so the lint cannot see it)

</details>

### compare\_exchange loops

`compare_exchange(current, new, success, failure)` stores `new` only if the value is still `current`, and returns `Ok(previous)` or `Err(actual)`. `compare_exchange_weak` may fail spuriously even when the value matches, which is fine inside a retry loop and can be cheaper on some platforms. `fetch_update` packages the loop for you.

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

// Hand out unique ids, but never past a limit.
fn next_id(counter: &AtomicU32, limit: u32) -> Option<u32> {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        if current >= limit {
            return None;
        }
        match counter.compare_exchange_weak(
            current,
            current + 1,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return Some(current),
            Err(actual) => current = actual, // someone else won; retry
        }
    }
}

fn main() {
    let a = AtomicU32::new(5);
    assert_eq!(a.compare_exchange(5, 6, Ordering::SeqCst, Ordering::SeqCst), Ok(5));
    assert_eq!(a.compare_exchange(5, 7, Ordering::SeqCst, Ordering::SeqCst), Err(6));

    let counter = AtomicU32::new(0);
    let mut ids: Vec<u32> = thread::scope(|s| {
        let hs: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    while let Some(id) = next_id(&counter, 100) {
                        mine.push(id);
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    ids.sort();
    assert_eq!(ids, (0..100).collect::<Vec<_>>());

    // The same thing with fetch_update.
    let c = AtomicU32::new(98);
    let take = || c.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |x| (x < 100).then_some(x + 1));
    assert_eq!(take(), Ok(98));
    assert_eq!(take(), Ok(99));
    assert_eq!(take(), Err(100));
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s06_compare_exchange`

The thing CAS protects against is a separate load and store. Each step is atomic, but another thread can slip in between:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let n = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    // load, then store: two atomic steps, not one
                    let v = n.load(Ordering::SeqCst);
                    n.store(v + 1, Ordering::SeqCst);
                }
            });
        }
    });
    let v = n.load(Ordering::SeqCst);
    println!("{v} (at most 80000)");
    assert!(v <= 80_000);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s06_load_store_lost_updates`

This program has no data race and no undefined behaviour, yet it loses updates. The total changes from run to run and machine to machine: three runs on one machine printed 38772, 61027 and 58848, three on a 4-core machine 33221, 33019 and 15481. Use `fetch_add` or a CAS loop.

### Pitfalls

- Publishing data behind a `Relaxed` flag. The flag needs `Release` on the store and `Acquire` on the load.
- Treating two atomics as one transaction. Updates to different atomics are independent; use a lock if they must change together.
- `load` then `store` as an increment. Use `fetch_*`, `compare_exchange` or `fetch_update`.
- Busy-waiting on a flag for long periods. `std::hint::spin_loop()` helps briefly; for real waits use `Condvar` or `park` (next section).
- Concluding an ordering is correct because tests pass on your machine.

<a id="s7"></a>

## Coordination: Condvar, Barrier, OnceLock and park

### Condvar: wait for a condition without spinning

A `Condvar` is always used with a `Mutex` that protects the condition. `wait` takes the guard, atomically unlocks and sleeps, and returns the guard re-locked when woken. Wakeups can be spurious, and another thread may have changed the state first, so always re-check the condition in a loop.

```rust
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let pair = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));

    let consumer = {
        let pair = Arc::clone(&pair);
        thread::spawn(move || {
            let (lock, cvar) = &*pair;
            let mut got = Vec::new();
            while got.len() < 5 {
                let mut q = lock.lock().unwrap();
                // Re-check the condition after every wakeup (spurious wakeups happen).
                while q.is_empty() {
                    q = cvar.wait(q).unwrap();
                }
                got.push(q.pop_front().unwrap());
            }
            got
        })
    };

    for i in 0..5 {
        let (lock, cvar) = &*pair;
        lock.lock().unwrap().push_back(i);
        cvar.notify_one();
    }

    let got = consumer.join().unwrap();
    println!("{got:?}");
    assert_eq!(got, [0, 1, 2, 3, 4]);
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s07_condvar_queue`

`wait_while` writes that loop for you. `wait_timeout_while` also returns a `WaitTimeoutResult` you can ask `timed_out()`:

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let state = Arc::new((Mutex::new(false), Condvar::new()));
    let s2 = Arc::clone(&state);

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        *s2.0.lock().unwrap() = true;
        s2.1.notify_all();
    });

    let (lock, cvar) = &*state;
    let ready = cvar.wait_while(lock.lock().unwrap(), |ready| !*ready).unwrap();
    assert!(*ready);
    drop(ready);

    // With a timeout: returns the guard plus whether it timed out.
    let flag = Mutex::new(false);
    let cv = Condvar::new();
    let (g, res) = cv
        .wait_timeout_while(flag.lock().unwrap(), Duration::from_millis(10), |f| !*f)
        .unwrap();
    assert!(res.timed_out());
    assert!(!*g);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s07_condvar_wait_while`

> Lost wakeups are avoided by discipline, not by the Condvar: change the condition while holding the mutex, then notify; check the condition while holding the mutex before waiting. A notify sent when nobody is waiting is not stored.

### Barrier: everyone arrives before anyone continues

**Quiz:** What does this print?

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;

fn main() {
    let n = 4;
    let barrier = Barrier::new(n);
    let phase1_done = AtomicUsize::new(0);

    let leaders: usize = thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|_| {
                s.spawn(|| {
                    phase1_done.fetch_add(1, Ordering::Relaxed);
                    let res = barrier.wait(); // nobody passes until all n arrive
                    assert_eq!(phase1_done.load(Ordering::Relaxed), n);
                    res.is_leader() as usize
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("leaders: {leaders}");
    assert_eq!(leaders, 1);
}
```

- **A.** `leaders: 4`
- **B.** `leaders: 1`
- **C.** `leaders: 0` or `leaders: 1`, depending on timing

<details>
<summary>Answer</summary>

**B.** `leaders: 1`

Right. `Barrier::wait` returns a `BarrierWaitResult`, and exactly one thread per round gets `is_leader() == true`, which is handy for one-off work such as swapping buffers between phases. The assertion after `wait` also never fails, because no thread passes until all four have incremented.

▶ Run: `cargo run -p advanced-06-concurrency --example s07_quiz_barrier_leader`

</details>

### OnceLock and LazyLock: one-time initialization

`OnceLock<T>` is the thread-safe `OnceCell`. When many threads call `get_or_init` at once, exactly one runs the closure and the others block until the value is ready. `LazyLock<T>` bundles the closure into the static itself. Both replace most uses of external lazy-static crates.

```rust
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};
use std::thread;

static INIT_CALLS: AtomicUsize = AtomicUsize::new(0);
static CONFIG: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();

fn config() -> &'static HashMap<&'static str, u32> {
    CONFIG.get_or_init(|| {
        INIT_CALLS.fetch_add(1, Ordering::Relaxed);
        HashMap::from([("workers", 4), ("retries", 3)])
    })
}

static PRIMES: LazyLock<Vec<u32>> = LazyLock::new(|| {
    (2..50).filter(|n| (2..*n).all(|d| n % d != 0)).collect()
});

fn main() {
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| assert_eq!(config()["workers"], 4));
        }
    });
    assert_eq!(INIT_CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(CONFIG.set(HashMap::new()), Err(HashMap::new())); // already set
    assert_eq!(PRIMES.len(), 15);
    println!("init ran {} time(s)", INIT_CALLS.load(Ordering::Relaxed));
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s07_oncelock_lazylock`

### park and unpark

`thread::park` blocks the current thread until its token is made available by `Thread::unpark`. An `unpark` that arrives first is not lost: the next `park` returns immediately. `park` may also return spuriously, so pair it with a real condition. It is the primitive under many custom synchronization types.

```rust
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

static DONE: AtomicBool = AtomicBool::new(false);

fn main() {
    let waiter = thread::spawn(|| {
        // park can return spuriously, so loop on a real condition
        while !DONE.load(Ordering::Acquire) {
            thread::park();
        }
        "woke"
    });
    DONE.store(true, Ordering::Release);
    waiter.thread().unpark(); // an unpark before park is not lost
    assert_eq!(waiter.join().unwrap(), "woke");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s07_park_unpark`

### Pitfalls

- `if` instead of `while` around `Condvar::wait`. Use the loop or `wait_while`.
- Notifying before updating the shared state, or updating it outside the mutex.
- `notify_one` when several waiters wait for different conditions on one condvar; a wakeup can reach the wrong one. Use `notify_all` or separate condvars.
- Hand-rolled double-checked initialization with atomics, when `OnceLock` already does it correctly.

<a id="s8"></a>

## Deadlocks and race conditions

"Fearless" is about data races, which safe Rust prevents entirely. It does not prevent race conditions (wrong results because of timing) or deadlocks (threads waiting on each other forever). Both are logic bugs the type system cannot see.

### Check-then-act

Each access below is properly locked, so there is no data race. But the lock is released between the check and the action, and the decision goes stale:

**Quiz:** Eight threads each try to withdraw 100 from a balance of 100 with `withdraw_racy`. What can the final balance be?

```rust
use std::sync::Mutex;
use std::thread;

fn withdraw_racy(balance: &Mutex<i64>, amount: i64) -> bool {
    let enough = *balance.lock().unwrap() >= amount; // lock, read, unlock
    if enough {
        thread::yield_now(); // widen the window so the race shows up
        *balance.lock().unwrap() -= amount; // lock again: the check may be stale
        true
    } else {
        false
    }
}

fn withdraw(balance: &Mutex<i64>, amount: i64) -> bool {
    let mut b = balance.lock().unwrap(); // one guard covers check and act
    if *b >= amount {
        *b -= amount;
        true
    } else {
        false
    }
}

fn run(f: fn(&Mutex<i64>, i64) -> bool) -> i64 {
    let balance = Mutex::new(100);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| f(&balance, 100));
        }
    });
    balance.into_inner().unwrap()
}

fn main() {
    let mut worst = 0;
    for _ in 0..200 {
        worst = worst.min(run(withdraw_racy));
    }
    println!("racy: lowest final balance seen = {worst}");

    for _ in 0..200 {
        assert_eq!(run(withdraw), 0);
    }
    println!("fixed: always 0");
}
```

- **A.** Always 0: every read and write goes through the mutex
- **B.** It does not compile, because the guard is dropped between the two `lock()` calls
- **C.** Negative values are possible

<details>
<summary>Answer</summary>

**C.** Negative values are possible

Right. Several threads can pass the check while the balance is still 100, and each then subtracts. In runs of 200 rounds each, the lowest balance seen varied between 0 and -700, depending on timing. The fixed `withdraw` keeps one guard across check and update, and always ends at 0.

▶ Run: `cargo run -p advanced-06-concurrency --example s08_quiz_check_then_act`

</details>

The same shape appears with atomics (`load` then `store`, from the previous section), with `HashMap` lookups followed by inserts under separate locks, and with file-system checks followed by opens.

### Deadlock from lock ordering

Two threads take the same two locks in opposite orders. Each grabs its first lock, then waits forever for the other's:

```rust
use std::sync::Mutex;
use std::thread;

struct Account {
    balance: Mutex<i64>,
}

fn transfer(from: &Account, to: &Account, amount: i64) {
    let mut a = from.balance.lock().unwrap();
    let mut b = to.balance.lock().unwrap(); // waits while still holding `a`
    *a -= amount;
    *b += amount;
}

fn main() {
    let x = Account { balance: Mutex::new(100) };
    let y = Account { balance: Mutex::new(100) };
    thread::scope(|s| {
        s.spawn(|| for _ in 0..100_000 { transfer(&x, &y, 1) });
        s.spawn(|| for _ in 0..100_000 { transfer(&y, &x, 1) });
    });
    println!("finished without deadlock this time");
}
```

▶ Build only: `cargo build -p advanced-06-concurrency --example s08_lock_order_deadlock` (it usually hangs, so the checker only builds it; to watch it: `timeout 5 cargo run -p advanced-06-concurrency --example s08_lock_order_deadlock`)

On a 4-core test machine it hung in every one of five runs (killed by `timeout`), but a lucky schedule can let it finish, which is exactly what makes deadlocks hard to test for. Nothing in the types hints at the problem. The standard fix is a global lock order, for example by id:

```rust
use std::sync::Mutex;
use std::thread;

struct Account {
    id: u32,
    balance: Mutex<i64>,
}

fn transfer(from: &Account, to: &Account, amount: i64) {
    // Always lock the lower id first, whatever the direction.
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut g1 = first.balance.lock().unwrap();
    let mut g2 = second.balance.lock().unwrap();
    let (from_bal, to_bal) = if from.id < to.id { (&mut *g1, &mut *g2) } else { (&mut *g2, &mut *g1) };
    *from_bal -= amount;
    *to_bal += amount;
}

fn main() {
    let x = Account { id: 1, balance: Mutex::new(100) };
    let y = Account { id: 2, balance: Mutex::new(100) };
    thread::scope(|s| {
        s.spawn(|| for _ in 0..100_000 { transfer(&x, &y, 1) });
        s.spawn(|| for _ in 0..100_000 { transfer(&y, &x, 1) });
    });
    let (bx, by) = (*x.balance.lock().unwrap(), *y.balance.lock().unwrap());
    println!("{bx} {by}");
    assert_eq!((bx, by), (100, 100));
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example s08_lock_order_fixed`

Other ways to deadlock in safe Rust: locking a mutex the current thread already holds (often via a scrutinee temporary, see Section 4), waiting on a channel whose last `Sender` you hold yourself, and joining a thread that is waiting for something only you can provide.

### Pitfalls

- Assuming "it compiles" means "it is correct". The compiler rules out data races only.
- Splitting one logical operation across two critical sections.
- Taking multiple locks without a documented order. If you must, acquire them in one place, in one order.
- Calling callbacks or user code while holding a lock; they may try to take it again.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. The exercises are real code in this package. Work in [`src/exercises.rs`](src/exercises.rs): each exercise is a function (Exercise 4 is a type) with a doc comment and a `todo!()` body. Check your work with:

```sh
cargo test -p advanced-06-concurrency                       # your code: fails until you replace every todo!()
cargo test -p advanced-06-concurrency --features solutions  # the reference solutions in src/solutions.rs
```

The tests in [`tests/exercises.rs`](tests/exercises.rs) cover the cases below plus edge cases (zero workers, empty input, overflow). Try each exercise before opening the solution.

### 1. Partial sums with spawn [Level 1]

Write `parallel_sum(n: u64, workers: u64) -> u64` that sums `1..=n` by splitting the range into `workers` pieces, summing each on its own `thread::spawn` thread, and adding the joined results. It must also work when `workers > n` and when `n == 0`. It may panic when `workers == 0`.

<details>
<summary>Hint</summary>

Each closure needs owned bounds (`move`), because `spawn` requires `'static`. `div_ceil` gives a chunk size, and an empty range like `6..=5` sums to 0.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::thread;

pub fn parallel_sum(n: u64, workers: u64) -> u64 {
    assert!(workers > 0, "workers must be at least 1");
    let chunk = n.div_ceil(workers);
    let handles: Vec<_> = (0..workers)
        .map(|w| {
            let start = w * chunk + 1;
            let end = ((w + 1) * chunk).min(n);
            // Each closure captures two u64 by value: Send + 'static.
            thread::spawn(move || (start..=end).sum::<u64>())
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}
```

▶ Checked by `cargo test -p advanced-06-concurrency --features solutions` ([src/solutions.rs](src/solutions.rs))

Every closure captures only two `u64`s by value, so it is `Send + 'static`. Results come back through `join`, whose happens-before edge makes them visible, and no shared state is needed at all.

</details>

### 2. Parallel word count with scoped threads [Level 2]

Write `word_count(lines: &[&str], workers: usize) -> HashMap<String, usize>` that counts lowercase words. Use `thread::scope` so the threads can borrow `lines`, give each thread its own `HashMap`, and merge at the end. Do not use `Mutex`. It may panic when `workers == 0`.

<details>
<summary>Hint</summary>

`lines.chunks(size)` gives disjoint sub-slices. Guard against a chunk size of 0 when `lines` is empty. Merging happens on the calling thread after `join`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::HashMap;
use std::thread;

pub fn word_count(lines: &[&str], workers: usize) -> HashMap<String, usize> {
    assert!(workers > 0, "workers must be at least 1");
    let chunk = lines.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = lines
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    let mut local = HashMap::new();
                    for line in part {
                        for w in line.split_whitespace() {
                            *local.entry(w.to_lowercase()).or_insert(0) += 1;
                        }
                    }
                    local
                })
            })
            .collect();

        let mut total = HashMap::new();
        for h in handles {
            for (w, c) in h.join().unwrap() {
                *total.entry(w).or_insert(0) += c;
            }
        }
        total
    })
}
```

▶ Checked by `cargo test -p advanced-06-concurrency --features solutions` ([src/solutions.rs](src/solutions.rs))

Each thread owns a private map, so there is no contention while counting; the only coordination is the join. The slices are borrowed for `'scope`, which `thread::scope` allows because it joins everything before returning.

</details>

### 3. A two-stage pipeline with clean shutdown [Level 3]

Build producer, parser and consumer stages connected by two channels. The producer sends strings; the parser turns valid numbers into their squares and counts rejects; the main thread collects the squares. `run_pipeline(inputs: Vec<&'static str>) -> (Vec<u64>, usize)` must return `(squares, rejected)` and terminate without any explicit stop message. A number whose square does not fit in a `u64` counts as rejected (the original solution used `n * n`, which panics in debug builds for inputs above 4294967295).

<details>
<summary>Hint</summary>

Shutdown should cascade: when the producer's sender drops, the parser's `for` loop ends; when the parser returns, its sender drops and the consumer's loop ends. Move each sender into the thread that uses it.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::sync::mpsc;
use std::thread;

pub fn run_pipeline(inputs: Vec<&'static str>) -> (Vec<u64>, usize) {
    let (raw_tx, raw_rx) = mpsc::channel::<&str>();
    let (num_tx, num_rx) = mpsc::channel::<u64>();

    let producer = thread::spawn(move || {
        for s in inputs {
            raw_tx.send(s).unwrap();
        }
        // raw_tx dropped here: the parser's loop will end
    });

    let parser = thread::spawn(move || {
        let mut rejected = 0;
        for s in raw_rx {
            match s.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(n)) {
                Some(sq) => num_tx.send(sq).unwrap(),
                None => rejected += 1,
            }
        }
        rejected
        // num_tx dropped here: the collector's loop will end
    });

    let squares: Vec<u64> = num_rx.iter().collect();
    producer.join().unwrap();
    let rejected = parser.join().unwrap();
    (squares, rejected)
}
```

▶ Checked by `cargo test -p advanced-06-concurrency --features solutions` ([src/solutions.rs](src/solutions.rs))

Each channel has exactly one `Sender`, owned by the stage that feeds it, so disconnection flows downstream on its own. With one producer and one parser, order is preserved end to end, which the tests check.

</details>

### 4. A tiny thread pool with graceful Drop [Level 4]

Write `ThreadPool::new(size)` and `execute(f)` where jobs are `Box<dyn FnOnce() + Send + 'static>` sent over one channel and shared by workers through `Arc<Mutex<Receiver<Job>>>`. Dropping the pool must let queued jobs finish and join every worker. Jobs must be able to run in parallel.

<details>
<summary>Hint</summary>

Store the sender in an `Option` so `Drop` can take and drop it first; workers see `Err` from `recv` and exit. Receive in a separate `let` statement so the guard is gone before `job()` runs.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

impl ThreadPool {
    /// Start a pool with `size` workers. Panics if `size == 0`.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "a pool needs at least one worker");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver: Arc<Mutex<Receiver<Job>>> = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|id| {
                let receiver = Arc::clone(&receiver);
                thread::Builder::new()
                    .name(format!("pool-{id}"))
                    .spawn(move || {
                        loop {
                            // The guard is a temporary: it is dropped at the end of
                            // this statement, before the job runs.
                            let msg = receiver.lock().unwrap().recv();
                            match msg {
                                Ok(job) => job(),
                                Err(_) => break, // sender dropped: shut down
                            }
                        }
                    })
                    .unwrap()
            })
            .collect();
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// Queue `f` to run on one of the workers.
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take()); // close the channel first
        for w in self.workers.drain(..) {
            w.join().unwrap();
        }
    }
}
```

▶ Checked by `cargo test -p advanced-06-concurrency --features solutions` ([src/solutions.rs](src/solutions.rs))

`Receiver` is not `Sync`, so the `Mutex` is what makes it shareable. Taking the lock only for `recv` (the guard is a temporary dropped at the `;`) lets jobs run concurrently, unlike the `while let` version from Section 5. Dropping the sender disconnects the channel only after queued jobs are drained, and joining in `Drop` guarantees all 20 jobs ran before the test's assert. The parallelism test starts four jobs that each wait until all four have started; they only finish in time if the pool really runs them at once.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **spawn:** `F: FnOnce() -> T + Send + 'static`, `T: Send + 'static`. `join` returns `Err(payload)` on panic; `panic!` payloads are `&'static str` or `String`.
- **scope:** borrow locals, automatic join, a panic in an unjoined thread makes `scope` panic.
- **Send / Sync:** `T: Sync` iff `&T: Send`. Auto traits; opt out with `PhantomData<*const ()>`, opt in with `unsafe impl`.
- **Locks:** guard lifetime is lock duration. Watch `match` and `while let` scrutinee temporaries; `if let` drops before `else` in edition 2024.
- **Poisoning:** a panic with the guard held poisons the mutex; recover with `into_inner` on the error, or `clear_poison`.
- **Channels:** iteration ends when all senders drop. `sync_channel(n)` for backpressure, `0` for rendezvous.
- **Atomics:** ordering never weakens atomicity. `Relaxed` counters, `Release`/`Acquire` to publish, `SeqCst` for a single total order.
- **Hazards:** no data races in safe Rust, but race conditions and deadlocks remain.

| Tool | Use when | Watch out for |
|---|---|---|
| `thread::spawn` | Work that may outlive the caller | `'static` bound, detached threads killed at exit |
| `thread::scope` | Fork-join over borrowed data | Caller blocks until all threads finish |
| `Arc<Mutex<T>>` | Shared mutable state, short critical sections | Guards held too long, poisoning, contention |
| `Arc<RwLock<T>>` | Read-mostly data with longer reads | `T: Sync` required, OS-defined fairness |
| `mpsc::channel` | Hand ownership to another thread | Unbounded growth, forgotten original `Sender` |
| `mpsc::sync_channel(n)` | Backpressure or rendezvous (`n = 0`) | Sender blocks when full |
| `Atomic*` | Counters, flags, lock-free state | Choosing orderings; load-then-store races |
| `Condvar` | Sleep until a condition holds | Re-check in a loop; update state under the mutex |
| `Barrier` | Phased algorithms | Fewer than `n` callers block forever |
| `OnceLock` / `LazyLock` | One-time global initialization | Initializer must not depend on itself |

**Quiz:** Final check: what does this print?

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::sync_channel::<&str>(0);
    println!("{:?}", tx.try_send("hi"));
    drop(rx);
    println!("{:?}", tx.try_send("hi"));
}
```

- **A.** `Ok(())` then `Err(TrySendError::Disconnected(..))`
- **B.** `Err(TrySendError::Full(..))` then `Err(TrySendError::Disconnected(..))`
- **C.** `Err(TrySendError::Full(..))` twice

<details>
<summary>Answer</summary>

**B.** `Err(TrySendError::Full(..))` then `Err(TrySendError::Disconnected(..))`

Right. A zero-capacity channel has no buffer: `try_send` succeeds only if a receiver is blocked in `recv` at that moment, so the first call reports `Full`. After the receiver is dropped, the channel is disconnected, and the error says so (the value comes back inside either variant).

▶ Run: `cargo run -p advanced-06-concurrency --example s10_quiz_rendezvous_try_send`

</details>

---

Further reading: [The Book, ch. 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) · [Nomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html) · [Nomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html) · [std::thread](https://doc.rust-lang.org/std/thread/index.html) · [std::sync](https://doc.rust-lang.org/std/sync/index.html) · [std::sync::atomic](https://doc.rust-lang.org/std/sync/atomic/index.html) · [Rust Atomics and Locks](https://marabos.nl/atomics/)

[Back to the Advanced Rust overview](../README.md)

[Next: Async Rust](../07-async/README.md)
