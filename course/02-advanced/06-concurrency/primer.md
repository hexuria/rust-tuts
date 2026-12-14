# Primer: Fearless concurrency

*This primer gives you the vocabulary of concurrency, one picture for how ownership extends across threads, and the everyday library pieces the exercises use without introducing. The lesson follows with threads, `Send` and `Sync`, locks, channels, atomics and the hazards that remain.*

## The big picture

**Concurrency** means a program has several tasks in progress at once. **Parallelism** means several of them are actually executing at the same instant, on different CPU cores. Threads give you both: each `std::thread::spawn` starts an operating system thread (one OS thread per Rust thread), and the OS schedules them across cores.

The difficulty is shared data. When two threads touch the same memory without coordination and at least one of them writes, you have a **data race**, and the result can be torn values, lost updates or, in C and C++, undefined behaviour. A broader class of bugs, **race conditions**, are about timing: the program is correct for some interleavings of the threads and wrong for others, even if every individual access is properly synchronized.

Rust's promise is narrower than "concurrency is easy" and stronger than most languages offer: safe Rust has no data races, and the compiler enforces that through ownership and two marker traits, `Send` and `Sync`. Race conditions and deadlocks are still possible, and section 8 of the lesson, "Deadlocks and race conditions", shows them.

## Mental model

Ownership rules do not stop at thread boundaries. For another thread to use a value, one of three things must be true, and each maps to a tool in the lesson:

```text
  1. MOVE it            the other thread becomes the owner
                        thread::spawn(move || ...), channel.send(value)

  2. BORROW it          for a bounded time, enforced by a scope
                        thread::scope(|s| s.spawn(|| ... &data ...))

  3. SHARE it           several owners, with synchronized mutation
                        Arc<T> for read-only, Arc<Mutex<T>>, Arc<RwLock<T>>,
                        atomics for single numbers and flags
```

Each exercise practices one: exercise 1 moves numbers into threads, exercise 2 borrows a slice inside a scope, exercise 3 moves messages through channels, and exercise 4 shares one channel receiver behind `Arc<Mutex<..>>`.

A second picture helps with locks. In Rust a lock *contains* the data it protects:

```text
  C with pthreads                      Rust
  +---------------------+              +--------------------------+
  | pthread_mutex_t m;  |              | Mutex<Vec<u32>>          |
  | int items[10];      |  <- by       |   +------------------+   |
  +---------------------+     agree-   |   | Vec<u32>         |   |
  nothing stops code from     ment     |   +------------------+   |
  touching items without m             +--------------------------+
                                       the only way in is lock(),
                                       which returns a guard
```

You cannot reach the `Vec` without calling `lock()`, and the guard that `lock()` returns unlocks when it is dropped. "Forgot to lock" and "forgot to unlock" stop being possible bugs; "held the lock too long" remains one (lesson section 4, "Guard lifetime is lock duration").

## Why Rust does it this way

Every mainstream language picks a different point between safety and control:

- **C and C++** give full control and leave correctness to discipline. A data race is undefined behaviour; tools like ThreadSanitizer find races only on the paths that tests exercise.
- **Java** defines what racy programs may observe, so races are not undefined behaviour, but you can still see stale or partly updated state. Every object can be locked, and nothing ties a lock to the data it guards.
- **Go** makes goroutines cheap and recommends "share memory by communicating" (channels), backed by a race detector that catches races at run time when they actually happen.
- **Python** long relied on a global interpreter lock that let only one thread run Python code at a time; CPython 3.13 added an optional free-threaded build. **JavaScript** runs your code on one thread and offers workers that communicate by message passing.

Rust checks thread safety at compile time instead. `Send` ("safe to move to another thread") and `Sync` ("safe to share by reference between threads") are auto traits the compiler derives from a type's fields, and `thread::spawn` requires them. So `Rc`, `RefCell` and `Cell`, which use non-atomic bookkeeping, are simply rejected at a thread boundary, and `Arc`, `Mutex` and atomics are the opt-in alternatives. There is no runtime cost and no race detector needed for data races. The price is that you must say which of the three strategies above you are using, and the compiler holds you to it.

## Before the exercises

The lesson covers the concurrency types. The exercises also use these pieces.

**Splitting work evenly.** Exercises 1 and 2 cut the input into one piece per worker. `div_ceil` divides and rounds up (stable for unsigned integers since Rust 1.73), so every number lands in some piece. When there are more workers than items, the extra pieces come out as ranges whose start is past their end, and an inclusive range like `4..=3` is simply empty: it sums to 0, so no special case is needed. On slices, `chunks(k)` yields pieces of length `k` with a shorter last piece, and it panics if `k` is 0, which is why the solution writes `.max(1)` for empty input.

