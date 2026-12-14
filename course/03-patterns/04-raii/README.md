*Rust Design Patterns · Deep dive 4 of 13*

# RAII and guards

In Rust, RAII is not a pattern you opt into: it is what ownership does. This page is about using it on purpose. You will learn the exact drop order rules, how guards like `MutexGuard` and `RefMut` turn a lifetime into a critical section, what the 2024 edition changed about temporaries, how to write defer, restore and transaction guards, how destructors meet panics, why leaking is safe (and what that forbids), and where `Drop` stops being enough. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is the Cargo package `patterns-04-raii` (run the commands from the repository root).

- Every runnable code block is an example in [examples/](examples/). The line under the block names it: `cargo run -p patterns-04-raii --example <name>`. Examples with deterministic output record it in an `// expect-stdout:` header; examples that are meant to panic say `// expect: panic`.
- Every block that must fail to compile (or warn) is in [snippets/](snippets/), with the error it must produce in its first lines. For quizzes the link sits inside the answer, so it does not give the answer away.
- The edition 2021 behaviour this page mentions (Section 4) was checked by compiling the same examples with `rustc --edition 2021`; the course itself builds everything with edition 2024.
- The exercises of Section 9 are in [src/exercises.rs](src/exercises.rs): fill in the `todo!()`s and run `cargo test -p patterns-04-raii`. Reference solutions are in [src/solutions.rs](src/solutions.rs) (`cargo test -p patterns-04-raii --features solutions`).
- `cargo xtask check course/03-patterns/04-raii` runs every example, compiles every snippet and runs the tests against the solutions.

**Sections:** [1 · RAII in Rust](#s1) · [2 · Drop order](#s2) · [3 · Guards](#s3) · [4 · Temporaries and 2024](#s4) · [5 · Your own guards](#s5) · [6 · Panics and unwinding](#s6) · [7 · Leaks are safe](#s7) · [8 · Limits of Drop](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## RAII in Rust: the resource lives exactly as long as the value

RAII ("resource acquisition is initialization") comes from C++: acquire a resource in a constructor, release it in the destructor, and let scope decide when. The name is about the wrong half. What matters is *release is tied to the end of a value's life*. In Rust that tie is enforced by ownership: every value has exactly one owner, and when the owner goes away the compiler inserts a call to the value's destructor (its "drop glue"). You never write `finally`, `defer`, `using` or `with`. The compiler emits the cleanup on every exit path: falling off the end, `return`, `?`, `break`, `continue`, and unwinding from a panic.

You hook into this with the `Drop` trait. Its one method takes `&mut self` and returns nothing:

```rust
struct Conn {
    name: &'static str,
}

impl Conn {
    fn open(name: &'static str) -> Conn {
        println!("open {name}");
        Conn { name }
    }
}

impl Drop for Conn {
    fn drop(&mut self) {
        println!("close {}", self.name);
    }
}

fn parse(input: &str) -> Result<i32, std::num::ParseIntError> {
    let _db = Conn::open("db");
    let n: i32 = input.trim().parse()?; // early exit through ?
    if n < 0 {
        return Ok(0); // early exit through return
    }
    let _cache = Conn::open("cache");
    Ok(n * 2)
}

fn main() {
    println!("{:?}", parse("21"));
    println!("{:?}", parse("x"));
    println!("{:?}", parse("-5"));
}
```

▶ Run: `cargo run -p patterns-04-raii --example s01_conn_every_exit_path`

```text
open db
open cache
close cache
close db
Ok(42)
open db
close db
Err(ParseIntError { kind: InvalidDigit })
open db
close db
Ok(0)
```

Three exit paths, and `close db` runs on each of them without a single line of cleanup code in `parse`. `_cache` is only closed on the path where it was opened, because on the other paths it never existed. This is the core advantage over `try/finally`: the cleanup is attached to the value, not to a block of code you have to keep in sync with it.

### What std types do on drop

Most std handles release something on drop, but not all of them do the "obvious" thing. Know these before you build on them:

| Type | What drop does |
|---|---|
| `Box`, `Vec`, `String` | Drops the contents, then frees the heap allocation. |
| `File`, `TcpStream` | Closes the file descriptor or socket. Errors from closing are ignored (see Section 8). |
| `MutexGuard`, `RwLock` guards | Unlocks. If the thread is panicking, the lock is also marked poisoned (for an `RwLock`, only by a write guard). |
| `Ref`, `RefMut` | Gives the borrow back to the `RefCell`. |
| `Rc`, `Arc` | Decrements the strong count; drops the value when it reaches zero. |
| `mpsc::Sender` | When the last sender is gone, the receiver's `recv()` returns `Err`. Dropping is how you say "no more messages". |
| `thread::JoinHandle` | Detaches the thread. It does **not** join. The thread keeps running. |
| `process::Child` | Nothing. The child process keeps running and is not waited for. Call `wait` or `kill` yourself. |

> The last two rows are the classic surprise. A handle whose drop would block (joining a thread, waiting for a process) is usually designed *not* to block on drop, because a destructor that can hang is worse than one that does nothing. The API Guidelines state this as C-DTOR-BLOCK: destructors that may block have alternatives.

**Quiz:** Using the `Conn` type from above, what does this print?

```rust
struct Conn(&'static str);
impl Conn {
    fn open(name: &'static str) -> Conn { println!("open {name}"); Conn(name) }
}
impl Drop for Conn { fn drop(&mut self) { println!("close {}", self.0); } }

fn main() {
    let names = ["a", "b", "c"];
    for i in 0..3 {
        let _c = Conn::open(names[i]);
        if i == 1 {
            break;
        }
        println!("body {i}");
    }
}
```

- **A.** open a, body 0, close a, open b, body 1, close b
- **B.** open a, body 0, close a, open b, close b
- **C.** open a, body 0, open b, close b, close a

<details>
<summary>Answer</summary>

**B.** open a, body 0, close a, open b, close b

Right. Each iteration is its own scope, so `_c` is dropped at the end of every iteration, and `break` is just another exit from that scope: `close b` still runs.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s01_break_in_loop`

</details>

**Quiz:** What does this print?

```rust
struct Conn(&'static str);
impl Conn {
    fn open(name: &'static str) -> Conn { println!("open {name}"); Conn(name) }
}
impl Drop for Conn { fn drop(&mut self) { println!("close {}", self.0); } }

fn main() {
    let _ = Conn::open("a");
    let _b = Conn::open("b");
    println!("work");
}
```

- **A.** open a, open b, work, close b, close a
- **B.** open a, close a, open b, work, close b
- **C.** It does not compile: `_` needs a type annotation

<details>
<summary>Answer</summary>

**B.** open a, close a, open b, work, close b

Right. `_` is not a variable, it is a pattern that binds nothing. The value is a temporary, so it is dropped at the end of the `let` statement. `_b` is a real binding (the underscore only silences the unused warning) and lives to the end of `main`.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s01_let_underscore_temp`

</details>

<a id="s2"></a>

## Drop order, precisely

Drop order is part of the language, specified in the Reference, and you can rely on it. It matters as soon as one value depends on another: a statement on its connection, a guard on its lock, a worker pool on its job channel. Here is one program that exercises most of the rules:

```rust
#![allow(dead_code)]
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Pair {
    a: N,
    b: N,
}
fn make(s: &'static str) -> N {
    N(s)
}

fn main() {
    let _x = N("x");
    let _ = N("underscore");
    let p = Pair { a: N("p.a"), b: N("p.b") };
    let t = (N("t.0"), N("t.1"));
    let arr = [N("arr0"), N("arr1")];
    let len = make("temp").0.len();
    println!("len {len}");
    let q = Pair { a: N("q.a"), b: N("q.b") };
    let moved = q.a;
    drop(moved);
    println!("end of main");
    let _ = (&p, &t, &arr);
}
```

▶ Run: `cargo run -p patterns-04-raii --example s02_drop_order_rules`

```text
drop underscore
drop temp
len 4
drop q.a
end of main
drop q.b
drop arr0
drop arr1
drop t.0
drop t.1
drop p.a
drop p.b
drop x
```

The rules, as rustc applies them:

- **Locals** are dropped at the end of their scope in **reverse** declaration order. Later values may borrow earlier ones, so they must go first.
- **Struct and enum fields** are dropped in **declaration** order (for an enum, the fields of the active variant). If the type itself implements `Drop`, its `drop` runs *first*, while all fields are still intact, then the fields are dropped.
- **Tuples, arrays and `Vec`** drop their elements in index order. `Box<T>` drops the `T`, then frees the memory.
- **Temporaries** are dropped at the end of the enclosing statement (the semicolon), unless the `let` extends them, as in `let r = &make("x");`. Section 4 covers the exceptions.
- **Moved-out values** are not dropped by the old owner. A **partially moved** struct drops only the fields still in it, at the struct's normal position (`q.b` above).
- **Shadowing** does not drop anything: the shadowed value lives to the end of the scope. **Assignment** drops the old value right away: the new value is evaluated first, then the old one is dropped, then the new one moves in.
- **Function parameters** are dropped after the body's locals, in reverse declaration order.
- **Closures** drop the values they captured by move when the closure itself is dropped.

> If you come from C++: C++ destroys members in *reverse* declaration order, Rust drops fields in declaration order. Porting a class whose members depend on each other without reordering the fields will change behaviour.

### Making order a design tool

When field order alone is not enough, implement `Drop` on the container and do the dependent steps by hand, because your `drop` runs before any field is dropped. The standard example is a worker pool: the workers loop until the job channel closes, so the sender must be dropped *before* joining them. Wrapping it in `Option` lets `drop` take it out early:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

struct Pool {
    jobs: Option<Sender<usize>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    fn new(n: usize, total: Arc<AtomicUsize>) -> Pool {
        let (tx, rx) = channel::<usize>();
        let rx: Arc<Mutex<Receiver<usize>>> = Arc::new(Mutex::new(rx));
        let workers = (0..n)
            .map(|_| {
                let rx = Arc::clone(&rx);
                let total = Arc::clone(&total);
                thread::spawn(move || loop {
                    // The guard is a temporary: unlocked at the end of this statement.
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(x) => {
                            total.fetch_add(x, Ordering::SeqCst);
                        }
                        Err(_) => break, // all senders gone
                    }
                })
            })
            .collect();
        Pool { jobs: Some(tx), workers }
    }

    fn submit(&self, x: usize) {
        self.jobs.as_ref().unwrap().send(x).unwrap();
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        drop(self.jobs.take()); // 1. close the channel
        for w in self.workers.drain(..) {
            w.join().unwrap(); // 2. wait for workers to drain it
        }
    }
}

fn main() {
    let total = Arc::new(AtomicUsize::new(0));
    {
        let pool = Pool::new(3, Arc::clone(&total));
        for x in 1..=100 {
            pool.submit(x);
        }
    } // Pool::drop runs here and blocks until all jobs are done
    println!("{}", total.load(Ordering::SeqCst)); // 5050
}
```

▶ Run: `cargo run -p patterns-04-raii --example s02_worker_pool_drop`

Swap the two steps in `drop` and the program hangs forever: each worker waits for a message that can never arrive because the pool still holds the sender. Notice also the comment in the worker loop. Writing `let job = rx.lock().unwrap().recv();` releases the lock at the semicolon, so other workers can receive while this one works. Matching directly on `rx.lock().unwrap().recv()` would hold the lock for the whole match (Section 4).

**Quiz:** What does this print, line by line?

```rust
#![allow(dead_code)]
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("{}", self.0); } }
struct Car {
    engine: N,
    wheels: N,
}
impl Drop for Car {
    fn drop(&mut self) {
        println!("car");
    }
}

