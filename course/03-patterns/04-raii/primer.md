# Primer: RAII and guards

*This primer sets up the RAII lesson: where the idea comes from, how to picture a value that owns a resource, how Rust's version differs from C++, Go, Java and Python, and the std APIs the exercises rely on without the lesson teaching them. The lesson follows.*

## The big picture

Programs hold things that must be given back: memory, file handles, sockets, locks, database transactions, a counter that must go back down, a terminal mode that must be restored. The hard part is not releasing them on the happy path. It is releasing them on *every* path: early `return`, `?`, `break`, and a panic halfway through.

RAII ("Resource Acquisition Is Initialization", a name inherited from C++) ties each resource to a value. Creating the value acquires the resource, and destroying the value releases it. Because the compiler knows exactly where every value is destroyed, release happens automatically on every exit path, with no code at the exit sites.

In Rust, RAII is not a pattern you opt into, it is how the language works. `Vec` frees its buffer, `File` closes its descriptor, `MutexGuard` unlocks, all through the `Drop` trait. This lesson is about using that machinery deliberately: drop order, guards, temporaries, writing your own guards, and the limits of `Drop`.

## Mental model

Think of ownership as the resource's lifetime. Wherever the owning value's scope ends, Rust inserts the destructor call:

```text
fn save(path: &str) -> Result<(), Error> {
    let lock = FileLock::acquire(path)?;   acquire: lock taken
    if nothing_to_do() {
        return Ok(());                     exit 1  --+
    }                                                |   every exit runs
    write_all(&lock)?;                     exit 2  --+-> drop(lock): lock released
    Ok(())                                 exit 3  --+   (a panic unwinds through
}                                                        here and runs it too)
```

The same picture covers guards, with one addition: a guard's *existence is the permission*. A `MutexGuard<'_, T>` is the only way to reach the data, and its lifetime parameter ties it to the mutex, so the borrow checker refuses to let the permission outlive the lock (lesson section "Guards: a lifetime that is also a permission").

A second picture is useful for the transaction and pool exercises: a guard that may or may not still hold its payload.

```text
  Lease { item: Some(conn) }   while in use: Deref reaches conn
          |
          +-- dropped     --> drop() takes Some(conn), puts it back in the pool
          +-- detach(self) --> takes Some(conn) out first, returns it;
                               drop() then finds None and does nothing
```

`drop` always runs. What it does depends on what is left inside.

## Why Rust does it this way

- **C** has no destructors. Cleanup is written by hand, often as `goto cleanup;` chains, and every early return is a chance to leak.
- **C++** invented RAII and Rust follows it closely, with one important difference: in C++ a moved-from object still exists and its destructor still runs, so every type needs a valid "empty" state. In Rust a move transfers the destructor along with the value; the old location is simply not dropped.
- **Go** has `defer`, which runs at *function* exit, not block exit, and must be written at every call site. Rust's guards run at the end of the enclosing scope and are attached to the type, so a caller cannot forget them.
- **Java** (`try`-with-resources), **Python** (`with`) and **C#** (`using`) give scoped cleanup, but only where the caller writes the block. Their garbage collectors run finalizers at an unpredictable time, if ever, so nothing important can rely on them.

Rust's trade-offs are covered in the lesson's last sections: `drop` cannot take arguments or return an error, a panic inside `drop` during unwinding aborts the process, and running a destructor is not guaranteed, because leaking (with `mem::forget` or an `Rc` cycle) is safe.

## Before the exercises

**Why the stubs have empty `drop` bodies.** Every other stub panics with `todo!()`, but a `drop` that panicked while a test was already panicking would abort the whole test binary (lesson section "Panicking inside drop while unwinding aborts"), and you would lose every test result at once.

**`Cell<T>`: mutation through a shared reference.** In Exercise 1 several guards point at one counter at the same time, and the test reads the counter while they are alive. `&mut usize` cannot do that, because a mutable borrow must be exclusive. `Cell<T>` is the simplest interior mutability type: `get` copies the value out (so `T` must be `Copy`), `set` writes a new one, and both work through `&Cell<T>`. Through a shared reference it never hands out a reference to the inside, which is why it needs no runtime checks. It is not `Sync`, so it cannot be shared between threads.

```rust
use std::cell::Cell;

fn bump(c: &Cell<usize>) {
    c.set(c.get() + 1); // mutation through a shared reference
}

fn main() {
    let hits = Cell::new(0);
    let a = &hits;
    let b = &hits; // two shared references at once: fine
    bump(a);
    bump(b);
    println!("{}", hits.get()); // 2
    println!("{}", hits.replace(10)); // 2
    println!("{}", hits.into_inner()); // 10
}
```

▶ Run: `cargo run -p patterns-04-raii --example p01_cell_shared_counter`

Try the same guard with `&mut usize` and nesting fails. The error even names the reason: the outer guard's `Drop` will use its borrow at the end of the scope.

```rust
struct Depth<'a> {
    n: &'a mut usize,
}