```rust
fn ranges(n: u64, workers: u64) -> Vec<(u64, u64)> {
    let chunk = n.div_ceil(workers); // rounds up: 10 / 3 gives 4
    (0..workers)
        .map(|w| (w * chunk + 1, ((w + 1) * chunk).min(n)))
        .collect()
}

fn main() {
    println!("{:?}", ranges(10, 3)); // [(1, 4), (5, 8), (9, 10)]
    println!("{:?}", ranges(3, 5)); // [(1, 1), (2, 2), (3, 3), (4, 3), (5, 3)]
    println!("{}", (4..=3u64).sum::<u64>()); // 0: an inclusive range with start > end is empty

    let lines = ["a", "b", "c", "d", "e"];
    let parts: Vec<&[&str]> = lines.chunks(2).collect(); // the last chunk may be shorter
    println!("{parts:?}"); // [["a", "b"], ["c", "d"], ["e"]]
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example p01_chunking`

**Counting into a `HashMap`.** Exercise 2 counts words per chunk and merges the maps. `split_whitespace` splits on any run of Unicode whitespace (spaces, tabs, newlines) and never yields empty strings, unlike `split(' ')`. `to_lowercase` returns a new `String`. `entry(key).or_insert(0)` returns a `&mut usize` to the existing or freshly inserted count, so you dereference it to add. In the tests, `counts["the"]` indexes the map and panics if the key is missing, and `assert_eq!` on two maps compares their contents regardless of order.

```rust
use std::collections::HashMap;

fn main() {
    let line = "The  cat\tthe end ";
    // split_whitespace skips runs of spaces and tabs; split(' ') would yield ""
    let words: Vec<&str> = line.split_whitespace().collect();
    println!("{words:?}"); // ["The", "cat", "the", "end"]

    let mut counts: HashMap<String, usize> = HashMap::new();
    for w in words {
        *counts.entry(w.to_lowercase()).or_insert(0) += 1; // or_insert returns &mut usize
    }
    println!("{}", counts["the"]); // 2 (indexing panics if the key is missing)

    // Two maps are equal when they hold the same pairs, in any order
    let other = HashMap::from([("end".to_string(), 1), ("cat".to_string(), 1), ("the".to_string(), 2)]);
    println!("{}", counts == other); // true
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example p02_counting_words`

Counting locally and merging at the end is itself a concurrency technique: each thread owns its own map, so there is nothing to lock until the single-threaded merge.

**Parsing and rejecting in one expression.** Exercise 3's middle stage turns strings into squares or rejects them. `str::parse::<u64>` accepts digits only (an optional leading `+` aside): no surrounding spaces, no minus sign, no empty string, so trim first. `.ok()` turns the `Result` into an `Option`, and `and_then` chains a second step that can also fail, here `checked_mul`, which returns `None` on overflow.

```rust
fn square(s: &str) -> Option<u64> {
    // parse fails on "", "x" and "-4"; checked_mul fails on overflow
    s.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(n))
}

fn main() {
    println!("{:?}", " 2".parse::<u64>().is_ok()); // false: no spaces allowed
    println!("{:?}", square(" 2")); // Some(4)
    println!("{:?}", square("-4")); // None
    println!("{:?}", square("")); // None
    println!("{:?}", square("4294967296")); // None: 2^32 squared does not fit in u64
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example p03_parse_or_reject`

**Boxed `FnOnce` jobs.** Exercise 4 queues closures of many different types in one channel, so each is boxed into `type Job = Box<dyn FnOnce() + Send + 'static>`: the trait object erases the closure type, `Send` lets it cross to a worker thread, and `'static` lets it outlive the caller. A generic `execute<F>` takes any closure that meets the bounds and `Box::new(f)` coerces it to `Job`. Since Rust 1.35 you can call a `Box<dyn FnOnce()>` directly with `job()`; the call consumes the box, so you need the job by value. `Vec::drain(..)` gives you exactly that through `&mut self`: it moves every element out and leaves the vector empty.

```rust
type Job = Box<dyn FnOnce() -> String + Send + 'static>;

struct Queue {
    jobs: Vec<Job>,
}

impl Queue {
    // Any closure that fits the bounds is boxed into the one Job type
    fn add<F>(&mut self, f: F)
    where
        F: FnOnce() -> String + Send + 'static,
    {
        self.jobs.push(Box::new(f));
    }

    // Through &mut self, drain(..) moves each job out and leaves the Vec empty
    fn run_all(&mut self) -> Vec<String> {
        self.jobs.drain(..).map(|job| job()).collect() // calling consumes the box
    }
}

fn main() {
    let name = String::from("ferris");
    let mut q = Queue { jobs: Vec::new() };
    q.add(|| "first".to_string());
    q.add(move || format!("hello {name}")); // moves name into the job
    println!("{:?}", q.run_all()); // ["first", "hello ferris"]
    println!("{}", q.jobs.len()); // 0
}
```

