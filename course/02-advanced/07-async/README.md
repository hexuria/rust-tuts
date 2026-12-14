*Advanced Rust · Deep dive 7 of 12*

# Async Rust, from poll to production

What a future really is, how the compiler turns `async fn` into a state machine, and how wakers, executors and `Pin` fit together, followed by the tokio problems you actually hit: cancellation, `Send` errors and blocking. Every code block below is backed by a program in this crate that is checked with rustc 1.97 on the 2024 edition; the runtime examples use tokio 1.54.2. You can also paste them into the [Rust Playground](https://play.rust-lang.org/?edition=2024), which ships tokio (possibly at another version).

## How to use this lesson

- `examples/`: every runnable block, named by section (`s03_block_on_executor.rs`, `quiz_s01_lazy_greet.rs`, ...). Run one with `cargo run -p advanced-07-async --example <name>`. Examples with deterministic output carry an `// expect-stdout:` header; timing-dependent ones check themselves with asserts.
- `snippets/`: blocks that must fail to compile (or must warn), each with the error it must produce in its first line. Snippets are compiled by plain `rustc` without dependencies, so the `tokio::spawn` error demos in sections 6 and 7 replace `tokio::spawn` with a local `spawn` function that has exactly its bounds. The compiler error is the same one tokio gives.
- Exercises (section 9): write your code in `src/exercises.rs` and run `cargo test -p advanced-07-async`. Reference solutions are in `src/solutions.rs` (`cargo test -p advanced-07-async --features solutions`).
- `cargo xtask check course/02-advanced/07-async` builds everything, runs every example, compiles every snippet and runs the tests against the solutions.

**Sections:** [1 · The Future trait](#s1) · [2 · State machines](#s2) · [3 · Wakers and executors](#s3) · [4 · Pin and Unpin](#s4) · [5 · join, spawn, select](#s5) · [6 · Send and 'static](#s6) · [7 · Traits and closures](#s7) · [8 · Blocking](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The Future trait and laziness

A future is a value that can be asked "are you done yet?". That question is the only method on the trait. Here is a mirror of `core::future::Future` and `core::task::Poll` with the names changed so it compiles on its own:

```rust
use std::pin::Pin;
use std::task::Context;

pub enum MyPoll<T> {
    Ready(T),
    Pending,
}

pub trait MyFuture {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> MyPoll<Self::Output>;
}
```

▶ Run: `cargo run -p advanced-07-async --example s01_future_trait_mirror` (adds a tiny always-ready implementation)

Three details carry the whole design:

- **`Poll::Pending` is a promise.** A future that returns `Pending` must have arranged for `cx.waker()` to be woken when progress is possible. Nobody polls it again otherwise (section 3).
- **`self: Pin<&mut Self>`** means the future is not allowed to move between polls, which is what lets `async fn` bodies hold references to their own locals (section 4).
- **There is no thread in the picture.** `poll` is a plain synchronous call that returns quickly. Whoever calls it (an executor) decides when and on which thread.

### Futures are lazy

Calling an `async fn` runs none of its body. It builds the future (capturing the arguments) and returns it. The body starts on the first poll. To show that without a runtime, here is a tiny runner that polls once with `std::task::Waker::noop()`; it is enough for futures that never wait:

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

// Polls once with a no-op waker; enough for futures that never wait.
fn run_ready<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("this tiny runner cannot wait"),
    }
}
```

▶ Run: `cargo run -p advanced-07-async --example s01_run_ready`

**Quiz:** With `run_ready` from above, what does this print?

```rust
async fn greet() -> u32 {
    println!("in greet");
    7
}

fn main() {
    let f = greet();
    println!("before");
    let v = run_ready(f);
    println!("got {v}");
}
```

- **A.** `in greet`, `before`, `got 7`
- **B.** `before`, `in greet`, `got 7`
- **C.** `before`, `got 7` (the body never runs)

<details>
<summary>Answer</summary>

**B.** `before`, `in greet`, `got 7`

Right. `greet()` only builds the state machine. The first `poll`, inside `run_ready`, runs the body up to completion (there is no `.await` to stop at), so `in greet` appears after `before`.

▶ Run: `cargo run -p advanced-07-async --example quiz_s01_lazy_greet`

</details>

### .await is a poll loop that yields

Inside an async body, `fut.await` polls `fut`. If it is `Ready(v)`, the expression evaluates to `v` and the body continues. If it is `Pending`, the enclosing future also returns `Pending` to its own caller, after saving where it was. The next time the outer future is polled it resumes at that same `.await` and polls `fut` again. Pending propagates up to the executor; wakes propagate down from whatever leaf future registered the waker. Section 2 writes this out by hand.

Because an un-awaited future does nothing, the trait is marked `#[must_use]`. Forgetting `.await` is a warning, not an error:

```text
warning: unused implementer of `Future` that must be used
  = note: futures do nothing unless you `.await` or poll them
```

▶ Compiles with this warning: [snippets/s01_forgot_await_warns.rs](snippets/s01_forgot_await_warns.rs)

**Quiz:** This compiles with the warning above. What does running it print?

```rust
async fn greet() {
    println!("in greet");
}

async fn caller() {
    greet(); // forgot .await
    println!("caller done");
}

fn main() {
    run_ready(caller());
}
```

- **A.** Only `caller done`
- **B.** `in greet`, then `caller done`

<details>
<summary>Answer</summary>

**A.** Only `caller done`

Right. `greet()` builds a future that is dropped at the end of the statement without ever being polled, so its body never runs. This is the classic "my log line never appears" bug.

▶ Run: `cargo run -p advanced-07-async --example quiz_s01_forgot_await`

</details>

### Pitfalls

- Treating an `async fn` call like a thread spawn. Nothing runs until something polls it; side effects you expect "in the background" do not happen.
- Ignoring the `` unused implementer of `Future` `` warning. Consider `#![deny(unused_must_use)]` in async-heavy crates.
- Returning `Pending` from a hand-written `poll` without arranging a wake. The task silently stalls.

<a id="s2"></a>

## async fn as a state machine

The compiler turns each async body into an anonymous type with one state per suspension point. Each state stores exactly the locals that are still alive across that `.await`, plus the sub-future being awaited. To make that concrete, here is a leaf future that is `Pending` on its first poll and `Ready(v * 2)` on the second, an async fn that awaits it twice, and a hand-written enum that does the same job:

```rust
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// A leaf future: Pending on the first poll, Ready(v * 2) on the second.
struct Step { v: u32, yielded: bool }

fn step(v: u32) -> Step { Step { v, yielded: false } }

impl Future for Step {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.yielded {
            Poll::Ready(self.v * 2)
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref(); // "poll me again"
            Poll::Pending
        }
    }
}

// What we write:
async fn two_steps() -> u32 {
    let x = step(1).await;
    let y = step(x).await;
    x + y
}

// Roughly what the compiler generates (one variant per suspension point).
enum TwoSteps {
    Start,
    AwaitingX { fut: Step },
    AwaitingY { x: u32, fut: Step },
    Done,
}

impl Future for TwoSteps {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let this = self.get_mut(); // fine here: TwoSteps is Unpin
        loop {
            match this {
                TwoSteps::Start => *this = TwoSteps::AwaitingX { fut: step(1) },
                TwoSteps::AwaitingX { fut } => match Pin::new(fut).poll(cx) {
                    Poll::Ready(x) => *this = TwoSteps::AwaitingY { x, fut: step(x) },
                    Poll::Pending => return Poll::Pending,
                },
                TwoSteps::AwaitingY { x, fut } => match Pin::new(fut).poll(cx) {
                    Poll::Ready(y) => {
                        let out = *x + y;
                        *this = TwoSteps::Done;
                        return Poll::Ready(out);
                    }
                    Poll::Pending => return Poll::Pending,
                },
                TwoSteps::Done => panic!("polled after completion"),
            }
        }
    }
}

// Busy-poll until Ready, counting polls.
fn spin<F: Future>(fut: F) -> (F::Output, u32) {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return (v, polls);
        }
    }
}

fn main() {
    let a = spin(two_steps());
    let b = spin(TwoSteps::Start);
    assert_eq!(a, (6, 3)); // x = 2, y = 4, three polls
    assert_eq!(a, b);
}
```