impl<'a> Depth<'a> {
    fn enter(n: &'a mut usize) -> Depth<'a> {
        *n += 1;
        Depth { n }
    }
}

impl Drop for Depth<'_> {
    fn drop(&mut self) {
        *self.n -= 1;
    }
}

fn main() {
    let mut depth = 0;
    let _outer = Depth::enter(&mut depth);
    let _inner = Depth::enter(&mut depth);
}
```

▶ Must fail with E0499: [snippets/p02_mut_ref_guards_cannot_nest.rs](snippets/p02_mut_ref_guards_cannot_nest.rs)

```text
25 | }
   | - first borrow might be used here, when `_outer` is dropped and runs the `Drop` code for type `Depth`
```

`RefCell<T>`, used for the logs in Exercise 2 and the pool in Exercise 4, is the bigger sibling: it hands out `Ref` and `RefMut` guards and panics if a mutable borrow overlaps any other borrow.

**Lifetimes on guard structs.** `Active<'a>`, `MapTx<'a>` and `Lease<'a, T>` hold a reference, so they carry a lifetime parameter, and the compiler guarantees the guard cannot outlive what it points into. In an impl header where you do not need to name the lifetime, write `'_`: `impl Drop for Active<'_>`.

**`drop(x)` is an ordinary function.** The tests call `drop(g)` to end a guard early. `std::mem::drop` is in the prelude, and its body is empty: it takes ownership, and the value is destroyed when the function returns. `cancel(mut self)` and `commit(mut self)` work the same way. They take `self` by value, adjust a field, and the guard's own `drop` runs at the end of that method, seeing the adjusted field. You cannot call `x.drop()` directly (E0040, lesson section "Things rustc refuses").

**Closures stored in a guard.** In Exercise 2, `defer(|| log.borrow_mut().push("undo 1"))` captures `log` by shared reference, so several pending closures can coexist. Each closure has its own anonymous type, which is why `Defer<F>` is generic, and each `RefCell` borrow lasts only for one `push`. The lesson's section "Defer: a closure that runs on drop" explains why the closure sits in an `Option`.

**The `HashMap` calls in Exercise 3.** `insert` returns the value it replaced as an `Option<V>`: `Some(old)` if the key was there, `None` if it is new. That is exactly what an undo log needs to record. `remove` accepts a `&str` for a `String` key (keys can be looked up by any type they `Borrow` as). The tests build maps with `HashMap::from([(k, v), ...])` and compare them with `assert_eq!`, which checks the same keys with the same values and ignores iteration order.

**`catch_unwind` and `AssertUnwindSafe`.** The tests check that guards run during a panic. `std::panic::catch_unwind(f)` runs `f`, and if `f` panics it unwinds (running destructors, as usual) and returns `Err` instead of continuing to unwind into the test. It is not exception handling: with `panic = "abort"` there is nothing to catch, and it is meant for boundaries like test harnesses and thread pools.

```rust
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // silence the default "panicked at" message
    let mut map: HashMap<&str, i32> = HashMap::new();
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = Noisy("guard");
        map.insert("half", 1);
        panic!("boom");
    })); // drop guard
    println!("{}", r.is_err()); // true
    println!("{map:?}"); // {"half": 1}
}
```

▶ Run: `cargo run -p patterns-04-raii --example p03_catch_unwind`

Notice the map: the panic left it half-updated. That is precisely the risk `catch_unwind` asks you to acknowledge. Its closure must be `UnwindSafe`, a marker trait that `&mut T` does not implement (and neither does a shared reference to a `Cell` or `RefCell`), because code after the catch could observe broken state:

```rust
use std::collections::HashMap;
use std::panic;

fn main() {
    let mut map: HashMap<&str, i32> = HashMap::new();
    let r = panic::catch_unwind(|| {
        map.insert("half", 1);
    });
    println!("{} {}", r.is_ok(), map.len());
}
```

▶ Must fail with E0277: [snippets/p04_closure_not_unwind_safe.rs](snippets/p04_closure_not_unwind_safe.rs)

Wrapping the closure in `AssertUnwindSafe(...)` is your promise that you have thought about it. In Exercise 3 the promise is backed by the transaction: rolling back on drop is what makes the map consistent again after the panic. Unlike the example, the tests do not replace the panic hook, so each caught panic still prints its message to stderr (`cargo test` captures it unless the test fails).