▶ Run: `cargo run -p advanced-06-concurrency --example p04_boxed_jobs`

**Fields you need to move in `Drop`.** `Drop::drop` only gets `&mut self`, yet the pool must *drop the sender* (to close the channel) and *join each handle* (which consumes it). Storing the sender as `Option<Sender<Job>>` makes `self.sender.take()` possible, the same trick as `Option::take` in the smart pointers lesson, and `drain(..)` hands out the `JoinHandle`s by value. The order matters: close the channel first, so that each worker's `recv()` returns `Err` once the queue is empty, then join.

While the pool is alive, `execute(&self, ..)` needs to *use* the sender without moving it out of the `Option`. `Option::as_ref()` turns `&Option<Sender>` into `Option<&Sender>`, which you can unwrap freely. Forgetting it is a classic error:

```rust
use std::sync::mpsc::{self, Sender};

struct Pool {
    sender: Option<Sender<u32>>,
}

impl Pool {
    fn send(&self, n: u32) {
        // unwrap takes the Option by value, but self is only borrowed
        self.sender.unwrap().send(n).unwrap();
    }
}

fn main() {
    let (tx, _rx) = mpsc::channel();
    let p = Pool { sender: Some(tx) };
    p.send(1);
}
```

▶ Must fail with E0507: [snippets/p05_unwrap_through_ref.rs](snippets/p05_unwrap_through_ref.rs)

rustc's first suggestion is the fix: "consider calling `.as_ref()` to borrow the value's contents".

**What the tests use.** `std::time::Duration` is a span of time and `Instant::now()` a monotonic timestamp; `start.elapsed()` measures how long something took, which is how `ex4_drop_of_idle_pool_returns` checks that dropping an idle pool does not hang. `thread::sleep` blocks the current thread. `AtomicUsize::fetch_add` and `Condvar::wait_timeout_while` are covered in sections 6 and 7 of the lesson. `#[should_panic]` without `expected` passes on any panic, so `parallel_sum(10, 0)` only needs to panic somewhere, for example in an `assert!` at the top.

## Words to know

- **Thread**: an independent sequence of execution with its own stack, scheduled by the OS.
- **Concurrency / parallelism**: tasks in progress at once / tasks executing at the same instant.
- **Data race**: unsynchronized access to the same memory from two threads, at least one writing. Impossible in safe Rust.
- **Race condition**: a result that depends on timing. Possible in safe Rust.
- **Deadlock**: threads waiting on each other forever, typically for locks taken in different orders.
- **`Send` / `Sync`**: may move to another thread / may be shared by `&` between threads (`T: Sync` exactly when `&T: Send`).
- **Mutex**: a lock giving one thread at a time access to the data inside it.
- **Guard**: the value a lock returns; access lasts while the guard lives.
- **Channel**: a queue that moves values from senders to a receiver.
- **Atomic**: an integer or flag updated indivisibly by the hardware, with a chosen memory ordering.
- **Join**: wait for a thread to finish and collect its result (or its panic).

## Common misconceptions

- **"Rust prevents all concurrency bugs."** It prevents data races. Deadlocks, race conditions such as check-then-act, and starvation compile fine.
- **"`Arc` makes data thread safe."** `Arc` makes *ownership* thread safe. The data behind it is shared read-only; mutation needs a `Mutex`, `RwLock` or atomic inside.
- **"More threads means faster."** Each OS thread has a stack and scheduling cost. Splitting work into roughly one piece per core usually beats one thread per item.
- **"`Send` and `Sync` are things you implement."** The compiler derives them from a type's fields. You implement them by hand only with `unsafe`, for types built on raw pointers.
- **"A panicking thread crashes the program."** With the default unwinding behaviour it ends that thread; `join` returns `Err`, and the program decides what to do.
- **"Locking a `Mutex` is slow, so use atomics everywhere."** An uncontended lock is cheap, and atomics only protect one value at a time. Reach for atomics for counters and flags, locks for anything with several fields that must change together.

## Where to go next

- [The Book, chapter 16: Fearless concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [std::thread module](https://doc.rust-lang.org/std/thread/index.html)
- [std::sync module](https://doc.rust-lang.org/std/sync/index.html)
- [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
- [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)