▶ Run: `cargo run -p advanced-07-async --example s02_state_machine_by_hand`

Both versions return `(6, 3)`: the value 6 after three polls. Notice that `x` lives only in the `AwaitingY` variant, because it is the only local still needed after the second `.await`. The real generated type is a coroutine, not an enum you can name, but the layout idea is the same. One important difference: the generated type is never `Unpin`, because a state may hold references into itself (section 4).

### Size follows what is alive across .await

Since states are stored in one value, a future is at least as big as its largest state. `std::mem::size_of_val` makes this visible:

```rust
use std::mem::size_of_val;

async fn tick() {}

async fn small() {
    tick().await;
}

async fn held() -> u8 {
    let buf = [0u8; 1024];
    tick().await;          // buf is alive across this await
    buf[0]
}

async fn not_held() -> u8 {
    let first = {
        let buf = [0u8; 1024];
        buf[0]             // buf dies before the await
    };
    tick().await;
    first
}

fn main() {
    println!("small:    {}", size_of_val(&small()));
    println!("held:     {}", size_of_val(&held()));
    println!("not_held: {}", size_of_val(&not_held()));
    println!("tick:     {}", size_of_val(&tick()));
}
```

```text
small:    2
held:     1026
not_held: 3
tick:     1
```

▶ Run: `cargo run -p advanced-07-async --example s02_future_sizes`

The same numbers come out with and without `-O`. `held` is roughly the buffer plus a couple of bytes for the inner future and the state tag; scoping the buffer so it dies before the `.await` brings the future back down to 3 bytes. Futures nest by value, so a big local deep inside a call chain inflates every future above it. When a future is large and you cannot restructure it, `Box::pin(big_future).await` moves it to the heap so the parent only stores a pointer.

**Quiz:** This async fn has no `.await` at all. What does `size_of_val(&arg_only([0; 1024]))` print?

```rust
async fn arg_only(buf: [u8; 1024]) -> u8 {
    buf[0]
}
```

- **A.** `1`: with no suspension point there is only a state tag
- **B.** `0`: the future is a zero-sized marker
- **C.** `1025`

<details>
<summary>Answer</summary>

**C.** `1025`

Right. Arguments are moved into the future when you call the function, before the first poll, so the "unresumed" state must store the whole array. Large arguments make large futures even without any `.await`.

▶ Run: `cargo run -p advanced-07-async --example quiz_s02_arg_only_size`

</details>

### Recursion needs indirection

A recursive `async fn` would contain itself by value, so its size would be infinite.

**Quiz:** What happens when you compile this?

```rust
async fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fib(n - 1).await + fib(n - 2).await
    }
}
```

- **A.** It compiles, but deep recursion overflows the stack at run time
- **B.** `error[E0733]: recursion in an async fn requires boxing`

<details>
<summary>Answer</summary>

**B.** `error[E0733]: recursion in an async fn requires boxing`

Right. The compiler adds: "a recursive `async fn` call must introduce indirection such as `Box::pin` to avoid an infinitely sized future". Boxing the recursive call puts the inner future behind a pointer of known size.

▶ Must fail with E0733: [snippets/quiz_s02_async_recursion.rs](snippets/quiz_s02_async_recursion.rs)

</details>

The fix is to box the recursive call, which works directly inside the `async fn`; the older style returns a boxed trait object:

```rust
use std::future::Future;
use std::pin::Pin;

async fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        Box::pin(fib(n - 1)).await + Box::pin(fib(n - 2)).await
    }
}

// The older style: return a boxed trait object explicitly.
fn fib_boxed(n: u32) -> Pin<Box<dyn Future<Output = u64>>> {
    Box::pin(async move {
        if n < 2 { n as u64 } else { fib_boxed(n - 1).await + fib_boxed(n - 2).await }
    })
}
```

▶ Run: `cargo run -p advanced-07-async --example s02_boxed_recursion` (computes `fib(20)` both ways)

### async blocks and move

An `async { ... }` block is an anonymous future, like a closure is an anonymous function. And like a closure, it captures by reference unless told otherwise. Returning a borrowing block from a function fails:

```rust
use std::future::Future;

fn make() -> impl Future<Output = usize> {
    let name = String::from("ferris");
    async { name.len() }
}
```

```text
error[E0373]: async block may outlive the current function, but it borrows `name`, which is owned by the current function
help: to force the async block to take ownership of `name` (and any other referenced variables), use the `move` keyword
```

▶ Must fail with E0373: [snippets/s02_async_block_borrows_local.rs](snippets/s02_async_block_borrows_local.rs)

`async move { name.len() }` fixes it. The same rule shows up with `tokio::spawn` in section 6.

### Pitfalls

- Holding a large buffer or a big struct across an `.await` when it is only needed before it. Scope it in a block.
- Passing large values by value into async fns; they are stored in the future from the moment of the call.
- Expecting `async fn` recursion to "just work". Box the recursive call.
- Forgetting `move` on an async block that outlives the current function.

<a id="s3"></a>

## Wakers and a hand-rolled executor

An executor is a loop: poll a future, and if it is `Pending`, sleep until someone calls the waker, then poll again. A `Waker` is a type-erased handle (a data pointer plus a vtable) that knows how to reschedule one task. The standard library lets you build one from any `Arc<impl Wake>`. Here is a complete single-future executor, using thread parking as the sleep mechanism, plus a timer future that wakes itself from another thread:

```rust
use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

// A waker that unparks the thread running block_on.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(), // sleep until some wake() unparks us
        }
    }
}

// A timer future: the first poll starts a thread that wakes us later.
struct Shared { done: bool, waker: Option<Waker> }

struct Delay { dur: Duration, shared: Option<Arc<Mutex<Shared>>> }

fn delay(dur: Duration) -> Delay { Delay { dur, shared: None } }

impl Future for Delay {
    type Output = ();
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if let Some(shared) = &self.shared {
            let mut s = shared.lock().unwrap();
            if s.done {
                return Poll::Ready(());
            }
            s.waker = Some(cx.waker().clone()); // always keep the newest waker
            return Poll::Pending;
        }
        let shared = Arc::new(Mutex::new(Shared { done: false, waker: Some(cx.waker().clone()) }));
        let remote = Arc::clone(&shared);
        let dur = self.dur;
        thread::spawn(move || {
            thread::sleep(dur);
            let mut s = remote.lock().unwrap();
            s.done = true;
            if let Some(w) = s.waker.take() {
                w.wake();
            }
        });
        self.shared = Some(shared);
        Poll::Pending
    }
}

fn main() {
    let start = Instant::now();
    let out = block_on(async {
        delay(Duration::from_millis(100)).await;
        delay(Duration::from_millis(100)).await;
        "done"
    });
    let ms = start.elapsed().as_millis();
    assert_eq!(out, "done");
    assert!((200..1000).contains(&ms), "{ms}"); // about 200 ms, with slack for slow machines
}
```