fn main() {
    let _a = N("a");
    let _car = Car { engine: N("engine"), wheels: N("wheels") };
    let _b = N("b");
}
```

- **A.** b, car, engine, wheels, a
- **B.** b, wheels, engine, car, a
- **C.** a, car, engine, wheels, b
- **D.** b, engine, wheels, car, a

<details>
<summary>Answer</summary>

**A.** b, car, engine, wheels, a

Right. Locals go in reverse (`_b`, `_car`, `_a`). For the car, its own `Drop::drop` runs first with the fields still alive, then the fields are dropped in declaration order.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s02_struct_drop_first`

</details>

**Quiz:** What does this print?

```rust
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("{}", self.0); } }

fn main() {
    let a = N("a");
    let _ = a;
    println!("after let _");
    let b = N("b");
    let _c = b;
    println!("end");
}
```

- **A.** a, after let \_, end, b
- **B.** after let \_, end, b, a
- **C.** after let \_, end, a, b

<details>
<summary>Answer</summary>

**B.** after let \_, end, b, a

Right. `let _ = a;` does not move `a` at all: the `_` pattern binds nothing, so the place expression `a` is never read. `a` lives on. `let _c = b;` does move `b` into `_c`, which was declared after `a` and so is dropped first.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s02_let_underscore_place`

</details>

**Quiz:** Partial moves and assignment. What does this print?

```rust
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("{}", self.0); } }
struct Pair {
    x: N,
    y: N,
}

fn main() {
    let mut p = Pair { x: N("x1"), y: N("y1") };
    let taken = p.x;
    p.x = N("x2");
    p.y = N("y2");
    drop(taken);
    println!("end");
}
```

- **A.** x1, y1, end, x2, y2
- **B.** y1, x1, end, x2, y2
- **C.** It does not compile: `p` is partially moved

<details>
<summary>Answer</summary>

**B.** y1, x1, end, x2, y2

Right. `p.x = N("x2")` reinitializes a moved-out field, so there is nothing to drop. `p.y = N("y2")` overwrites a live value, so `y1` is dropped right there. Then `taken` (x1) is dropped explicitly, and at the end `p` drops its fields in order.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s02_partial_move_assign`

</details>

<a id="s3"></a>

## Guards: a lifetime that is also a permission

A guard is an RAII value whose existence *is* the access. `Mutex::lock` does not give you `&mut T`; it gives you a `MutexGuard<'_, T>` that implements `Deref<Target = T>` and `DerefMut`. While the guard is alive you can reach the data, and when it drops the lock is released. The `'_` lifetime ties the guard to the mutex, so the borrow checker guarantees the guard cannot outlive the lock it holds. The same shape appears in `RwLockReadGuard`/`RwLockWriteGuard`, in `Ref`/`RefMut` from `RefCell`, and in many crates (database transactions, pooled connections, span guards in tracing).

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1, 2, 3]);
    {
        let mut g = m.lock().unwrap(); // MutexGuard<Vec<i32>>
        g.push(4); // DerefMut gives &mut Vec<i32>
        println!("locked: {}", m.try_lock().is_err()); // locked: true
    } // g dropped: unlocked
    println!("locked: {}", m.try_lock().is_err()); // locked: false

    m.lock().unwrap().push(5); // temporary guard, unlocked at the ';'
    let len = m.lock().unwrap().len(); // same: only len survives
    println!("len {len}"); // len 5

    let g = m.lock().unwrap();
    let first = g[0];
    drop(g); // end the critical section early
    println!("{first} {}", m.try_lock().is_ok()); // 1 true
}
```

▶ Run: `cargo run -p patterns-04-raii --example s03_mutex_guard_scope`

The scope of the guard is the critical section. Three ways to keep it short: a block, a one-statement temporary, or an explicit `drop(guard)`. `drop` is not magic: `std::mem::drop` has an empty body (it is essentially `pub fn drop<T>(_x: T) {}`; in current std it is also declared `const`). Moving the guard into a function that ends immediately is what releases it.

### Holding a guard too long

The failure mode of guards is not forgetting to release; it is releasing too late. With `Mutex`, locking again on the same thread while a guard is alive is documented as unspecified: the second `lock` will not return, and it may deadlock or panic. With `RefCell` the outcome is a deterministic panic, which makes it easy to show. A `for` loop keeps the temporaries of its iterator expression alive for the whole loop:

```rust
use std::cell::RefCell;

