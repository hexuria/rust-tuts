# Primer: Async Rust, from poll to production

*This primer gives you the picture behind async Rust: what problem it solves, how the pieces fit, and the small APIs and idioms the exercises lean on without the lesson stopping to explain them. The lesson follows.*

## The big picture

Most server and network programs spend their time waiting: for a socket to become readable, for a database to answer, for a timer to fire. The simplest way to wait for many things at once is one OS thread per job. That works, but each thread reserves its own stack and every switch between threads goes through the kernel. At ten thousand connections, threads become the bottleneck long before the CPU does.

Async code solves this by letting one thread juggle many jobs. A job that would block instead says "not yet" and gives the thread back. When the thing it was waiting for is ready, the job is resumed exactly where it stopped. In Rust, that job is a **future**, `async fn` and `.await` are the syntax for writing one as straight-line code, and the machinery that resumes futures is a **runtime** such as tokio. `async`/`.await` has been stable since Rust 1.39; the `Future` trait lives in `core`, so it works even without the standard library.

## Mental model

Picture three layers, each with one job:

```text
  your async code              executor (scheduler)              reactor (I/O + timers)
  ---------------              --------------------              ----------------------
  async fn handle() {          run queue: [task 3, task 7]       "socket 12 readable"
      read(..).await;   task   loop {                    wake    "timer 40 ms expired"
      write(..).await;  ---->     pop a task                <----   look up its waker,
  }                               call poll() on it                 call wake()
  compiled into a                 Ready: done, drop it
  state machine                   Pending: forget it until woken
                               }
```

- **Your code** is compiled into state machines (lesson section 2). They do nothing until polled.
- **The executor** owns a queue of tasks. It polls a task; if the task returns `Pending`, the executor stops thinking about it.
- **The reactor** talks to the OS (epoll, kqueue, IOCP) and to a timer wheel. When an event arrives, it calls the waker that the waiting future stored, which puts the task back on the run queue.

A single task is a tree of futures nested by value. A poll travels down the tree to the leaf that is actually waiting (a socket read, a sleep). `Pending` travels back up to the executor. The wake comes later, sideways, from the reactor:

```text
            task: handle()                    poll() goes down
              |                               Pending comes back up
         read_request()                       wake() arrives from the reactor
              |                               and schedules the whole task again
      socket.read(&mut buf)   <- leaf: stores cx.waker(), returns Pending
```

Keep this split in mind and most surprises in the lesson become predictable. A future that blocks the thread stalls the executor. A future that returns `Pending` without storing a waker is never polled again. A future that is dropped simply stops existing, which is what cancellation is.

## Why Rust does it this way

Other languages made different trade-offs:

- **JavaScript** has one built-in event loop, and a `Promise` is eager: calling an async function runs its body up to the first `await` right away. C# `Task`s behave the same way.
- **Go** gives every goroutine its own small, growable stack and a runtime scheduler that can preempt it. There is no `async` keyword at all, but you always carry Go's runtime and garbage collector.
- **Python** coroutines are lazy like Rust's, but `asyncio` ships one event loop in the standard library.

Rust wanted async that costs nothing you do not use, runs without a garbage collector, and works on microcontrollers and WebAssembly as well as on servers. That led to three choices:

1. **Stackless, poll-based futures.** A future is a plain value whose size is known at compile time. Nested `.await`s are stored inline, so a whole task is one value, and spawning it typically costs one allocation for the task.
2. **Laziness.** Nothing runs until polled, so you can build, combine and drop futures freely. Cancellation needs no special mechanism: drop the future.
3. **No runtime in the language.** The standard library defines the `Future` trait and the waker plumbing; executors, timers and sockets come from crates. You pick tokio for servers or a tiny executor for embedded.

The costs are real. Async functions can only be awaited from async code (people call this "function coloring"). Self-referential state machines need `Pin`. The multi-threaded executor turns thread-safety into `Send` errors that point at an `.await`. And code written against one runtime's timers and sockets does not run on another.

## Before the exercises

The exercises and their tests use a few things the lesson only touches in passing. Here they are, in the order you meet them.

### #[tokio::test] is a fresh current-thread runtime

The tests for exercises 1, 3 and 4 are `#[tokio::test] async fn`s. Unlike `#[tokio::main]`, which builds the multi-threaded runtime, `#[tokio::test]` builds a **current-thread** runtime by default, a new one for every test. In tokio 1.54 it expands to roughly this:

```rust
use tokio::runtime::Builder;

// Roughly what #[tokio::test] turns an `async fn` test into.
fn main() {
    let rt = Builder::new_current_thread()
        .enable_all() // turn on the I/O and timer drivers
        .build()
        .expect("Failed building the Runtime");
    rt.block_on(async {
        // One thread only, yet tokio::spawn still demands Send + 'static.
        let h = tokio::spawn(async {
            let name = std::thread::current().name().unwrap_or("?").to_string();
            println!("spawned task ran on: {name}"); // spawned task ran on: main
            1 + 2 + 3
        });
        println!("sum = {}", h.await.unwrap()); // sum = 6
    });
}
```