▶ Run: `cargo run -p advanced-07-async --example s03_block_on_executor`

Running it prints nothing but finishes in about 200 ms. The main thread spends that time parked, not spinning. Things worth noticing:

- **Only leaf futures touch the waker.** The async block never sees it; it just forwards `cx` through each `.await`. `Delay` is the leaf that stores the waker and a different thread calls it.
- **Store the newest waker on every `Pending`.** An executor may move a task or hand out a different waker between polls. Real code often uses `Waker::will_wake` to skip the clone when nothing changed.
- **Waking is not polling.** `wake()` only says "schedule me". The executor decides when to poll. Spurious polls are allowed, so `poll` must always re-check its condition.

> tokio's executor works on the same contract, with a run queue of many tasks instead of one future, a pool of worker threads, and an I/O driver (built on OS readiness APIs such as epoll and kqueue) and timer wheel that call wakers when sockets become ready or deadlines pass.

A future can also wake itself immediately with `cx.waker().wake_by_ref()`, which means "I made progress, poll me again soon". That is how a cooperative yield works:

```rust
struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        POLLS.fetch_add(1, Ordering::Relaxed); // a static AtomicU32 counter
        if self.0 == 0 {
            Poll::Ready("liftoff")
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref(); // ask to be polled again
            Poll::Pending
        }
    }
}
```

The complete program (with `block_on`, the `POLLS` static and a `main`) is linked from the answer below.

**Quiz:** With the `block_on` above, how many times is `poll` called by `block_on(Countdown(3))`?

- **A.** 4
- **B.** 3
- **C.** 1, because `wake_by_ref` loops inside the same poll

<details>
<summary>Answer</summary>

**A.** 4

Right. Polls at 3, 2 and 1 return `Pending` (each after unparking the thread, so the following `park` returns immediately), and the fourth poll sees 0 and returns `Ready("liftoff")`.

▶ Run: `cargo run -p advanced-07-async --example s03_countdown_wake_by_ref` (prints `liftoff after 4 polls`)

</details>

**Quiz:** A future's `poll` returns `Poll::Pending` and never touches `cx`. What does `block_on` do with it?

- **A.** Panics with a message that the future returned Pending without waking
- **B.** Polls it in a tight loop at 100% CPU
- **C.** Parks forever: no progress, no CPU use, no error

<details>
<summary>Answer</summary>

**C.** Parks forever: no progress, no CPU use, no error

Right. Nothing ever calls `unpark`, so `thread::park` never returns (barring a rare spurious wakeup, after which it polls, gets `Pending` and parks again). In tokio the same bug shows up as a task that silently never completes. The example below shows it with a bounded `park_timeout` instead of hanging.

▶ Run: `cargo run -p advanced-07-async --example quiz_s03_missing_wake`

</details>

### Pitfalls

- Saving the waker from the first poll only. Always store `cx.waker()` (or check `will_wake`) on each `Pending`.
- Calling `wake()` while holding a lock that `poll` also takes, on an executor that polls inline on wake. Release locks before waking when you can.
- Assuming one wake equals one poll. Executors may coalesce wakes or poll spuriously; `poll` must be idempotent.

<a id="s4"></a>

## Pin and Unpin

An async body may borrow one of its own locals across an `.await`. Both the local and the reference then live inside the same future value:

```rust
async fn self_ref() -> i32 {
    let data = [1, 2, 3];
    let r = &data[1];        // r points into this future's own state
    YieldOnce(false).await;  // both data and r are stored across the await
    *r
}
```

`YieldOnce(false)` is a leaf future like `Step` above: `Pending` on its first poll, `Ready(())` on the second. The full program is linked from the last quiz of this section.

If that future were moved after the first poll (say, by `mem::swap` or by returning it from a function), `r` would still point at the old address. `Pin<P>` is the type-level promise that prevents this: once a value is behind `Pin<&mut T>` or `Pin<Box<T>>`, safe code can no longer get a `&mut T` to it, so it can never be moved again until it is dropped. That is why `poll` takes `self: Pin<&mut Self>`: the executor promises not to move the future between polls.

### Unpin opts out

`Unpin` is an auto trait meaning "moving this is fine even after pinning". Almost every type is `Unpin`: integers, `String`, `Vec`, `Box<T>`, and hand-written futures like `Step` and `Countdown` that contain no self-references. For `Unpin` types, `Pin` is a no-op wrapper: `Pin::new`, `Pin::get_mut` and `DerefMut` all work. The compiler-generated futures of `async fn` and `async` blocks are never `Unpin`, and you can opt your own type out with a `PhantomPinned` field.

**Quiz:** This async fn contains no `.await`, so it cannot hold a self-reference. Does polling it through `Pin::new` compile?

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Waker};

async fn work() -> u32 { 1 }

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut fut = work();
    let _ = Pin::new(&mut fut).poll(&mut cx);
}
```

- **A.** Yes: with no suspension point the future is `Unpin`
- **B.** No: `` error[E0277]: `{async fn body of work()}` cannot be unpinned ``

<details>
<summary>Answer</summary>

**B.** No: `` error[E0277]: `{async fn body of work()}` cannot be unpinned ``

Right. `Pin::new` requires `T: Unpin`, and async fn futures are `!Unpin` regardless of their body. The error even suggests the fix: "consider using the `pin!` macro".

▶ Must fail with E0277: [snippets/quiz_s04_pin_new_async_fn.rs](snippets/quiz_s04_pin_new_async_fn.rs)

</details>

### Three ways to pin

```rust
use std::future::{self, Future};
use std::marker::PhantomPinned;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

async fn work() -> u32 { 1 }

fn is_unpin<T: Unpin>(_: &T) {}