fn main() {
    let items = RefCell::new(vec![1, 2, 3]);
    for x in items.borrow().iter() {
        if *x == 2 {
            items.borrow_mut().push(20); // the Ref from borrow() is still alive
        }
    }
}
```

▶ Run: `cargo run -p patterns-04-raii --example s03_refcell_for_loop_panic`

```text
thread 'main' (9969) panicked at src/main.rs:7:19:
RefCell already borrowed
```

(Since recent releases the panic header includes the thread id in parentheses; the number differs on every run.) The fix is to finish with the shared borrow before taking the exclusive one: compute what you need first (`let wants = items.borrow().contains(&2);`), then mutate. If you need to iterate and mutate, collect the decisions into a local `Vec` and apply them after the loop.

### Projecting a guard

`Ref::map` and `RefMut::map` turn a guard for the whole value into a guard for a part, keeping the borrow alive. This lets you return a guard to a field without exposing the container:

```rust
use std::cell::{Ref, RefCell};

struct Settings {
    name: String,
    retries: u32,
}

struct App {
    settings: RefCell<Settings>,
}

impl App {
    fn name(&self) -> Ref<'_, String> {
        Ref::map(self.settings.borrow(), |s| &s.name)
    }
}

fn main() {
    let app = App {
        settings: RefCell::new(Settings { name: "svc".into(), retries: 3 }),
    };
    {
        let n = app.name();
        println!("{} {}", *n, app.settings.try_borrow_mut().is_err()); // svc true
    }
    app.settings.borrow_mut().retries += 1;
    println!("{}", app.settings.borrow().retries); // 4
}
```

▶ Run: `cargo run -p patterns-04-raii --example s03_ref_map_projection`

> A `std::sync::MutexGuard` is `!Send`, so holding one across an `.await` makes the future `!Send`, and a multithreaded executor will reject it. That compile error is really a design hint: release the guard before awaiting, or use an async-aware mutex whose guard is meant to be held across awaits.

**Quiz:** Does this compile, and if so what does it print?

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(1);
    let _ = m.lock().unwrap();
    println!("{}", m.try_lock().is_ok());
}
```

- **A.** It prints `false`: the guard is held by `_`
- **B.** It prints `true` with no diagnostics
- **C.** It does not compile: rustc rejects a non-binding let on a lock

<details>
<summary>Answer</summary>

**C.** It does not compile: rustc rejects a non-binding let on a lock

Right. The guard would be dropped immediately, which is almost always a bug, so rustc has the deny-by-default lint `let_underscore_lock`: "error: non-binding let on a synchronization lock". It suggests `let _unused = ...` to hold it or `drop(...)` to make the immediate release explicit.

▶ Must fail to compile: [snippets/quiz_s03_let_underscore_lock.rs](snippets/quiz_s03_let_underscore_lock.rs)

</details>

**Quiz:** What happens here?

```rust
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2]);
    println!("{}", c.borrow().len() + c.borrow_mut().len());
}
```

- **A.** Prints 4: each guard is dropped as soon as `len()` returns
- **B.** Panics with "RefCell already borrowed"
- **C.** Compile error: cannot borrow `c` mutably while it is borrowed

<details>
<summary>Answer</summary>

**B.** Panics with "RefCell already borrowed"

Right. The `Ref` returned by `borrow()` is a temporary, and temporaries live until the end of the enclosing statement, not until the method call that used them returns. So it is still alive when `borrow_mut()` runs. The borrow checker cannot see this: `RefCell` moves the check to run time.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s03_two_guards_one_statement`

</details>

<a id="s4"></a>

## Temporaries, guards and the 2024 edition

Most guard bugs are temporary-lifetime bugs. The base rule is simple: a temporary lives until the end of the enclosing statement. The places where that rule bends are exactly where a guard can outlive your intent. The 2024 edition fixed two of them and left one alone.

### Fixed in 2024: `if let` scrutinee temporaries

Up to edition 2021, the temporaries in an `if let` scrutinee lived until the end of the whole `if let ... else ...`, including the `else` block. In 2024 they are dropped before the `else` block runs.

```rust
use std::cell::RefCell;

fn main() {
    let d: RefCell<Vec<i32>> = RefCell::new(vec![]);
    if let Some(first) = d.borrow().first().copied() {
        println!("first {first}");
    } else {
        d.borrow_mut().push(0); // fine in 2024: the Ref is already gone
        println!("pushed");
    }
    println!("{:?}", d.borrow());
}
```

▶ Run: `cargo run -p patterns-04-raii --example s04_if_let_else_2024`

```text
pushed
[0]
```

Compiled with `--edition 2021`, the same program panics in the `else` branch, because the `Ref` from `d.borrow()` is still alive there:

```text
thread 'main' (10011) panicked at src/main.rs:8:11:
RefCell already borrowed
```

Note what did *not* change: in the *then* block the scrutinee temporaries are still alive, because the pattern bindings may borrow from them. Calling `borrow_mut()` inside the `Some` arm still panics in both editions.

### Fixed in 2024: tail expression temporaries

The tail expression of a block (the final expression without a semicolon) used to keep its temporaries alive until after the block's locals were dropped. That made this function fail to compile in 2021:

```rust
use std::cell::RefCell;

fn len() -> usize {
    let c = RefCell::new(String::from("abc"));
    c.borrow().len()
}

fn main() {
    println!("{}", len()); // 3
}
```

▶ Run: `cargo run -p patterns-04-raii --example s04_tail_expr_2024`

In 2024 it compiles and prints `3`. In 2021 rustc reports:

```text
error[E0597]: `c` does not live long enough
 --> src/main.rs:5:5
  |
4 |     let c = RefCell::new(String::from("abc"));
  |         - binding `c` declared here
5 |     c.borrow().len()
  |     ^---------
  |     |
  |     borrowed value does not live long enough
  |     a temporary with access to the borrow is created here ...
6 | }
  | -
  | |
  | `c` dropped here while still borrowed
  | ... and the borrow might be used here, when that temporary is dropped and runs the destructor for type `Ref<'_, String>`
```

The same change reorders drops you can observe: in 2024 the tail expression's temporaries are dropped *before* the block's locals, in 2021 after them. The second quiz at the end of this section shows it. When migrating, `cargo fix --edition` uses the `if_let_rescope` and `tail_expr_drop_order` lints (both in the `rust-2024-compatibility` group) to flag code whose drop timing changes.

### Not changed: `match` and `while let` keep the guard

The scrutinee of a `match` keeps its temporaries alive for the entire `match`, all arms included. This is deliberate (arms may borrow from the scrutinee) and is unchanged in 2024. With a lock, it means the lock is held while every arm runs:

```rust
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(Vec::<i32>::new());
    match c.borrow().len() {
        0 => c.borrow_mut().push(1), // panics: the Ref lives for the whole match
        _ => {}
    }
    println!("{:?}", c.borrow());
}
```

▶ Run: `cargo run -p patterns-04-raii --example s04_match_scrutinee_panic`

```text
thread 'main' (7739) panicked at src/main.rs:6:16:
RefCell already borrowed
```

The match scrutinee is `usize`, so nothing borrows from it, but the rule is syntactic: the `Ref` temporary lives to the end of the `match` regardless. The fix is the same one that keeps critical sections short everywhere: bind the value first.

```rust
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(Vec::<i32>::new());
    let len = c.borrow().len(); // guard dropped at this ';'
    match len {
        0 => c.borrow_mut().push(1),
        _ => {}
    }
    println!("{:?}", c.borrow()); // [1]
}
```

▶ Run: `cargo run -p patterns-04-raii --example s04_bind_before_match`

> With a real `Mutex` the `match` version is worse than a panic: the second `lock()` on the same thread does not return. Treat "a method call on a guard in a `match` or `while let` scrutinee" as a code smell and bind first.

**Quiz:** On the 2024 edition, what happens?

```rust
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(vec![1, 2]);
    while let Some(x) = c.borrow_mut().pop() {
        println!("{x} left {}", c.borrow().len());
    }
}
```

- **A.** Prints "2 left 1" then "1 left 0"
- **B.** Panics with "RefCell already mutably borrowed" on the first iteration
- **C.** Panics only on the 2021 edition; 2024 shortened this scope

<details>
<summary>Answer</summary>

**B.** Panics with "RefCell already mutably borrowed" on the first iteration

Right. A `while let` scrutinee's temporaries live through the loop body, like a `match`. The 2024 change was specific to `if let` (and its `else`). Both editions panic here. Fix: `loop { let next = c.borrow_mut().pop(); let Some(x) = next else { break }; ... }`.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s04_while_let_guard`