**`Option` as a slot, and `Deref` for a wrapper.** A guard that must give its payload away later (Exercise 4) stores it as `Option<T>`. Four methods do the work: `take()` moves the value out and leaves `None`, `as_ref()` turns `&Option<T>` into `Option<&T>`, `as_mut()` turns `&mut Option<T>` into `Option<&mut T>`, and `expect(msg)` unwraps with a message for the "cannot happen" case. `Deref` and `DerefMut` then let callers use the guard as if it were the payload:

```rust
use std::ops::{Deref, DerefMut};

struct Slot {
    item: Option<String>,
}

impl Deref for Slot {
    type Target = String;
    fn deref(&self) -> &String {
        self.item.as_ref().expect("slot is filled")
    }
}

impl DerefMut for Slot {
    fn deref_mut(&mut self) -> &mut String {
        self.item.as_mut().expect("slot is filled")
    }
}

fn main() {
    let mut s = Slot { item: Some(String::from("conn")) };
    s.push_str("+used"); // auto-deref: Slot to String through DerefMut
    println!("{}", s.len()); // 9
    assert_eq!(*s, "conn+used"); // *s is the String itself
    assert_eq!(&*s, "conn+used"); // &*s is a &String
    let taken: Option<String> = s.item.take(); // moves the value out, leaves None
    println!("{taken:?} {:?}", s.item); // Some("conn+used") None
}
```

▶ Run: `cargo run -p patterns-04-raii --example p05_option_slot_deref`

Method calls auto-deref, which is why the tests can write `a.push_str(..)` on a lease. In the assertions, `*a` names the `String` itself and `&*b` reborrows it as `&String`; both compare with a string literal because `String` implements `PartialEq` with `&str` and `str`.

**`?` on an `Option`, and a borrow that ends at the semicolon.** In a function returning `Option`, `?` returns `None` early. `self.free.borrow_mut().pop()?` also creates a `RefMut` temporary that is dropped at the end of that statement, so the pool's `RefCell` is free again before the lease is returned. If a lease kept the `RefMut` instead, the next `lease()` would panic on a second mutable borrow, which is what the exercise's "must never stay borrowed" rule is about. The lesson's section "Temporaries, guards and the 2024 edition" has the full rules for when temporaries die.

## Words to know

- **RAII**: tying a resource to a value, acquired on creation and released when the value is dropped.
- **destructor / drop**: the code that runs when a value goes out of scope: the value's own `Drop::drop`, then its fields' destructors.
- **guard**: a value whose existence grants access or keeps a state active, undone on drop (`MutexGuard`, `RefMut`, your `Active`).
- **scope**: the region of code where a binding lives; for most bindings, up to the closing brace of the block.
- **unwinding**: what a panic does by default: walk back up the stack, dropping every live value, until a `catch_unwind` or the thread's top.
- **abort**: ending the process immediately with no destructors; what happens on a panic inside `drop` during unwinding, or with `panic = "abort"`.
- **interior mutability**: changing data through a shared reference, with `Cell`, `RefCell`, `Mutex` and friends.
- **unwind safety**: whether code that catches a panic could observe broken invariants; expressed by the `UnwindSafe` marker trait.
- **undo log**: a record of previous values, replayed to roll a change back.
- **leak**: a value that is never dropped; safe in Rust, so `Drop` is not a guarantee.

## Common misconceptions

- **"Drop always runs."** Not after `mem::forget`, in an `Rc` cycle, on abort, or on `std::process::exit`. Never rely on `Drop` for memory safety (lesson section "Leaks are safe, so Drop is not a guarantee").
- **"`let _ = guard();` keeps the guard alive."** `_` does not bind; the value is dropped at once. Use a named binding such as `_g`.
- **"`catch_unwind` is try/catch."** It catches unwinding panics only, needs an unwind-safe closure, and does nothing with `panic = "abort"`. Use `Result` for errors.
- **"A guard needs `&mut` to change state on drop."** A `&Cell` or `&RefCell` works and allows nesting; `&mut` is for guards that should be the only way in, like the lesson's restore guard.
- **"Moving a value runs its destructor."** A move transfers ownership; the destructor runs once, wherever the final owner's scope ends.
- **"`drop` can report failure."** It returns `()`. Offer an explicit `finish()` or `commit()` that returns `Result`, and keep `drop` as the best-effort fallback (lesson section "Explicit finish plus best-effort drop").

## Where to go next

- [The Book: Running Code on Cleanup with the Drop Trait](https://doc.rust-lang.org/book/ch15-03-drop.html).
- [The Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html), the precise rules for drop order and temporary scopes.
- [std::cell](https://doc.rust-lang.org/std/cell/index.html), the module overview of `Cell`, `RefCell` and interior mutability.
- [std::panic::catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html), with the notes on `UnwindSafe` and abort.