struct Pinned {
    _data: String,
    _pin: PhantomPinned, // opts this type out of Unpin
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());

    // 1. pin! pins on the stack; the result is Pin<&mut impl Future>.
    let mut fut = pin!(work());
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(1));

    // 2. Box::pin pins on the heap; the Pin<Box<_>> itself is Unpin and movable.
    let boxed: Pin<Box<dyn Future<Output = u32>>> = Box::pin(work());
    is_unpin(&boxed);
    let mut v = vec![boxed]; // moving the box does not move the future inside
    assert_eq!(v[0].as_mut().poll(&mut cx), Poll::Ready(1));

    // 3. Unpin futures need no pinning ceremony at all.
    let mut ready = future::ready(5);
    is_unpin(&ready);
    assert_eq!(Pin::new(&mut ready).poll(&mut cx), Poll::Ready(5));

    // 4. Pin<&mut T> for a !Unpin T hides &mut T: no mem::swap, no get_mut.
    let p = pin!(Pinned { _data: String::from("x"), _pin: PhantomPinned });
    let _shared: &Pinned = &p; // Deref to &T is still allowed
}
```

▶ Run: `cargo run -p advanced-07-async --example s04_three_ways_to_pin`

Calling `p.get_mut()` on that last value is rejected with `` error[E0277]: `PhantomPinned` cannot be unpinned `` ([snippets/s04_get_mut_phantom_pinned.rs](snippets/s04_get_mut_phantom_pinned.rs)). `Pin::as_mut` reborrows a `Pin<&mut T>` so you can poll the same pinned future repeatedly without consuming the pin.

**Quiz:** A `Box::pin(self_ref())` future is polled once (it returns `Pending` and now holds the self-reference), then the box is moved into a `Vec` and polled again. What happens?

- **A.** It compiles and the second poll returns `Ready(2)`
- **B.** Compile error: a pinned value cannot be moved
- **C.** It compiles, but the self-reference now dangles

<details>
<summary>Answer</summary>

**A.** It compiles and the second poll returns `Ready(2)`

Right. Moving a `Pin<Box<F>>` moves only the pointer. The future stays at its heap address, so the reference into its own state remains valid. This is why `Box::pin` is the go-to when a pinned future has to be stored in a struct or collection.

▶ Run: `cargo run -p advanced-07-async --example s04_self_ref_box_pin` (prints `Pending`, then `Ready(2)`)

</details>

You meet pinning in day-to-day code when a future must be polled by `&mut` more than once, for example a deadline reused across loop iterations of `select!` (section 5). `&mut F` only implements `Future` when `F: Unpin`, so you pin first with `std::pin::pin!` (or `tokio::pin!`). Writing your own combinator over `!Unpin` fields needs pin projection, which is covered in the [unsafe deep dive](../09-unsafe-ffi/README.md); the `pin-project-lite` crate does it without unsafe in your code.

### Pitfalls

- Reaching for `Box::pin` everywhere. `pin!` pins on the stack with no allocation when the future does not need to outlive the scope.
- Thinking `Pin` does something at run time. It is purely a compile-time restriction on getting `&mut T`.
- Requiring `F: Unpin` in your APIs just to call `Pin::new`. Take `Pin<&mut F>` or pin internally instead, so callers can pass async fn futures.

<a id="s5"></a>

## Concurrency with join, spawn and select

From here on we use tokio as the executor. Writing `.await` after `.await` is sequential: the second future is not even created until the first finishes. To make progress on several futures at once inside one task, poll them together with `join!`.

```rust
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch(id: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    id
}

#[tokio::main]
async fn main() {
    // Sequential: each await finishes before the next future is even created.
    let t = Instant::now();
    let a = fetch(1, 100).await;
    let b = fetch(2, 100).await;
    let c = fetch(3, 100).await;
    let seq = t.elapsed().as_millis();
    println!("sequential: {:?} in ~{seq} ms", (a, b, c));

    // Concurrent: join! polls all three inside the current task.
    let t = Instant::now();
    let (a, b, c) = tokio::join!(fetch(1, 100), fetch(2, 100), fetch(3, 100));
    let conc = t.elapsed().as_millis();
    println!("tokio::join!: {:?} in ~{conc} ms", (a, b, c));

    assert!(seq >= 300 && conc >= 100 && conc < seq, "{seq} {conc}");
}
```

▶ Run: `cargo run -p advanced-07-async --example s05_sequential_vs_join`

`futures::join!` from the `futures` crate does the same as `tokio::join!` without tying the code to tokio.

**Quiz:** Roughly what are `seq` and `conc`?

- **A.** About 300 ms and about 300 ms: one task can only do one thing at a time
- **B.** About 100 ms and about 100 ms: the runtime overlaps awaits automatically
- **C.** About 300 ms and about 100 ms

<details>
<summary>Answer</summary>

**C.** About 300 ms and about 100 ms

Right. The checked run printed about 303 ms for the sequential version and about 101 ms for `join!`. `join!` polls each future in turn; all three timers are registered on the first pass, so they run down together.

</details>

### Tasks versus futures

`join!` keeps everything in one task: the futures make progress only when that task is polled, and they never run in parallel. `tokio::spawn` instead hands a future to the runtime as a new task, which the multi-threaded scheduler can run on another worker. Two consequences:

- A spawned task starts running without anyone awaiting it. The `JoinHandle` is only a way to get the output (`Result<T, JoinError>`, which is `Err` on panic or abort).
- Dropping a `JoinHandle` detaches the task; it does not cancel it. Call `handle.abort()` to cancel, after which awaiting the handle gives a `JoinError` whose `is_cancelled()` is true.

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        sleep(Duration::from_millis(50)).await;
        println!("detached task finished");
    });
    drop(handle);
    sleep(Duration::from_millis(150)).await;
    println!("main done");
}
```

**Quiz:** What does this program print?

- **A.** `detached task finished`, then `main done`
- **B.** Only `main done`: dropping the handle cancelled the task

<details>
<summary>Answer</summary>

**A.** `detached task finished`, then `main done`

Right. The task belongs to the runtime, not to the handle. It finishes its 50 ms sleep while `main` is still in its 150 ms sleep. (If `main` returned first, the runtime would shut down and drop the task, which is a different way to lose work.)

▶ Run: `cargo run -p advanced-07-async --example s05_dropped_handle_detaches`

</details>

### select! and cancellation by drop

`tokio::select!` polls several futures and finishes with the first one that completes. The others are simply dropped. There is no exception, no signal, no cleanup hook: a future that is dropped just never gets polled again, and its locals are dropped wherever it was suspended.

```rust
use std::time::Duration;
use tokio::time::sleep;

struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped: {}", self.0);
    }
}

async fn slow() -> &'static str {
    let _g = Guard("slow");
    println!("slow: started");
    sleep(Duration::from_millis(200)).await;
    println!("slow: finished");
    "slow"
}

async fn fast() -> &'static str {
    let _g = Guard("fast");
    sleep(Duration::from_millis(50)).await;
    "fast"
}

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        v = slow() => v,
        v = fast() => v,
    };
    println!("winner: {winner}");
}
```

**Quiz:** What is the output?