</details>

**Quiz:** On the 2024 edition, what does this print?

```rust
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }

fn f() -> usize {
    let _local = N("local");
    N("temp").0.len()
}

fn main() {
    println!("{}", f());
}
```

- **A.** drop local, drop temp, 4
- **B.** drop temp, drop local, 4
- **C.** 4, drop temp, drop local

<details>
<summary>Answer</summary>

**B.** drop temp, drop local, 4

Right. In 2024 the tail expression's temporaries are dropped before the block's locals. On 2021 the same program prints "drop local" first, then "drop temp". Both happen before `f` returns, so `4` is printed last.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s04_tail_drop_order`

</details>

<a id="s5"></a>

## Writing your own guards

Three shapes cover almost every custom guard: run something at scope exit (defer), change state and change it back (restore), and do work that is undone unless confirmed (transaction).

### Defer: a closure that runs on drop

```rust
#[must_use = "the closure runs when this guard is dropped; bind it with let _name = ..."]
struct Defer<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> Drop for Defer<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}

fn defer<F: FnOnce()>(f: F) -> Defer<F> {
    Defer(Some(f))
}

fn work(fail: bool) -> Result<(), String> {
    println!("start");
    let _end = defer(|| println!("cleanup 1"));
    let _end2 = defer(|| println!("cleanup 2"));
    if fail {
        return Err("failed".into());
    }
    println!("finished");
    Ok(())
}

fn main() {
    println!("{:?}", work(false));
    println!("{:?}", work(true));
}
```

▶ Run: `cargo run -p patterns-04-raii --example s05_defer_guard`

```text
start
finished
cleanup 2
cleanup 1
Ok(())
start
cleanup 2
cleanup 1
Err("failed")
```

Two details. The closure is stored in an `Option` because `drop` gets `&mut self` and calling an `FnOnce` needs ownership; `take()` moves it out. And the type is `#[must_use]`, which catches the expression statement `defer(...);`. Watch out, though: the compiler's suggested fix for that warning is wrong for guards.

```rust
#[must_use = "the closure runs when this guard is dropped; bind it with let _name = ..."]
struct Defer<F: FnOnce()>(Option<F>);
impl<F: FnOnce()> Drop for Defer<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}
fn defer<F: FnOnce()>(f: F) -> Defer<F> {
    Defer(Some(f))
}

fn main() {
    defer(|| println!("a")); // warning, and runs right here
    println!("end");
}
```

▶ Compiles with a warning: [snippets/s05_defer_discarded_warns.rs](snippets/s05_defer_discarded_warns.rs). To see that the closure runs at once (it prints `a` before `end`): `cargo run -p patterns-04-raii --example s05_defer_discarded`

```text
warning: unused `Defer` that must be used
  --> src/main.rs:15:5
   |
15 |     defer(|| println!("a")); // warning, and runs right here
   |     ^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: the closure runs when this guard is dropped; bind it with let _name = ...
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
15 |     let _ = defer(|| println!("a")); // warning, and runs right here
   |     +++++++
```

Following that help (`let _ = defer(...)`) silences the warning and still runs the closure immediately. That is why the `must_use` message should tell the reader what to do instead. The scopeguard crate packages this pattern as a `defer!` macro and a `guard` function, with variants that run only on success or only on unwind.

### Restore: borrow `&mut`, change, change back

A restore guard holds `&mut` to some state, modifies it on creation and undoes the modification on drop. Implementing `Deref`/`DerefMut` to the state makes the guard the *only* way to touch the state while it is active, which the borrow checker enforces for free. A pretty printer's indentation is the textbook case:

```rust
use std::ops::{Deref, DerefMut};

struct Printer {
    depth: usize,
    out: String,
}

impl Printer {
    fn line(&mut self, s: &str) {
        for _ in 0..self.depth {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn indent(&mut self) -> Indent<'_> {
        self.depth += 1;
        Indent { p: self }
    }
}

struct Indent<'a> {
    p: &'a mut Printer,
}

impl Drop for Indent<'_> {
    fn drop(&mut self) {
        self.p.depth -= 1;
    }
}

impl Deref for Indent<'_> {
    type Target = Printer;
    fn deref(&self) -> &Printer {
        self.p
    }
}

impl DerefMut for Indent<'_> {
    fn deref_mut(&mut self) -> &mut Printer {
        self.p
    }
}

fn main() {
    let mut p = Printer { depth: 0, out: String::new() };
    p.line("fn main() {");
    {
        let mut body = p.indent();
        body.line("if ok {");
        {
            let mut inner = body.indent(); // nests through DerefMut
            inner.line("go();");
        }
        body.line("}");
    }
    p.line("}");
    print!("{}", p.out);
}
```

▶ Run: `cargo run -p patterns-04-raii --example s05_restore_indent`

```text
fn main() {
  if ok {
    go();
  }
}
```

You cannot forget to dedent, and you cannot call `p.line` while `body` exists, because `body` holds the unique borrow. The same shape restores a working directory, a terminal mode, a "currently rendering" flag, or a recursion depth counter.

### Transaction: roll back unless committed

A transaction guard applies changes eagerly and undoes them in `drop` unless `commit(self)` was called. Taking `self` by value is the important part: after committing, the guard is gone, so nothing can be added to a committed transaction.

```rust
struct Tx<'a> {
    log: &'a mut Vec<String>,
    mark: usize,
    committed: bool,
}

impl<'a> Tx<'a> {
    fn begin(log: &'a mut Vec<String>) -> Tx<'a> {
        let mark = log.len();
        Tx { log, mark, committed: false }
    }
    fn push(&mut self, entry: &str) {
        self.log.push(entry.to_string());
    }
    fn commit(mut self) {
        self.committed = true;
    } // self dropped here, with committed == true
}

impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.log.truncate(self.mark);
            println!("rolled back to {}", self.mark);
        }
    }
}

fn transfer(log: &mut Vec<String>, amount: i32) -> Result<(), String> {
    let mut tx = Tx::begin(log);
    tx.push("debit");
    if amount > 100 {
        return Err(format!("limit exceeded: {amount}")); // tx dropped: rollback
    }
    tx.push("credit");
    tx.commit();
    Ok(())
}

fn main() {
    let mut log = Vec::new();
    println!("{:?}", transfer(&mut log, 50));
    println!("{:?}", transfer(&mut log, 500));
    println!("{log:?}");
}
```

▶ Run: `cargo run -p patterns-04-raii --example s05_transaction_guard`

```text
Ok(())
rolled back to 2
Err("limit exceeded: 500")
["debit", "credit"]
```

A flag is the robust way to disarm the guard. The alternative is `fn commit(self) { std::mem::forget(self) }`, which skips `Drop` entirely. That works here because `Tx` only holds a reference and a `usize`, but the moment the guard owns something (a buffer, an `Arc`, a file), `forget` leaks it too. Prefer the flag, or keep owned parts in `Option` fields that `commit` takes out.

**Quiz:** Using the `Tx` type above, what does this `main` print?