▶ Run: `cargo run -p advanced-07-async --example p01_tokio_test_by_hand`

Two consequences matter for the exercises. First, the `Send` bound is part of `tokio::spawn`'s signature, so exercise 3's test rejects a non-`Send` future even though every task runs on one thread. Second, because the runtime has a single thread, a blocking call in your code would stall every other future in that test.

### thread::park keeps one token

The `block_on` in exercise 2 sleeps with `thread::park()` and is woken by `unpark()`. Each thread has a single permission token. `unpark` sets it; `park` consumes it and returns immediately if it is already set, otherwise it sleeps until it is set:

```rust
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    // An unpark that arrives before the park leaves a token behind...
    thread::current().unpark();
    let t = Instant::now();
    thread::park(); // ...so this park consumes it and returns at once.
    let quick = t.elapsed() < Duration::from_secs(1);
    println!("park returned at once: {quick}"); // park returned at once: true
}
```

▶ Run: `cargo run -p advanced-07-async --example p02_park_token`

This is why calling `cx.waker().wake_by_ref()` inside `poll`, before returning `Pending`, works: the wake runs `unpark` on the executor's own thread, the token is set, and the following `park` falls straight through to the next poll. Tokens do not pile up, so ten wakes before one park still produce one extra poll. `park` may also return spuriously, which is one more reason `poll` must always re-check its state.

### Getting &mut fields out of Pin<&mut Self>

`poll` receives `self: Pin<&mut Self>`. For a type that is `Unpin` (no self-references, like `Countdown`), `Pin` implements `DerefMut`, so you can write to fields through it. The parameter must be declared `mut self`, because `deref_mut` takes `&mut Pin<..>`. There is a catch: every `self.field` goes through `deref` or `deref_mut` and borrows the whole of `self`, so you cannot hold one field borrowed while touching another:

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Tally {
    left: u32,
    seen: Vec<u32>,
}