- **A.** `slow: started`, `dropped: fast`, `winner: fast`, and later `slow: finished`, `dropped: slow`
- **B.** `slow: started`, `dropped: fast`, `dropped: slow`, `winner: fast`
- **C.** `slow: started`, `winner: fast` (the losing future's guard is leaked)

<details>
<summary>Answer</summary>

**B.** `slow: started`, `dropped: fast`, `dropped: slow`, `winner: fast`

Right. `fast` completes, dropping its own guard as its body ends. `select!` then drops the `slow` future, suspended at its `sleep`, which drops its guard. `slow: finished` never prints. Only then does the branch value reach `println!`.

▶ Run: `cargo run -p advanced-07-async --example s05_select_cancels_by_drop`

</details>

This is why *cancellation safety* matters. If a future has done part of its work when it is dropped, that work is lost. tokio documents this per method: `mpsc::Receiver::recv` is documented as cancel safe (no message is lost if the branch loses), while `AsyncReadExt::read_exact` is documented as not cancel safe ("some data may already have been read into `buf`"). In a loop, prefer cancel-safe operations as branches, and create long-lived futures once outside the loop and poll them by `&mut`, which requires pinning:

```rust
use std::pin::pin;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    tokio::spawn(async move {
        for i in 0.. {
            if tx.send(i).await.is_err() { break; }
            sleep(Duration::from_millis(30)).await;
        }
    });

    // One deadline for the whole loop: create it once, pin it, poll it by &mut.
    let mut deadline = pin!(sleep(Duration::from_millis(100)));
    let mut got = Vec::new();
    loop {
        tokio::select! {
            _ = &mut deadline => break,
            Some(v) = rx.recv() => got.push(v), // recv is cancel safe
        }
    }
    println!("received {} messages before the deadline", got.len());
}
```

▶ Run: `cargo run -p advanced-07-async --example s05_select_loop_pinned_deadline`

Without the `pin!`, `_ = &mut deadline` fails with `` error[E0277]: `PhantomPinned` cannot be unpinned `` and the note "required for `&mut Sleep` to implement `Future`". The exact message count depends on timing (the checked run received 4).

To see what cancellation safety means in practice, this example reads the same 4 bytes through an in-memory pipe twice while another `select!` branch wins in the middle: a fresh `read_exact` on each iteration loses the 2 bytes it had already read (and then hits end of file), while `read` into a buffer kept outside the loop keeps them.

▶ Run: `cargo run -p advanced-07-async --example s05_cancel_safety_read_exact`

### Pitfalls

- Awaiting independent operations one after another when they could be joined.
- Assuming dropping a `JoinHandle` cancels the task. It detaches; use `abort()`.
- Putting a non-cancel-safe operation (partial reads, a lock you then lose your place for) in a `select!` loop, or recreating a deadline future on each iteration so it never fires.
- Expecting a `Drop`-based cleanup to be able to `.await`. Destructors are synchronous.

<a id="s6"></a>

## Send, 'static and tokio::spawn

The multi-threaded runtime may poll a task on one worker, suspend it, and resume it on another. So `tokio::spawn` requires the whole future to be movable across threads:

```rust
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    // ...
}
```

▶ Run: `cargo run -p advanced-07-async --example s06_spawn_signature` (a wrapper with the same signature that forwards to `tokio::spawn`)

A future is `Send` only if every value stored across an `.await` is `Send`. Values that live entirely between two awaits are never stored in the state machine, so they do not matter. This is the same auto-trait reasoning as in the [threads, Send and Sync deep dive](../06-concurrency/README.md), applied to the generated state type.

```rust
use std::rc::Rc;

async fn tick() {}

#[tokio::main]
async fn main() {
    let h = tokio::spawn(async {
        let shared = Rc::new(5);
        tick().await;          // Rc is alive across this await
        println!("{shared}");
    });
    h.await.unwrap();
}
```

```text
error: future cannot be sent between threads safely
  = help: within `{async block@...}`, the trait `Send` is not implemented for `Rc<i32>`
note: future is not `Send` as this value is used across an await
```

▶ Must fail to compile: [snippets/s06_rc_across_await.rs](snippets/s06_rc_across_await.rs)

The error has no code. The note points at the exact `.await` and the value held across it. The same happens, constantly in real code, with a `std::sync::MutexGuard`, which is `!Send` because it must be unlocked on the thread that locked it:

```rust
use std::sync::{Arc, Mutex};

async fn save(_v: u32) {}

#[tokio::main]
async fn main() {
    let counter = Arc::new(Mutex::new(0u32));
    let c = Arc::clone(&counter);
    tokio::spawn(async move {
        let mut guard = c.lock().unwrap();
        *guard += 1;
        save(*guard).await;    // guard still alive here
    })
    .await
    .unwrap();
}
```

This fails with the same `future cannot be sent between threads safely`, naming `std::sync::MutexGuard<'_, u32>`.

▶ Must fail to compile: [snippets/s06_mutex_guard_across_await.rs](snippets/s06_mutex_guard_across_await.rs)

**Quiz:** You add an explicit `drop` before the await. Does it compile now with rustc 1.97?

```rust
use std::sync::{Arc, Mutex};

async fn save(_v: u32) {}

#[tokio::main]
async fn main() {
    let counter = Arc::new(Mutex::new(0u32));
    let c = Arc::clone(&counter);
    tokio::spawn(async move {
        let mut guard = c.lock().unwrap();
        *guard += 1;
        let v = *guard;
        drop(guard);           // explicit drop before the await
        save(v).await;
    })
    .await
    .unwrap();
}
```

- **A.** Yes: the guard is dead at the await
- **B.** No: still `future cannot be sent between threads safely`

<details>
<summary>Answer</summary>

**B.** No: still `future cannot be sent between threads safely`

Right. The checked build still fails, with the note "await occurs here, with `mut guard` maybe used later". The `Send` analysis for the generated type goes by the variable's lexical scope, and `drop(guard)` moves the value without ending the binding's scope. End the scope with a block instead.

▶ Must fail to compile: [snippets/quiz_s06_drop_guard_still_not_send.rs](snippets/quiz_s06_drop_guard_still_not_send.rs)

</details>

### Three fixes

```rust
use std::rc::Rc;
use std::sync::{Arc, Mutex};

async fn save(_v: u32) {}

#[tokio::main]
async fn main() {
    // Fix 1: end the guard's scope before the await.
    let counter = Arc::new(Mutex::new(0u32));
    let c = Arc::clone(&counter);
    tokio::spawn(async move {
        let v = {
            let mut guard = c.lock().unwrap();
            *guard += 1;
            *guard
        }; // guard dropped here
        save(v).await;
    })
    .await
    .unwrap();

    // Fix 2: an async-aware mutex whose guard is Send.
    let counter2 = Arc::new(tokio::sync::Mutex::new(0u32));
    let c2 = Arc::clone(&counter2);
    tokio::spawn(async move {
        let mut guard = c2.lock().await;
        *guard += 1;
        save(*guard).await; // fine: tokio's MutexGuard<u32> is Send
    })
    .await
    .unwrap();

    // Fix 3: keep !Send state on one thread with a LocalSet.
    let local = tokio::task::LocalSet::new();
    let out = local
        .run_until(async {
            tokio::task::spawn_local(async {
                let shared = Rc::new(5);
                save(1).await;
                *shared
            })
            .await
            .unwrap()
        })
        .await;
    assert_eq!(out, 5);
}
```

▶ Run: `cargo run -p advanced-07-async --example s06_three_send_fixes`

Prefer fix 1 when the critical section has no awaits; a `std::sync::Mutex` held briefly is cheaper than tokio's. Use `tokio::sync::Mutex` only when you genuinely need to hold the lock across an `.await`. `spawn_local` drops the `Send` bound (it still needs `'static`) by pinning the task to the thread driving the `LocalSet`.

**Quiz:** No spawn this time: the `Rc` lives across awaits in the body of `#[tokio::main]` itself. Does it compile?

```rust
use std::rc::Rc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let shared = Rc::new(5);
    tokio::time::sleep(Duration::from_millis(10)).await; // Rc alive across await
    let (a, b) = tokio::join!(async { *shared + 1 }, async { *shared + 2 });
    println!("{a} {b}");
}
```

- **A.** Yes, it prints `6 7`
- **B.** No: the multi-threaded runtime requires every future to be `Send`

<details>
<summary>Answer</summary>

**A.** Yes, it prints `6 7`

Right. `#[tokio::main]` passes the body to `Runtime::block_on`, which polls it on the calling thread and has no `Send` bound. `join!` does not spawn either. Only futures handed to `tokio::spawn` must be `Send`.

▶ Run: `cargo run -p advanced-07-async --example quiz_s06_rc_in_tokio_main`

</details>

### Why 'static

A spawned task can outlive the function that spawned it (dropping the handle detaches it), so it cannot borrow that function's locals:

```text
error[E0373]: async block may outlive the current function, but it borrows `names`, which is owned by the current function
  = note: async blocks are not executed immediately and must either take a reference or ownership of outside variables they use
```

▶ Must fail with E0373: [snippets/s06_spawn_borrows_local.rs](snippets/s06_spawn_borrows_local.rs)

Use `async move` with owned data or an `Arc` clone per task. `join!`, by contrast, borrows freely, because the joined futures cannot outlive the statement that awaits them. That makes `join!` (or `futures::future::join_all`) the right tool when you want concurrency over borrowed data without parallelism.

▶ Run: `cargo run -p advanced-07-async --example s06_join_borrows_freely`

### Pitfalls

- Relying on `drop(x)` before an `.await` to make a future `Send`. Use a block scope.
- Switching every mutex to `tokio::sync::Mutex` to silence the error. It is slower and only needed when holding the lock across awaits.
- Getting the error far from the cause: a non-`Send` value deep in a callee's future surfaces at the outermost `spawn`. Read the "used across an await" note to find it.
- Wrapping everything in `Arc` to satisfy `'static` when `join!` over borrows would do.

<a id="s7"></a>

## Async in traits and closures

`async fn` in traits has been stable since Rust 1.75. Each method desugars to a method returning an anonymous `impl Future`, one type per implementation. That has two consequences you hit quickly.

### Callers cannot require Send

For a public trait, rustc warns by default:

```rust
pub trait Store {
    async fn get(&self, key: u32) -> Option<String>;
}
```

```text
warning: use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified
  = note: `#[warn(async_fn_in_trait)]` on by default
```

▶ Compiles with this warning: [snippets/s07_async_fn_in_pub_trait_warns.rs](snippets/s07_async_fn_in_pub_trait_warns.rs)

The reason: a generic caller that wants to `tokio::spawn` the returned future has no way to say "and it must be `Send`". Trying it gives "future cannot be sent between threads safely", with the note "future is not `Send` as it awaits another future which is not `Send`" ([snippets/s07_generic_caller_cannot_require_send.rs](snippets/s07_generic_caller_cannot_require_send.rs)). The fix, also suggested by the compiler, is to write the desugared signature with the bound you want. Implementors can still write `async fn`:

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub trait Store {
    // Desugared form: the trait promises a Send future.
    fn get(&self, key: u32) -> impl Future<Output = u32> + Send;
}

struct Mem;

impl Store for Mem {
    // Implementors can still write `async fn`; it must satisfy the Send bound.
    async fn get(&self, key: u32) -> u32 {
        key * 10
    }
}

fn spawn_get<S: Store + Send + Sync + 'static>(s: Arc<S>) -> tokio::task::JoinHandle<u32> {
    tokio::spawn(async move { s.get(1).await })
}

// For dyn: box the future by hand.
pub trait DynStore: Send + Sync {
    fn get(&self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + '_>>;
}

impl DynStore for Mem {
    fn get(&self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + '_>> {
        Box::pin(async move { key * 100 })
    }
}
```

▶ Run: `cargo run -p advanced-07-async --example s07_send_bound_in_trait`

Adding `+ Send` is a promise for all implementations: an implementation that holds an `Rc` across an `.await` no longer compiles ([snippets/s07_impl_breaks_send_bound.rs](snippets/s07_impl_breaks_send_bound.rs)). Removing the bound later is a breaking change, so decide deliberately.

**Quiz:** What happens with an `async fn` trait used as a trait object?

```rust
trait Store {
    async fn get(&self, key: u32) -> Option<String>;
}

fn use_it(_s: &dyn Store) {}
```

- **A.** It compiles; the compiler boxes the futures automatically for `dyn`
- **B.** It compiles with only the `async_fn_in_trait` warning
- **C.** `` error[E0038]: the trait `Store` is not dyn compatible ``

<details>
<summary>Answer</summary>

**C.** `` error[E0038]: the trait `Store` is not dyn compatible ``

Right. The note says "...because method `get` is `async`". Each implementation returns a differently sized future, so there is no single vtable signature. Return `Pin<Box<dyn Future>>` by hand, as in `DynStore` above, or use a helper crate such as `async-trait`. (No warning here because the trait is private.)

▶ Must fail with E0038: [snippets/quiz_s07_async_fn_not_dyn_compatible.rs](snippets/quiz_s07_async_fn_not_dyn_compatible.rs)

</details>

### Async closures and AsyncFn bounds

The old pattern `|| async { ... }` is a closure that returns a future. The future cannot borrow from the closure's captured state, because it can outlive the call:

```rust
fn main() {
    let mut log: Vec<u32> = Vec::new();
    let mut f = || async { log.push(1) };
    let _ = f();
}
```

```text
error: captured variable cannot escape `FnMut` closure body
```

▶ Must fail to compile: [snippets/s07_closure_future_cannot_borrow.rs](snippets/s07_closure_future_cannot_borrow.rs)

Async closures (`async |x| ...`) and the `AsyncFn`, `AsyncFnMut` and `AsyncFnOnce` bounds, stable since Rust 1.85, solve this: the returned future is allowed to borrow from the closure for the duration of the call, so mutation through captures works. Plain closures returning futures still satisfy `AsyncFn` bounds. This builds on the closure traits from the [closures deep dive](../04-closures-iterators/README.md).

```rust
// Takes any async closure that can be called repeatedly by shared reference.
async fn twice<F: AsyncFn(u32) -> u32>(f: F) -> u32 {
    f(1).await + f(2).await
}

// AsyncFnMut: the returned future may borrow the closure's mutable state.
async fn feed<F: AsyncFnMut(u32)>(mut f: F) {
    for i in 0..3 {
        f(i).await;
    }
}

fn main() {
    let offset = 10;
    let add = async |x: u32| x + offset;
    assert_eq!(run_ready(twice(add)), 23);

    let mut log = Vec::new();
    run_ready(feed(async |x| log.push(x)));
    assert_eq!(log, [0, 1, 2]);

    // Ordinary closures returning futures still work with AsyncFn bounds.
    assert_eq!(run_ready(twice(|x| async move { x * 3 })), 9);
}
```

▶ Run: `cargo run -p advanced-07-async --example s07_async_closures` (includes `run_ready` from section 1)

### Pitfalls

- Shipping a public trait with bare `async fn` methods when users will spawn the futures. Decide on `+ Send` up front.
- Expecting `dyn Trait` to work with `async fn` methods. Box the future yourself.
- Writing `F: Fn() -> Fut, Fut: Future` and then fighting borrow errors. `AsyncFnMut` lets the future borrow the closure's state.

<a id="s8"></a>

## Blocking and runtime hygiene

An executor can only switch tasks at an `.await` that returns `Pending`. Code that blocks the thread (synchronous I/O, `std::thread::sleep`, a long CPU loop, a contended `std::sync::Mutex`) never yields, so every other task scheduled on that worker waits. On the current-thread runtime that means every task:

```rust
use std::time::{Duration, Instant};

async fn bad() {
    std::thread::sleep(Duration::from_millis(100)); // blocks the whole worker thread
}

async fn good() {
    tokio::time::sleep(Duration::from_millis(100)).await; // yields to the runtime
}

async fn offloaded() {
    tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(100)))
        .await
        .unwrap();
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let t = Instant::now();
    tokio::join!(bad(), bad());
    let blocking = t.elapsed().as_millis();

    let t = Instant::now();
    tokio::join!(good(), good());
    let yielding = t.elapsed().as_millis();

    let t = Instant::now();
    tokio::join!(offloaded(), offloaded());
    let pooled = t.elapsed().as_millis();
    println!("{blocking} {yielding} {pooled}");
    assert!(blocking >= 200 && yielding < blocking && pooled < blocking, "{blocking} {yielding} {pooled}");
}
```

**Quiz:** Roughly what is `blocking`, the time for `join!(bad(), bad())`?

- **A.** About 100 ms, because `join!` runs them concurrently
- **B.** About 200 ms
- **C.** It deadlocks

<details>
<summary>Answer</summary>

**B.** About 200 ms

Right. Each `bad()` blocks the only thread for its whole first poll, so the two sleeps happen one after the other. The checked run printed about 200 ms for `bad`, about 101 ms for `good`, and about 100 ms for `spawn_blocking`, which runs the closures on tokio's separate blocking thread pool.

▶ Run: `cargo run -p advanced-07-async --example s08_blocking_vs_yielding`

</details>

`#[tokio::main]` builds the multi-threaded runtime by default, which hides the problem until enough workers are blocked at once. Rules of thumb: use the async version of I/O and timers; move blocking or CPU-heavy work to `spawn_blocking` (whose closure must be `Send + 'static`); for long CPU loops that must stay async, insert `tokio::task::yield_now().await` periodically.

### Timeouts are cancellation

`tokio::time::timeout` wraps a future and returns `Err(Elapsed)` if the deadline passes first. Like `select!`, it cancels by dropping the inner future, so everything from section 5 about cancellation safety applies.

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn slow() -> u32 {
    sleep(Duration::from_millis(200)).await;
    1
}

#[tokio::main]
async fn main() {
    let fast = timeout(Duration::from_millis(500), slow()).await;
    assert_eq!(fast, Ok(1));

    let late = timeout(Duration::from_millis(50), slow()).await;
    match &late {
        Ok(v) => println!("got {v}"),
        Err(e) => println!("error: {e}"), // the inner future was dropped
    }
}
```

```text
error: deadline has elapsed
```

▶ Run: `cargo run -p advanced-07-async --example s08_timeout_cancels`

### Runtimes are not interchangeable

The `Future` trait is in `core`, but timers, sockets, spawning and the reactor that calls wakers belong to a runtime. A `tokio::time::sleep` needs a tokio runtime to be running; polling it with the `block_on` from section 3 (or `futures::executor::block_on`) outside one panics with "there is no reactor running, must be called from the context of a Tokio 1.x runtime". Other ecosystems make different choices: smol on native targets, `wasm-bindgen-futures` driving futures from the browser's JavaScript event loop, and WASI targets, whose executors build on what the host provides. Library code that sticks to `core` and `futures` traits (as `futures::join!` does) stays portable; code that calls `tokio::spawn` does not.

▶ Run: `cargo run -p advanced-07-async --example s08_no_reactor_panics` (panics on purpose)

### Pitfalls

- Calling blocking APIs (file I/O through `std::fs`, a synchronous HTTP client, `thread::sleep`) directly in async code.
- Nesting runtimes: calling `Runtime::block_on` from inside an async context panics in tokio with "Cannot start a runtime from within a runtime" (`cargo run -p advanced-07-async --example s08_nested_runtime_panics`).
- Treating `timeout` as "stop waiting but let it finish". The inner future is dropped; spawn it if it must complete.
- Assuming a library is runtime-agnostic because it exposes plain futures. Check what its leaf futures need.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Exercises 1, 3 and 4 use tokio; exercise 2 is std-only.

Work in [`src/exercises.rs`](src/exercises.rs): each exercise is a function or type with a `todo!()` body and a doc comment stating the task. Check your work with `cargo test -p advanced-07-async` (the tests are in [`tests/exercises.rs`](tests/exercises.rs)). The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p advanced-07-async --features solutions` runs the same tests against them.

### 1. Join three loads [Level 1]

`load_all` loads three values one after another and takes about 450 ms. Make it take about 200 ms without spawning. The tests check the results and that the elapsed time is at least 200 ms and under 300 ms.

<!-- not checked: the starting point shown in the doc comment of load_all in src/exercises.rs -->
```rust
pub async fn load(name: &str, ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    format!("{name} loaded")
}

// Starting point (sequential):
pub async fn load_all() -> (String, String, String) {
    let a = load("user", 100).await;
    let b = load("posts", 150).await;
    let c = load("prefs", 200).await;
    (a, b, c)
}
```

<details>
<summary>Hint</summary>

The three loads are independent. Which macro polls several futures inside the current task and returns a tuple of their outputs? The total becomes the longest single load.

</details>

<details>
<summary>Show solution</summary>

```rust
pub async fn load_all() -> (String, String, String) {
    tokio::join!(load("user", 100), load("posts", 150), load("prefs", 200))
}
```

▶ Tested as `load_all` in [src/solutions.rs](src/solutions.rs): `cargo test -p advanced-07-async --features solutions ex1`

`join!` polls all three futures in one task, so their timers run at the same time and the total is the longest one (about 200 ms). No `'static` or `Send` bounds are involved because nothing is spawned.

</details>

### 2. A Countdown future on your own executor [Level 2]

Std only. Write `Countdown::new(n)`, a future whose output is `(Vec<u32>, u32)`: the ticks it counted down through (`[3, 2, 1]` for 3) and the number of times it was polled. `src/exercises.rs` provides the `block_on` from section 3; the tests drive `Countdown` with it, await it inside an async block, and also await it on tokio.

<details>
<summary>Hint</summary>

Keep `remaining`, `polls` and `ticks` in the struct. It has no self-references, so it is `Unpin` and you can use `&mut *self`. Each `Pending` must be preceded by `cx.waker().wake_by_ref()`, or `block_on` parks forever. Return the vector with `std::mem::take`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub struct Countdown {
    remaining: u32,
    polls: u32,
    ticks: Vec<u32>,
}

impl Countdown {
    /// A countdown starting at `n`.
    pub fn new(n: u32) -> Self {
        Countdown {
            remaining: n,
            polls: 0,
            ticks: Vec::new(),
        }
    }
}

impl Future for Countdown {
    type Output = (Vec<u32>, u32);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self; // Countdown is Unpin, so DerefMut is available
        this.polls += 1;
        if this.remaining == 0 {
            return Poll::Ready((std::mem::take(&mut this.ticks), this.polls));
        }
        this.ticks.push(this.remaining);
        this.remaining -= 1;
        cx.waker().wake_by_ref(); // without this, block_on parks forever
        Poll::Pending
    }
}
```

▶ Tested as `Countdown` in [src/solutions.rs](src/solutions.rs): `cargo test -p advanced-07-async --features solutions ex2`

Each `Pending` is paired with a wake, which unparks the executor thread, so `block_on` polls again; n pending polls plus the final ready one gives n + 1 polls. Inside an async block, the waker reaching `Countdown` is the one `block_on` created, forwarded through each `.await`.

</details>

### 3. Make the spawned future Send [Level 3]

This version of `record` fails with `future cannot be sent between threads safely` when its future is passed to `tokio::spawn`. Fix it without changing the mutex type. The tests spawn four tasks for `"a"`, `"b"`, `"a"`, `"a"` and check that `"a"` was counted 3 times and `"b"` once.

<!-- not checked: the starting point shown in the doc comment of record in src/exercises.rs; the same error is checked by snippets/s06_mutex_guard_across_await.rs -->
```rust
pub async fn audit(_word: &str, _count: u32) {
    tokio::task::yield_now().await;
}