```rust
struct Tx<'a> {
    log: &'a mut Vec<String>,
    mark: usize,
    committed: bool,
}
impl<'a> Tx<'a> {
    fn begin(log: &'a mut Vec<String>) -> Tx<'a> {
        let mark = log.len();
        Tx { log, mark, committed: false }
    }
    fn push(&mut self, entry: &str) {
        self.log.push(entry.to_string());
    }
    fn commit(mut self) {
        self.committed = true;
    }
}
impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.log.truncate(self.mark);
        }
    }
}

fn main() {
    let mut log = vec![String::from("init")];
    {
        let mut tx = Tx::begin(&mut log);
        tx.push("a");
        tx.push("b");
    }
    let mut tx = Tx::begin(&mut log);
    tx.push("c");
    tx.commit();
    println!("{log:?}");
}
```

- **A.** ["init", "a", "b", "c"]
- **B.** ["init", "c"]
- **C.** It does not compile: `log` is still mutably borrowed by the second `tx`

<details>
<summary>Answer</summary>

**B.** ["init", "c"]

Right. The first transaction ends at its block without a commit, so it truncates back to length 1. The second one commits. And it compiles: `tx.commit()` consumes `tx`, so its borrow of `log` ends before the `println!`.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s05_tx_rollback_commit`

</details>

**Quiz:** Now the transaction owns its buffer and `commit` should hand it back. What does rustc say?

```rust
struct Tx {
    pending: Vec<String>,
}

impl Drop for Tx {
    fn drop(&mut self) {
        println!("discarding {} entries", self.pending.len());
    }
}

impl Tx {
    fn commit(self) -> Vec<String> {
        let Tx { pending } = self;
        pending
    }
}

fn main() {
    let tx = Tx { pending: vec!["a".into()] };
    println!("{:?}", tx.commit());
}
```

- **A.** It compiles; destructuring skips `Drop`
- **B.** error[E0509]: cannot move out of type `Tx`, which implements the `Drop` trait
- **C.** error[E0382]: use of moved value: `self`

<details>
<summary>Answer</summary>

**B.** error[E0509]: cannot move out of type `Tx`, which implements the `Drop` trait

Right. Moving a field out of a `Drop` type would leave `drop` looking at a hole, so it is forbidden. Make the field `pending: Vec<String>` and use `std::mem::take(&mut self.pending)` in `commit(mut self)`, or make it an `Option` and `take()` it. `drop` then sees the empty value and does nothing harmful.

▶ Must fail with E0509: [snippets/quiz_s05_destructure_drop_type.rs](snippets/quiz_s05_destructure_drop_type.rs)

</details>

<a id="s6"></a>

## Panics and unwinding

With the default `panic = "unwind"` strategy, a panic walks back up the stack and runs the destructors of every live value in every frame, exactly as if each scope had exited normally. This is what makes guards a safety net and not just a convenience: a lock is released, a transaction rolls back and a temporary file is removed even when the code in between panicked. Inside `drop`, `std::thread::panicking()` tells you which situation you are in:

```rust
use std::panic;

struct Tx {
    name: &'static str,
    committed: bool,
}

impl Drop for Tx {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        if std::thread::panicking() {
            println!("{}: rollback (unwinding)", self.name);
        } else {
            println!("{}: rollback (dropped without commit)", self.name);
        }
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep the demo's stderr quiet
    let r = panic::catch_unwind(|| {
        let _tx = Tx { name: "t1", committed: false };
        panic!("bug");
    });
    println!("caught: {}", r.is_err());
    {
        let _tx = Tx { name: "t2", committed: false };
    }
    let mut ok = Tx { name: "t3", committed: false };
    ok.committed = true;
}
```

▶ Run: `cargo run -p patterns-04-raii --example s06_panicking_in_drop`

```text
t1: rollback (unwinding)
caught: true
t2: rollback (dropped without commit)
```

A common use of `thread::panicking()` is a "drop bomb": a destructor that asserts the value was finished properly (for example, that `commit` or `finish` was called), but only when not already panicking, so the assertion never turns one panic into two.

### Panicking inside drop while unwinding aborts

Unwinding cannot handle a second panic in flight. If a destructor panics while the thread is already unwinding, the runtime aborts the whole process. No more destructors run, and `catch_unwind` cannot stop it:

```rust
struct Bomb;

impl Drop for Bomb {
    fn drop(&mut self) {
        panic!("boom in drop");
    }
}

fn main() {
    let _b = Bomb;
    panic!("first");
}
```

▶ Run: `cargo run -p patterns-04-raii --example s06_panic_in_drop_aborts`

```text
thread 'main' (10297) panicked at src/main.rs:11:5:
first
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (10297) panicked at src/main.rs:5:9:
boom in drop
stack backtrace:
   (backtrace omitted)

thread 'main' (10297) panicked at /rustc/2d8144b7880597b6e6d3dfd63a9a9efae3f533d3/library/core/src/panicking.rs:233:5:
panic in a destructor during cleanup
thread caused non-unwinding panic. aborting.
```

Hence the API Guidelines rule C-DTOR-FAIL: destructors never fail. A destructor should swallow or log errors, not `unwrap` them. With `panic = "abort"` in your Cargo profile the question disappears in a different way: a panic aborts immediately and no destructors run at all, so do not put anything in `Drop` that must happen for correctness of external state.

### Mutex poisoning: RAII meeting a panic

If a thread panics while holding a `MutexGuard`, the guard is dropped during unwinding, so the lock is released. But the data may be half-updated. The guard's destructor notices that the thread is panicking and marks the mutex *poisoned*; later `lock()` calls return `Err(PoisonError)`, which still carries the guard so you can inspect or repair the data:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    panic_quietly();
    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let r = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        *g += 1;
        panic!("oops"); // g dropped during unwind: unlocked and poisoned
    })
    .join();
    println!("join is_err: {}", r.is_err());
    println!("poisoned: {}", m.is_poisoned());
    match m.lock() {
        Ok(g) => println!("ok {}", *g),
        Err(p) => println!("poisoned, value {}", *p.into_inner()),
    }
    m.clear_poison();
    println!("after clear: {}", m.is_poisoned());
}

fn panic_quietly() {
    std::panic::set_hook(Box::new(|_| {}));
}
```

▶ Run: `cargo run -p patterns-04-raii --example s06_mutex_poisoning`

```text
join is_err: true
poisoned: true
poisoned, value 1
after clear: false
```

That is why most code writes `lock().unwrap()`: propagating a panic from a poisoned lock is usually the right call. `RefCell` has no poisoning (a `RefMut` dropped during unwind just releases the borrow), and some third-party mutexes such as parking\_lot's do not poison either.

**Quiz:** What does this print to stdout?

```rust
use std::panic;

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let _outer = N("outer");
    let r = panic::catch_unwind(|| {
        let _a = N("a");
        let _b = N("b");
        panic!("stop");
    });
    println!("after: {}", r.is_err());
}
```

- **A.** after: true, drop outer (a and b are leaked by the panic)
- **B.** drop b, drop a, after: true, drop outer
- **C.** drop a, drop b, after: true, drop outer

<details>
<summary>Answer</summary>

**B.** drop b, drop a, after: true, drop outer

Right. Unwinding drops the closure's locals in the usual reverse order before `catch_unwind` returns `Err`. `_outer` lives in `main` and is dropped normally at the end.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s06_unwind_drop_order`

</details>

<a id="s7"></a>

## Leaks are safe, so Drop is not a guarantee

Rust guarantees that a destructor never runs twice and never runs on a value you still use. It does **not** guarantee that a destructor runs at all. Leaking is safe Rust, and there are several ways to do it:

```rust
#![allow(dead_code)]
use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }

struct Node {
    tag: N,
    next: RefCell<Option<Rc<Node>>>,
}

fn main() {
    // 1. mem::forget: safe, takes ownership, never runs drop
    std::mem::forget(N("forgotten"));

    // 2. Box::leak: gives you a &'static mut, on purpose
    let config: &'static mut String = Box::leak(Box::new(String::from("cfg")));
    config.push_str("!");
    println!("{config}");

    // 3. Rc cycle: each node keeps the other alive
    let a = Rc::new(Node { tag: N("a"), next: RefCell::new(None) });
    let b = Rc::new(Node { tag: N("b"), next: RefCell::new(Some(Rc::clone(&a))) });
    *a.next.borrow_mut() = Some(Rc::clone(&b));
    println!("counts {} {}", Rc::strong_count(&a), Rc::strong_count(&b));

    // 4. ManuallyDrop: opt out per value, opt back in with into_inner
    let kept = ManuallyDrop::new(N("manual"));
    let _skipped = ManuallyDrop::new(N("skipped"));
    let back: N = ManuallyDrop::into_inner(kept);
    drop(back);
    println!("end");
}
```

▶ Run: `cargo run -p patterns-04-raii --example s07_ways_to_leak`

```text
cfg!
counts 2 2
drop manual
end
```

"forgotten", "skipped", "a" and "b" are never dropped. `Box::leak` is legitimately useful for process-lifetime data (configuration, interned strings, a global allocator arena). `ManuallyDrop<T>` is the precise tool: zero cost, no drop unless you ask for it with `into_inner` or the unsafe `ManuallyDrop::drop`, and it is how library code takes control of field drop order or moves out of a value inside its own `Drop` impl.

### The leakpocalypse, and what it means for API design

Before Rust 1.0, std had `thread::scoped`, which returned a `JoinGuard` whose destructor joined the thread. Because the guard joined on drop, the thread was allowed to borrow from the parent's stack. In 2015 it was shown that safe code could leak that guard (an `Rc` cycle does it without any unsafe), so the parent could return while the thread still used its stack frame: a use-after-free in safe code. The resolution was a principle, not a patch: `thread::scoped` was removed before 1.0, `mem::forget` was made a safe function, and it became a rule that **unsafe code must never rely on a destructor running for memory safety**.

Std designs around that rule in two ways. First, by making a leak merely lossy. `Vec::drain` sets the vector's length to the start of the range up front and repairs it in the `Drain`'s destructor; if the `Drain` is leaked, the vector just loses elements:

```rust
fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    std::mem::forget(v.drain(1..3));
    println!("{v:?}"); // [1] on rustc 1.97
}
```

▶ Run: `cargo run -p patterns-04-raii --example s07_drain_forget`

The docs only promise that this is memory safe and that elements may be lost; the exact `[1]` is an implementation detail. Second, by replacing "guard joins on drop" with "a function that cannot return early". Scoped threads came back in Rust 1.63 as `std::thread::scope`: you get the scope inside a closure, and `scope` itself joins every spawned thread before it returns. There is no guard whose leak could matter; forgetting a `ScopedJoinHandle` is harmless.

```rust
fn main() {
    let mut data = vec![1, 2, 3, 4];
    let (left, right) = data.split_at_mut(2);
    std::thread::scope(|s| {
        s.spawn(|| left.iter_mut().for_each(|x| *x *= 10));
        s.spawn(|| right.iter_mut().for_each(|x| *x += 1));
    }); // both threads joined here, no matter what
    println!("{data:?}"); // [10, 20, 4, 5]
}
```

▶ Run: `cargo run -p patterns-04-raii --example s07_thread_scope`

That is the general lesson for guard APIs: if correctness of *memory* depends on cleanup, use a closure-scoped API (`with_x(|x| ...)`), where your code runs the cleanup after the closure returns or unwinds. Use an RAII guard when a leak would only mean a resource is held too long, which is the case for locks, files and transactions.

**Quiz:** What does this print?

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>,
}
impl Drop for Node {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    {
        let a = Rc::new(Node { name: "a", next: RefCell::new(None) });
        let b = Rc::new(Node { name: "b", next: RefCell::new(Some(Rc::clone(&a))) });
        *a.next.borrow_mut() = Some(Rc::clone(&b));
    }
    {
        let c = Rc::new(Node { name: "c", next: RefCell::new(None) });
        let _d = Rc::new(Node { name: "d", next: RefCell::new(Some(c)) });
    }
    println!("end");
}
```

- **A.** drop b, drop a, drop d, drop c, end
- **B.** drop d, drop c, end
- **C.** end

<details>
<summary>Answer</summary>

**B.** drop d, drop c, end

Right. When the first block ends, `a` and `b` each drop to a strong count of 1, held by the other node, so neither is ever freed. `d` owns the only reference to `c`, so dropping `d` runs its `drop`, then its fields, which releases `c`.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s07_rc_cycle`

</details>

**Quiz:** You are designing a safe API where a background task may borrow caller data, and memory safety depends on the task being stopped before the borrow ends. Which design is sound?

- **A.** Return a `#[must_use]` guard whose `Drop` stops the task
- **B.** Return a guard and document "do not leak this value"
- **C.** Take a closure: `run_with(|handle| ...)` and stop the task before `run_with` returns or unwinds

<details>
<summary>Answer</summary>

**C.** Take a closure: `run_with(|handle| ...)` and stop the task before `run_with` returns or unwinds

Right. This is the `thread::scope` design. Your function's own stack frame does the cleanup, and the caller cannot skip it with `mem::forget` or an `Rc` cycle. `#[must_use]` is only a lint, and documentation cannot uphold soundness.

</details>

<a id="s8"></a>

## The limits of Drop

`fn drop(&mut self)` is a narrow signature, and each restriction shapes how you design RAII types:

- **No return value.** A destructor cannot report failure. Errors are swallowed or logged.
- **Not async.** There is no stable async destructor, so a drop cannot await a network round trip or a graceful shutdown.
- **No arguments and only `&mut self`.** You cannot consume `self` or move fields out without `Option`, `mem::take` or `ManuallyDrop`.
- **Not guaranteed to run** (Section 7), and it runs in whatever context the value happens to die in, possibly during a panic.

### Explicit finish plus best-effort drop

The idiom is to offer an explicit, fallible, consuming method (`close`, `finish`, `commit`, `shutdown`) that returns `Result`, and keep `Drop` as a best-effort fallback. Std does this. `BufWriter` flushes on drop, but the docs say that errors during that flush are ignored, so you must call `flush()` (or `into_inner()`) to see them:

```rust
use std::io::{self, BufWriter, Write};

struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("disk full"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    {
        let mut w = BufWriter::new(Broken);
        w.write_all(b"hello").unwrap(); // only buffered, so it succeeds
        println!("buffered fine");
    } // drop tries to flush, fails, says nothing
    println!("dropped silently");

    let mut w = BufWriter::new(Broken);
    w.write_all(b"hello").unwrap();
    match w.flush() {
        Ok(()) => println!("flushed"),
        Err(e) => println!("flush error: {e}"),
    }
}
```

▶ Run: `cargo run -p patterns-04-raii --example s08_bufwriter_drop_error`

```text
buffered fine
dropped silently
flush error: disk full
```

`File` is the same: it closes on drop and ignores errors from closing; the docs point you to `sync_all` if you need to handle them. Your own types should follow the pattern. Store the resource in an `Option`, let `finish(mut self) -> Result<T, E>` take it out and do the fallible work, and have `drop` do a quiet fallback only if the `Option` is still `Some`. Exercise 4 uses the same `Option` shape so that a lease can be both returned on drop and detached by a consuming method.

### Things rustc refuses

A type with a destructor cannot be `Copy`: copies are bitwise and implicit, so each copy would run the destructor and release the same resource twice.

```rust
#[derive(Clone, Copy)]
struct Handle(u32);

impl Drop for Handle {
    fn drop(&mut self) {}
}

fn main() {}
```

▶ Must fail with E0184: [snippets/s08_drop_not_copy.rs](snippets/s08_drop_not_copy.rs)

```text
error[E0184]: the trait `Copy` cannot be implemented for this type; the type has a destructor
 --> src/main.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct Handle(u32);
  |        ^^^^^^ `Copy` not allowed on types with destructors
```