impl Future for Tally {
    type Output = Vec<u32>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<u32>> {
        let seen = &mut self.seen; // DerefMut on the Pin: borrows all of self
        seen.push(self.left);      // a second borrow of self while `seen` lives
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn main() {}
```

▶ Must fail with E0502: [snippets/p03_pin_field_borrows.rs](snippets/p03_pin_field_borrows.rs)

The fix is to call `deref_mut` once and work through an ordinary `&mut` reference, where the borrow checker can see that the fields are disjoint. To return a `Vec` that lives in the struct, move it out with `std::mem::take`, which swaps in `Vec::new()` (the type's `Default`) and hands you the old value. You only have `&mut`, so you cannot move the field out directly:

```rust
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Tally {
    left: u32,
    polls: u32,
    seen: Vec<u32>,
}

impl Future for Tally {
    type Output = Vec<u32>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<u32>> {
        let this = &mut *self; // one DerefMut, then a plain &mut Tally
        this.polls += 1;
        if this.left == 0 {
            // Move the Vec out, leave an empty one behind.
            return Poll::Ready(std::mem::take(&mut this.seen));
        }
        this.seen.push(this.left); // disjoint fields: fine through `this`
        this.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn main() {
    let mut fut = pin!(Tally { left: 3, polls: 0, seen: Vec::new() });
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            println!("Ready({v:?}) after {} polls", fut.polls); // Ready([3, 2, 1]) after 4 polls
            break;
        }
    }
}
```

▶ Run: `cargo run -p advanced-07-async --example p04_unpin_reborrow`

`self.get_mut()` does the same as `&mut *self` for `Unpin` types. Neither compiles for a `!Unpin` type, which is the point of `Pin`.

### Copying out of a lock with a block expression

Exercise 3 counts words in an `Arc<Mutex<HashMap<String, u32>>>`. Three small facts make the solution click:

- `map.entry(key).or_insert(0)` returns `&mut u32` into the map. It needs an owned `String` key, which is why the code clones `word`: the original is still needed for `audit` afterwards.
- That `&mut u32` borrows the map, which borrows the `MutexGuard`. You cannot keep any of them past the guard. Dereferencing it, `*entry`, copies the `u32` out, because `u32` is `Copy`.
- A block `{ ... }` is an expression whose value is its last expression. `let count = { lock; update; *entry };` runs the critical section and ends the guard's scope at the closing brace, leaving you with a plain number.

`audit` calls `tokio::task::yield_now()` so that there is a real suspension point. The `Send` check, though, is done on types at compile time: a guard whose scope spans an `.await` makes the future `!Send` whether or not that await ever returns `Pending` at run time.

### timeout wraps the inner Result

`tokio::time::timeout(d, fut)` returns `Result<F::Output, Elapsed>`. When the inner future already returns a `Result`, you get two layers, and one `match` with nested patterns handles all three outcomes:

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn attempt(ms: u64, ok: bool) -> Result<u32, String> {
    sleep(Duration::from_millis(ms)).await;
    if ok { Ok(7) } else { Err("bad input".to_string()) }
}

#[tokio::main]
async fn main() {
    let limit = Duration::from_millis(100);
    for (ms, ok) in [(10, true), (10, false), (500, true)] {
        // Result<Result<u32, String>, Elapsed>: outer = deadline, inner = the work.
        match timeout(limit, attempt(ms, ok)).await {
            Ok(Ok(v)) => println!("ok: {v}"),
            Ok(Err(e)) => println!("attempt failed: {e}"),
            Err(_elapsed) => println!("timed out"),
        }
    }
}
```

▶ Run: `cargo run -p advanced-07-async --example p05_timeout_nested_result`

In exercise 4 the inner future comes from `f(attempt)` on an `AsyncFnMut`. That call borrows `f` mutably, and the returned future keeps the borrow until it completes or is dropped. Because the future is awaited (or dropped by `timeout`) inside the same loop iteration, the borrow is over before the next call. The parameter must be declared `mut f`, because calling an `AsyncFnMut` needs `&mut f`.

### The test-side idioms

- `fn assert_send<T: Send>(_: &T) {}` is a compile-time assertion. Calling it compiles only if the argument's type is `Send`, and it does nothing at run time.
- `let r: Result<&str, RetryError<String>> = retry(...)` spells out the type because nothing else pins down `T` or `E`; a closure like `async |n| Err(n)` never mentions the success type.
- `#[derive(Debug, PartialEq)]` on the generic `RetryError<E>` generates `impl<E: PartialEq> PartialEq for RetryError<E>` (and the same for `Debug`). `assert_eq!` needs both.
- An `Arc<AtomicBool>` lets the test see from outside whether the cancelled attempt ever ran past its `sleep`. `Ordering::SeqCst` is the simplest, strongest ordering; it is fine for a flag in a test.
- `Instant::elapsed().as_millis()` returns a `u128`, so the timing assertions compare against plain integer literals.

## Words to know

- **future**: a value implementing `Future`; a computation that can be polled until it produces its output.
- **task**: a top-level future handed to an executor (for example with `tokio::spawn`). The futures it awaits are part of the same task.
- **executor**: the loop that polls tasks when they are woken.
- **reactor**: the part of a runtime that waits on OS events and timers and calls wakers.
- **runtime**: an executor plus a reactor plus utilities (timers, sockets, channels). tokio is one.
- **waker**: a cheap, cloneable handle that reschedules one task when called.
- **leaf future**: a future written by hand (a timer, a socket read) that stores the waker; async fns only forward it.
- **suspension point**: an `.await` where the future may return `Pending` and later resume.
- **current-thread runtime**: a runtime that runs all tasks on the thread calling `block_on`.
- **cooperative scheduling**: tasks give the thread back only at `.await`s that return `Pending`; nobody preempts them.
- **cancellation safety**: whether dropping a future mid-way loses work or data.

## Common misconceptions

- **"Async means parallel."** `join!` runs futures concurrently on one task, interleaved on one thread. Parallelism comes from spawning tasks on a multi-threaded runtime, or from threads.
- **"Async makes code faster."** It makes waiting cheaper. CPU-bound work gets no faster, and it hurts other tasks if it runs on an executor thread.
- **"Creating a future starts it."** That is a JavaScript and C# habit. A Rust future does nothing until it is polled.
- **"`.await` blocks the thread."** It suspends the current task and returns the thread to the executor.
- **"Every future is heap-allocated."** Awaited futures are stored inline in their parent. Spawning a task or calling `Box::pin` allocates; a plain `.await` does not.
- **"A single-threaded runtime lets me spawn `!Send` futures."** `tokio::spawn` requires `Send` regardless of the runtime flavor; use `spawn_local` on a `LocalSet` for `!Send` work.
- **"The standard library has an async runtime."** It has the `Future` trait, `Waker`, `Context` and `Wake`, but no executor, timers or async I/O.

## Where to go next

- [Asynchronous Programming in Rust (the async book)](https://rust-lang.github.io/async-book/)
- [The Rust Programming Language: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)
- [std::future::Future](https://doc.rust-lang.org/std/future/trait.Future.html) and [std::task](https://doc.rust-lang.org/std/task/index.html)
- [std::thread::park](https://doc.rust-lang.org/std/thread/fn.park.html)
- [tokio on docs.rs](https://docs.rs/tokio)