// Starting point (not Send):
pub async fn record(hits: Arc<Mutex<HashMap<String, u32>>>, word: String) {
    let mut map = hits.lock().unwrap();
    let entry = map.entry(word.clone()).or_insert(0);
    *entry += 1;
    audit(&word, *entry).await;
}
```

<details>
<summary>Hint</summary>

Which value is alive across `audit(...).await`? Copy what you need out of the map inside an inner block so the guard's scope ends before the await. Remember that `drop(map)` is not enough for the `Send` check.

</details>

<details>
<summary>Show solution</summary>

```rust
pub async fn record(hits: Arc<Mutex<HashMap<String, u32>>>, word: String) {
    let count = {
        let mut map = hits.lock().unwrap();
        let entry = map.entry(word.clone()).or_insert(0);
        *entry += 1;
        *entry
    }; // the MutexGuard is gone before any await
    audit(&word, count).await;
}
```

▶ Tested as `record` in [src/solutions.rs](src/solutions.rs): `cargo test -p advanced-07-async --features solutions ex3`

The state stored at `audit(...).await` now holds only `hits`, `word` and a `u32`, all `Send`, so `record`'s future is `Send` and can be spawned. The lock is also held for less time, which is good for contention regardless.

</details>

### 4. Retry with a per-attempt timeout [Level 4]

Write `retry(attempts, per_try, f)` where `f` is an async closure taking the attempt number (starting at 1) and returning `Result<T, E>`. Each attempt is bounded by `per_try`. Return the first `Ok`, or the outcome of the last attempt as `RetryError::Failed(e)` or `RetryError::TimedOut`. The closure must be allowed to mutate captured state (count its calls). The tests cover: succeeds on attempt 3, succeeds at once, always too slow, always fails, a failure followed by a timeout, and that a timed-out attempt is really cancelled.

<details>
<summary>Hint</summary>

Use an `F: AsyncFnMut(u32) -> Result<T, E>` bound so the closure can mutate captures. `tokio::time::timeout(per_try, f(attempt)).await` gives `Result<Result<T, E>, Elapsed>`: three cases to match.

</details>

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, PartialEq)]
pub enum RetryError<E> {
    /// The last attempt did not finish within `per_try`.
    TimedOut,
    /// The last attempt returned this error.
    Failed(E),
}

/// Retries `f` up to `attempts` times, each bounded by `per_try`.
///
/// `AsyncFnMut` lets each call's future borrow the closure mutably, so the
/// closure can mutate its captures. When the timeout fires, `timeout` drops
/// the attempt's future, so a slow attempt is cancelled.
pub async fn retry<T, E, F>(attempts: u32, per_try: Duration, mut f: F) -> Result<T, RetryError<E>>
where
    F: AsyncFnMut(u32) -> Result<T, E>,
{
    let mut last = RetryError::TimedOut;
    for attempt in 1..=attempts {
        match tokio::time::timeout(per_try, f(attempt)).await {
            Ok(Ok(v)) => return Ok(v),
            Ok(Err(e)) => last = RetryError::Failed(e),
            Err(_elapsed) => last = RetryError::TimedOut, // f's future was dropped
        }
    }
    Err(last)
}
```