You cannot call the destructor method yourself either, since the compiler would still drop the value at scope end and you would run it twice. Use `drop(value)`, which moves it:

```rust
struct G;

impl Drop for G {
    fn drop(&mut self) {
        println!("drop");
    }
}

fn main() {
    let mut g = G;
    g.drop();
}
```

▶ Must fail with E0040: [snippets/s08_explicit_drop_call.rs](snippets/s08_explicit_drop_call.rs)

```text
error[E0040]: explicit use of destructor method
  --> src/main.rs:11:7
   |
11 |     g.drop();
   |       ^^^^ explicit destructor calls not allowed
```

### Adding Drop is a breaking change

Implementing `Drop` on a public type that did not have it can break downstream code in three ways: it can no longer be `Copy` (E0184), callers can no longer destructure it by move (E0509, the last quiz of Section 5), and the borrow checker becomes stricter about borrows the value holds. That last one is the drop check: if a type with a `Drop` impl holds a reference, rustc assumes `drop` might use it, so the referent must strictly outlive the value. The quiz below shows the effect.

**Quiz:** Does this compile?

```rust
struct Hold<'a>(&'a String);

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        println!("{}", self.0);
    }
}

fn main() {
    let h;
    let s = String::from("hi");
    h = Hold(&s);
}
```

- **A.** Yes: `h` is never used after the assignment
- **B.** No: error[E0597], `s` does not live long enough
- **C.** No: error[E0040], explicit use of destructor method

<details>
<summary>Answer</summary>

**B.** No: error[E0597], `s` does not live long enough

Right. `s` was declared after `h`, so it is dropped first, and then `h`'s destructor runs with a reference to freed data. rustc's note says exactly that: "borrow might be used here, when `h` is dropped and runs the `Drop` code for type `Hold`". Delete the `Drop` impl and the program compiles, because a plain reference holder does nothing at drop time.

▶ Must fail with E0597: [snippets/quiz_s08_drop_check.rs](snippets/quiz_s08_drop_check.rs)

</details>

<a id="s9"></a>

## Exercises

Work in [src/exercises.rs](src/exercises.rs): the types and signatures are given (the tests need them to compile), the bodies are `todo!()` and the `drop` bodies are empty. Check your work with `cargo test -p patterns-04-raii`. The reference solution is [src/solutions.rs](src/solutions.rs), tested with `cargo test -p patterns-04-raii --features solutions`.

### 1. An active-requests counter [Level 1]

Write `struct Active<'a>` holding a `&'a Cell<usize>`. `Active::enter(&cell)` increments the counter and returns the guard; dropping the guard decrements it. Check that the count is right inside nested scopes and after an early return from a function.

<details>
<summary>Hint</summary>