▶ Tested as `retry` in [src/solutions.rs](src/solutions.rs): `cargo test -p advanced-07-async --features solutions ex4`

`AsyncFnMut` lets each call's future borrow the closure mutably, which is what allows `calls += 1` inside an async closure; with `Fn() -> Fut` the future could not borrow the closure's captures. When the timeout fires, `timeout` drops the attempt's future, so a slow attempt is cancelled rather than left running.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Future:** `poll(self: Pin<&mut Self>, cx) -> Poll<Output>`. Lazy: nothing runs until polled. `Pending` means "I arranged a wake".
- **async fn:** compiles to a state machine sized by its arguments and by the locals alive across each `.await`. Recursion needs `Box::pin` (E0733).
- **Wakers:** leaf futures store `cx.waker()` and call it later; executors poll on wake. A missing wake is a silent hang.
- **Pin:** generated futures are `!Unpin`; pin with `pin!` (stack) or `Box::pin` (heap, movable box) before polling by `&mut`.
- **Concurrency:** `join!` is concurrency inside one task; `spawn` makes a new task (needs `Send + 'static`); `select!` and `timeout` cancel by dropping.
- **Send errors:** find the value "used across an await" and end its scope with a block; `drop(x)` is not enough.
- **Traits and closures:** desugar to `-> impl Future + Send` when callers spawn; box for `dyn`; use `AsyncFnMut` for stateful async callbacks.
- **Hygiene:** never block a worker; use `spawn_blocking` for blocking or CPU-heavy work.