`Cell<usize>` lets you update through a shared reference: `c.set(c.get() + 1)`. Bind the guard with a name such as `_g`, not `_`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod active {
    use std::cell::Cell;

    /// While an `Active` guard is alive, the counter it points to is one higher.
    pub struct Active<'a> {
        count: &'a Cell<usize>,
    }

    impl<'a> Active<'a> {
        /// Increments the counter and returns the guard that will decrement it.
        pub fn enter(count: &'a Cell<usize>) -> Active<'a> {
            count.set(count.get() + 1);
            Active { count }
        }
    }

    impl Drop for Active<'_> {
        fn drop(&mut self) {
            self.count.set(self.count.get() - 1);
        }
    }

    /// Holds a guard for the whole call. With `bail` it returns early with the
    /// count seen inside; otherwise it returns that count times 10.
    pub fn handle(count: &Cell<usize>, bail: bool) -> usize {
        let _g = Active::enter(count);
        if bail {
            return count.get();
        }
        count.get() * 10
    }
}
```

▶ This is module `active` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-04-raii --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

The guard holds only a shared reference, so many can coexist. Every exit path of `handle` drops `_g`, so the count always returns to zero.

</details>

### 2. LIFO defer with a recorded log [Level 2]

Write a `defer` function returning a guard that runs a closure on drop. Use it in `fn job(log: &RefCell<Vec<&'static str>>, fail_at: u32) -> Result<(), u32>` which registers three cleanups (after steps 1, 2, 3) and fails with `Err(step)` at step `fail_at`. Also give the guard a `cancel(self)` that disarms it, and on success cancel the step 3 cleanup (it needs no undo once the job succeeded). Assert the exact log for a full run and for a failure at each step.

<details>
<summary>Hint</summary>

Store `Option<F>`. In `drop`, `take()` it and call it. `cancel(mut self)` just sets the option to `None` before `self` is dropped. Guards declared later drop first, so cleanups run in reverse registration order.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod defer {
    use std::cell::RefCell;

    /// Runs its closure when dropped, unless cancelled.
    #[must_use = "the closure runs when this guard is dropped; bind it with let _name = ..."]
    pub struct Defer<F: FnOnce()> {
        f: Option<F>,
    }

    impl<F: FnOnce()> Defer<F> {
        /// Disarms the guard: the closure never runs.
        pub fn cancel(mut self) {
            self.f = None;
        } // self dropped here, finds None
    }

    impl<F: FnOnce()> Drop for Defer<F> {
        fn drop(&mut self) {
            if let Some(f) = self.f.take() {
                f();
            }
        }
    }

    pub fn defer<F: FnOnce()>(f: F) -> Defer<F> {
        Defer { f: Some(f) }
    }

    pub type Log = RefCell<Vec<&'static str>>;

    /// Logs "step 1".."step 3", registering a cleanup ("undo N") after each
    /// step, and fails with `Err(step)` right after step `fail_at`. On success
    /// the step 3 cleanup is cancelled; the other cleanups always run, in
    /// reverse order of registration.
    pub fn job(log: &Log, fail_at: u32) -> Result<(), u32> {
        log.borrow_mut().push("step 1");
        let _c1 = defer(|| log.borrow_mut().push("undo 1"));
        if fail_at == 1 {
            return Err(1);
        }
        log.borrow_mut().push("step 2");
        let _c2 = defer(|| log.borrow_mut().push("undo 2"));
        if fail_at == 2 {
            return Err(2);
        }
        log.borrow_mut().push("step 3");
        let c3 = defer(|| log.borrow_mut().push("undo 3"));
        if fail_at == 3 {
            return Err(3);
        }
        c3.cancel(); // step 3 needs no undo once the job succeeded
        Ok(())
    }
}
```

▶ This is module `defer` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-04-raii --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

Each closure borrows `log` only while it runs, so the `RefCell` is never borrowed twice. Cancelling consumes the guard, so a cancelled cleanup can never be re-armed by accident.

</details>

### 3. A panic-safe map transaction [Level 3]

Write `MapTx<'a>` over `&'a mut HashMap<String, i32>` with `set(&mut self, k, v)` and `commit(self)`. On drop without commit, every key touched must be restored to its previous value, or removed if it did not exist before. Verify commit, plain rollback, and rollback when a panic unwinds through the transaction (use `catch_unwind`).

<details>
<summary>Hint</summary>

Keep an undo log `Vec<(String, Option<i32>)>`: on `set`, push the key with the old value returned by `insert`. On rollback, replay the log in reverse. `catch_unwind` needs an `UnwindSafe` closure; `AssertUnwindSafe` around a closure capturing `&mut map` is the usual answer.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod map_tx {
    use std::collections::HashMap;

    pub struct MapTx<'a> {
        map: &'a mut HashMap<String, i32>,
        undo: Vec<(String, Option<i32>)>,
        committed: bool,
    }

    impl<'a> MapTx<'a> {
        pub fn begin(map: &'a mut HashMap<String, i32>) -> MapTx<'a> {
            MapTx {
                map,
                undo: Vec::new(),
                committed: false,
            }
        }
        pub fn set(&mut self, k: &str, v: i32) {
            let old = self.map.insert(k.to_string(), v);
            self.undo.push((k.to_string(), old));
        }
        pub fn commit(mut self) {
            self.committed = true;
        }
    }

    impl Drop for MapTx<'_> {
        fn drop(&mut self) {
            if self.committed {
                return;
            }
            // Replay in reverse, so a key set twice ends at its first old value.
            while let Some((k, old)) = self.undo.pop() {
                match old {
                    Some(v) => {
                        self.map.insert(k, v);
                    }
                    None => {
                        self.map.remove(&k);
                    }
                }
            }
        }
    }
}
```

▶ This is module `map_tx` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-04-raii --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

Replaying the undo log in reverse matters when a key is set twice: setting `a` to 100 and then 200 logs the original value first and 100 second, and undoing in reverse ends at the original value. The panic case needs no extra code: unwinding drops `tx` just like a normal scope exit.

</details>

### 4. A pool lease with detach [Level 4]

Write `Pool<T>` with `free: RefCell<Vec<T>>` and `fn lease(&self) -> Option<Lease<'_, T>>`. A `Lease` derefs (mutably) to `T` and returns the object to the pool on drop. Add `fn detach(self) -> T` that takes the object out of the pool permanently. Make sure `detach` compiles despite `Lease` implementing `Drop`, and that the pool is never left borrowed while a lease is alive.

<details>
<summary>Hint</summary>

Store `item: Option<T>` in the lease so both `drop` and `detach(mut self)` can `take()` it (E0509 forbids destructuring). `lease` borrows `free` only for the `pop()`, not for the lease's lifetime.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod pool {
    use std::cell::RefCell;
    use std::ops::{Deref, DerefMut};

    pub struct Pool<T> {
        free: RefCell<Vec<T>>,
    }

    pub struct Lease<'a, T> {
        pool: &'a Pool<T>,
        // Option, so that both `drop` and `detach(mut self)` can take the item
        // out: destructuring a Drop type is E0509.
        item: Option<T>,
    }

    impl<T> Pool<T> {
        pub fn new(items: Vec<T>) -> Pool<T> {
            Pool {
                free: RefCell::new(items),
            }
        }
        /// Takes an object out of the pool, or `None` if all are leased.
        pub fn lease(&self) -> Option<Lease<'_, T>> {
            let item = self.free.borrow_mut().pop()?; // borrow ends at ';'
            Some(Lease {
                pool: self,
                item: Some(item),
            })
        }
        /// How many objects are in the pool right now.
        pub fn available(&self) -> usize {
            self.free.borrow().len()
        }
    }

    impl<T> Lease<'_, T> {
        /// Takes the object out of the pool for good.
        pub fn detach(mut self) -> T {
            self.item
                .take()
                .expect("lease always holds an item until dropped")
        }
    }

    impl<T> Deref for Lease<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.item.as_ref().unwrap()
        }
    }

    impl<T> DerefMut for Lease<'_, T> {
        fn deref_mut(&mut self) -> &mut T {
            self.item.as_mut().unwrap()
        }
    }

    impl<T> Drop for Lease<'_, T> {
        fn drop(&mut self) {
            if let Some(item) = self.item.take() {
                self.pool.free.borrow_mut().push(item);
            }
        }
    }
}
```

▶ This is module `pool` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-04-raii --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

`Option` is what makes `detach` possible: `drop` still runs on the consumed lease, finds `None` and does nothing. The `RefCell` is borrowed only inside `lease`, `drop` and `available`, never for the lifetime of a lease, so two leases can coexist and checking availability while they live does not panic. A real connection pool adds a health check in `drop` and a `Mutex` instead of a `RefCell`, but the guard shape is the same.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **RAII is ownership:** the destructor runs on every exit path, including `?`, `break` and unwinding. No `finally` needed.
- **Drop order:** locals in reverse, fields in declaration order (after the type's own `drop`), elements in index order, parameters after locals, temporaries at the semicolon.
- **`let _ = temp` drops now, `let _ = var` does nothing**, `let _name` keeps the value. rustc rejects `let _ = m.lock()`.
- **Guards:** the guard's scope is the critical section. Keep it short with a block, a one-statement temporary or `drop(guard)`.
- **Temporaries:** in 2024, `if let` scrutinee temporaries die before `else` and tail-expression temporaries die before locals. `match`, `while let` and `for` still keep them for the whole construct.
- **Custom guards:** defer (closure in `Option`), restore (`&mut` plus `Deref`), transaction (`commit(self)` plus a flag or `Option` fields).
- **Panics:** destructors run during unwind; panicking in one aborts; use `thread::panicking()` to avoid a double panic. A `Mutex` is poisoned when its guard drops during a panic.
- **Leaks are safe:** never rely on `Drop` for memory safety. Use closure-scoped APIs like `thread::scope` when cleanup is a soundness requirement.
- **Drop cannot fail or await:** offer `finish(self) -> Result` and keep `Drop` as a quiet fallback.

| Situation | Reach for | Why |
|---|---|---|
| Cleanup at scope exit, any path | A `Drop` type or a defer guard | The compiler inserts the call on every exit, including panics. |
| Temporarily change state and restore it | Guard holding `&mut`, with `Deref`/`DerefMut` | Restores automatically; the borrow forbids bypassing the guard. |
| Undo unless confirmed | Transaction guard with `commit(self)` | Error paths and panics roll back for free; commit consumes the guard. |
| Move a field out of a `Drop` type | `Option` + `take()`, `mem::take`, or `ManuallyDrop` | Destructuring is E0509 because `drop` still runs. |
| Lock in a `match`/`while let` scrutinee | Bind the value to a local first | Scrutinee temporaries live for the whole construct. |
| Cleanup can fail or must be awaited | Explicit `close()`/`finish()` returning `Result` | `Drop` has no return value and is synchronous. |
| Cleanup is required for memory safety | Closure-scoped API (`thread::scope` style) | Guards can be leaked by safe code. |
| Process-lifetime value | `Box::leak` | Deliberate leak gives a `&'static mut`. |

**Quiz:** Last one, on the 2024 edition. What does this print?

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1]);
    match m.lock().unwrap().len() {
        0 => println!("empty"),
        n => println!("{n} locked={}", m.try_lock().is_err()),
    }
    let len = m.lock().unwrap().len();
    println!("{len} locked={}", m.try_lock().is_err());
}
```

- **A.** 1 locked=false, then 1 locked=false
- **B.** 1 locked=true, then 1 locked=false
- **C.** It deadlocks inside the match

<details>
<summary>Answer</summary>

**B.** 1 locked=true, then 1 locked=false

Right. The guard in the `match` scrutinee lives through the arms (unchanged in 2024), so `try_lock` sees the lock held. It does not deadlock because `try_lock` never blocks; a plain `lock()` in that arm would not return. Binding `len` first releases the guard at the semicolon.

▶ Run: `cargo run -p patterns-04-raii --example quiz_s10_match_holds_mutex`

</details>

---

Further reading: [std::ops::Drop](https://doc.rust-lang.org/std/ops/trait.Drop.html) · [The Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html) · [Edition guide: if let temporary scope](https://doc.rust-lang.org/edition-guide/rust-2024/temporary-if-let-scope.html) · [Edition guide: tail expression temporary scope](https://doc.rust-lang.org/edition-guide/rust-2024/temporary-tail-expr-scope.html) · [The Rustonomicon: Leaking](https://doc.rust-lang.org/nomicon/leaking.html) · [std::thread::scope](https://doc.rust-lang.org/std/thread/fn.scope.html) · [std::mem::ManuallyDrop](https://doc.rust-lang.org/std/mem/struct.ManuallyDrop.html) · [std::sync::Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html) · [API Guidelines: Dependability (C-DTOR-FAIL, C-DTOR-BLOCK)](https://rust-lang.github.io/api-guidelines/dependability.html) · [Patterns book: RAII with guards](https://rust-unofficial.github.io/patterns/patterns/behavioural/RAII.html) · [scopeguard on docs.rs](https://docs.rs/scopeguard/latest/scopeguard/) · [Rust Design Patterns book](https://rust-unofficial.github.io/patterns/) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Strategy](../05-strategy/README.md)