| Tool | What it does | Watch out for |
|---|---|---|
| `fut.await` | Polls `fut`; on `Pending`, suspends the enclosing future | Sequential: the next line waits |
| `pin!(fut)` | Pins on the stack, gives `Pin<&mut F>` | Cannot outlive the scope |
| `Box::pin(fut)` | Pins on the heap; the box can move | One allocation per future |
| `join!(a, b)` | Runs futures concurrently in the current task | No parallelism; one blocking future stalls all |
| `tokio::spawn(fut)` | New task, may run on another worker | `Send + 'static`; dropping the handle detaches |
| `JoinHandle::abort()` | Cancels a spawned task | Awaiting gives `JoinError`, `is_cancelled()` |
| `select!` | First branch to finish wins | Losers are dropped; use cancel-safe branches |
| `timeout(d, fut)` | `Err(Elapsed)` if `d` passes first | The inner future is dropped |
| `spawn_local` + `LocalSet` | Runs `!Send` futures on one thread | Still `'static` |
| `spawn_blocking(f)` | Runs a closure on the blocking pool | `f: Send + 'static` |
| `AsyncFnMut` | Async callback whose future borrows the closure | Stable since 1.85 |

**Quiz:** In a `select!` loop, a branch future is created afresh on every iteration and is dropped whenever another branch wins. According to tokio's documentation, which of these is safe to use that way?

- **A.** `rx.recv()` on a `tokio::sync::mpsc::Receiver`
- **B.** `reader.read_exact(&mut buf)` from `AsyncReadExt`

<details>
<summary>Answer</summary>

**A.** `rx.recv()` on a `tokio::sync::mpsc::Receiver`

Right. `recv` is documented as cancel safe: if it loses, no message has been taken from the channel. `read_exact` is documented as not cancel safe, because bytes already read into `buf` are lost when the future is dropped.

</details>

---

Further reading: [std::future::Future](https://doc.rust-lang.org/std/future/trait.Future.html) · [std::pin](https://doc.rust-lang.org/std/pin/index.html) · [std::task::Wake](https://doc.rust-lang.org/std/task/trait.Wake.html) · [Reference: await expressions](https://doc.rust-lang.org/reference/expressions/await-expr.html) · [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/) · [Tokio tutorial](https://tokio.rs/tokio/tutorial) · [tokio on docs.rs](https://docs.rs/tokio) · [futures on docs.rs](https://docs.rs/futures)

[Back to the Advanced Rust overview](../README.md)

[Next: Macros](../08-macros/README.md)
