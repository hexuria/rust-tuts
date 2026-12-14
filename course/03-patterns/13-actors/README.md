*Rust Design Patterns · Deep dive 13 of 13*

# Actors and message passing

An actor is a thread (or an async task) that owns some state outright and changes it only by handling messages from its mailbox, one at a time. Nobody else can reach the state, so it needs no lock; messages are handled in order, so each one is atomic with respect to the others. In Rust the pattern falls out of ownership: move the state into the spawned closure, hand out clones of the channel's `Sender`, and the compiler guarantees the rest. This page builds actors with nothing but `std::sync::mpsc` and `std::thread`: the message enum, the handle that hides the channel, request/response with reply channels, shutdown and final state, bounded mailboxes, crash detection and supervision, the deadlocks actors can still produce, and pipelines. The tokio version has the same shape and is described at the end. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

This lesson assumes the channel basics from [Concurrency: message passing with channels](../../02-advanced/06-concurrency/README.md#s5) (when a receiving loop ends, `sync_channel`, ownership moving with the message). The [Command lesson](../07-command/README.md#s7) introduced the actor as "a channel of enum commands"; the [Observer lesson](../08-observer/README.md#s6) used channels to broadcast events. Here the actor is the subject.

## How to use this lesson

This directory is a Cargo package, `patterns-13-actors`, in the course workspace.

- Every runnable code block below is an example in [`examples/`](examples/). Run one with `cargo run -p patterns-13-actors --example <name>`; the name is given under each block. Where the output is deterministic, the expected stdout is recorded at the bottom of the example file and checked.
- Every block that is meant to fail to compile is in [`snippets/`](snippets/), with the error code it must produce in its first lines.
- Examples that demonstrate a hang (a deadlock, a forgotten `Sender`) run the hanging code on a helper thread and give up after a few hundred milliseconds, so every example terminates. The README shows the hanging code; the example file marks the extra lines with "Not in the README".
- Every example prints only from `main`, after a reply or a `join`, so its output does not depend on how the threads are scheduled.
- The exercises (section 9) are real code: stubs in [`src/exercises.rs`](src/exercises.rs), tests in [`tests/exercises.rs`](tests/exercises.rs), reference solutions in [`src/solutions.rs`](src/solutions.rs). Run `cargo test -p patterns-13-actors` while you work, and `cargo test -p patterns-13-actors --features solutions` to run the same tests against the reference solutions.
- `cargo xtask check course/03-patterns/13-actors` checks everything at once.

**Sections:** [1 · What an actor is](#s1) · [2 · Messages and the handle](#s2) · [3 · Ask and tell](#s3) · [4 · Lifecycle and shutdown](#s4) · [5 · Backpressure](#s5) · [6 · Failure and supervision](#s6) · [7 · Actor or Arc<Mutex>, and pitfalls](#s7) · [8 · Pipelines and async actors](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## What an actor is

Three pieces make an actor:

1. **State** that lives inside one thread and nowhere else.
2. **A mailbox**: the `Receiver` end of a channel, read in a loop.
3. **Messages**: values that arrive in the mailbox and say what to do. A message that needs an answer carries a channel to send the answer on.

```text
  producer ──┐
  producer ──┼──> [ mailbox: Receiver<Msg> ] ──> actor thread (owns the state)
  producer ──┘          FIFO queue                 handles one Msg at a time
```

Here is the smallest useful actor, a running total that four threads add to at once:

```rust
use std::sync::mpsc;
use std::thread;

enum Msg {
    Add(u64),
    Get(mpsc::Sender<u64>),
}

fn main() {
    let (tx, rx) = mpsc::channel::<Msg>();

    // The actor: a thread that owns `total` and handles one message at a time.
    let actor = thread::spawn(move || {
        let mut total = 0u64; // no Mutex: no other thread can reach it
        for msg in rx {
            match msg {
                Msg::Add(n) => total += n,
                Msg::Get(reply) => {
                    let _ = reply.send(total);
                }
            }
        }
        total // the loop ends when every Sender is gone
    });

    let producers: Vec<_> = (1..=4)
        .map(|i| {
            let tx = tx.clone();
            thread::spawn(move || {
                for _ in 0..1000 {
                    tx.send(Msg::Add(i)).unwrap();
                }
            })
        })
        .collect();
    for p in producers {
        p.join().unwrap();
    }

    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("total = {}", reply_rx.recv().unwrap());

    drop(tx); // close the mailbox
    println!("final = {}", actor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s01_counter_actor`

```text
total = 10000
final = 10000
```

Why no `Mutex`? A lock exists to stop two threads from touching the same data at the same time. Here only the actor thread ever touches `total`: the `move` closure took ownership of it, and the other threads hold nothing but `Sender`s. The channel is the only shared object, and it does its own synchronization. Four producers sending at full speed cannot race on `total`, because their messages queue up and the actor applies them one after another.

That is the whole trade: instead of every caller locking the data and working on it directly, every caller sends a request and the data's single owner does the work. The owner never starts a second message before it has finished the first, so "check the balance, then subtract" inside one handler cannot be interleaved with another withdrawal.

Ownership is what enforces it. Once the state has moved into the actor, the spawning thread cannot reach it:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let mut scores = Vec::new();
    let actor = thread::spawn(move || {
        for s in rx {
            scores.push(s);
        }
        scores.len()
    });
    scores.push(0);
    tx.send(7).unwrap();
    drop(tx);
    println!("{}", actor.join().unwrap());
}
```

▶ Must fail with E0382: [snippets/s01_state_moved_into_actor.rs](snippets/s01_state_moved_into_actor.rs)

```text
error[E0382]: borrow of moved value: `scores`
  --> src/main.rs:13:5
   |
 6 |     let mut scores = Vec::new();
   |         ---------- move occurs because `scores` has type `Vec<u32>`, which does not implement the `Copy` trait
 7 |     let actor = thread::spawn(move || {
   |                               ------- value moved into closure here
...
13 |     scores.push(0);
   |     ^^^^^^ value borrowed here after move
```

rustc suggests cloning, which would compile but give the actor its own copy: two vectors, not one shared one. If the spawning thread needs the data, it asks the actor (section 3) or gets the final state back from `join` (section 4).

**Quiz:** The actor's state is an `Rc<RefCell<Vec<String>>>`, and `Rc` is not `Send`. What happens?

```rust
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<String>();
    let actor = thread::spawn(move || {
        let log = Rc::new(RefCell::new(Vec::new())); // created on the actor thread
        let writer = Rc::clone(&log);
        for line in rx {
            writer.borrow_mut().push(line);
        }
        log.borrow().len()
    });
    tx.send("a".to_string()).unwrap();
    tx.send("b".to_string()).unwrap();
    drop(tx);
    println!("{}", actor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s01_quiz_rc_state_inside_actor`

- **A.** Prints `2`
- **B.** Compile error E0277: `Rc<RefCell<Vec<String>>>` cannot be sent between threads safely
- **C.** Compiles, then panics with a `RefCell` borrow error

<details>
<summary>Answer</summary>

**A.** Prints `2`

Right. `Send` matters only for values that cross threads. The `Rc` is created inside the closure, on the actor thread, and never leaves it; the closure itself captures only `rx`, which is `Send` because `String` is. This is a real advantage of actors: their private state can use `Rc`, `RefCell` and other single-thread types. What must be `Send` is everything that travels: the messages, and the `Receiver` moved into the thread.

</details>

<a id="s2"></a>

## Messages and the handle

Passing a raw `Sender<Msg>` around works, but it leaks the protocol: every caller has to know the message enum, build reply channels by hand, and decide what to do when `send` fails. The idiomatic shape hides all of that behind a **handle**: a small struct that wraps the `Sender`, derives `Clone`, and offers one typed method per operation. The message enum stays private to the module.

```rust
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Sender};
use std::thread;

// Private: callers never see the message type or the channel.
enum Msg {
    Record(String),
    Top(usize, Sender<Vec<(String, u32)>>),
}

#[derive(Clone)]
pub struct Tally {
    tx: Sender<Msg>,
}

impl Tally {
    pub fn spawn() -> Tally {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut counts: BTreeMap<String, u32> = BTreeMap::new();
            for msg in rx {
                match msg {
                    Msg::Record(word) => *counts.entry(word).or_default() += 1,
                    Msg::Top(n, reply) => {
                        let mut top: Vec<_> = counts.iter().map(|(w, c)| (w.clone(), *c)).collect();
                        top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                        top.truncate(n);
                        let _ = reply.send(top);
                    }
                }
            }
        });
        Tally { tx }
    }

    /// Tell: queue the word and return at once.
    pub fn record(&self, word: &str) {
        self.tx.send(Msg::Record(word.to_string())).expect("tally actor stopped");
    }

    /// Ask: send a reply channel along and wait for the answer.
    pub fn top(&self, n: usize) -> Vec<(String, u32)> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(Msg::Top(n, reply_tx)).expect("tally actor stopped");
        reply_rx.recv().expect("tally actor stopped")
    }
}

fn main() {
    let tally = Tally::spawn();
    let lines = ["the cat sat", "the dog sat", "the end"];
    let workers: Vec<_> = lines
        .iter()
        .map(|line| {
            let tally = tally.clone(); // a cheap clone of the Sender
            let line = line.to_string();
            thread::spawn(move || {
                for word in line.split_whitespace() {
                    tally.record(word);
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("{:?}", tally.top(2));
}
```

▶ Run: `cargo run -p patterns-13-actors --example s02_handle`

```text
[("the", 3), ("sat", 2)]
```

What the handle buys you:

- **A normal API.** Callers write `tally.record("cat")` and `tally.top(2)`. They never see `Msg`, `Sender` or a reply channel, so you can change the protocol without touching them.
- **Cheap sharing.** Cloning the handle clones the `Sender`: a reference count bump, not a copy of the state. Each worker thread gets its own handle by value.
- **`Send` for free.** `Sender<T>` is `Send` when `T` is, so the handle can go to any thread as long as the messages could.
- **One place for failure policy.** Here a dead actor is a bug, so the methods `expect`. Section 3 shows handles that return `Option` or `Result` instead.

The message enum is the actor's complete interface. Each variant is one operation; its fields are the arguments; a `Sender` field is where the result goes. Because the enum is a closed set, adding an operation means adding a variant, and the compiler then points at the `match` in the actor loop that has to handle it.

`thread::spawn` returns a `JoinHandle`, which `Tally::spawn` throws away here. The actor thread is detached: it stops when the last handle is dropped, or when the process exits. Section 4 keeps the `JoinHandle` to wait for the actor and get its state back.

**Quiz:** The message type is not `Clone` (it holds a boxed `FnOnce`). Does `#[derive(Clone)]` on the handle still compile, and what does this print?

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

struct Job(Box<dyn FnOnce() -> u32 + Send>); // not Clone

#[derive(Clone)]
struct Runner {
    tx: Sender<(Job, Sender<u32>)>,
}

fn main() {
    let (tx, rx) = mpsc::channel::<(Job, Sender<u32>)>();
    thread::spawn(move || {
        for (job, reply) in rx {
            let _ = reply.send((job.0)());
        }
    });
    let a = Runner { tx };
    let b = a.clone();
    let (reply_tx, reply_rx) = mpsc::channel();
    b.tx.send((Job(Box::new(|| 6 * 7)), reply_tx)).unwrap();
    println!("{}", reply_rx.recv().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s02_quiz_clone_handle_without_clone_msg`

- **A.** Compile error E0277: the trait bound `Job: Clone` is not satisfied
- **B.** Prints `42`
- **C.** Compiles, but `a.clone()` panics because the job cannot be duplicated

<details>
<summary>Answer</summary>

**B.** Prints `42`

Right. `Sender<T>` implements `Clone` for every `T`: cloning a sender creates another entry point into the same queue, it never copies messages. `derive(Clone)` adds bounds only on a struct's generic parameters, and `Runner` has none. So any message type works, including ones holding closures, reply channels or file handles.

</details>

**Quiz:** This actor's messages carry an `Rc<str>`. What happens?

```rust
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

enum Msg {
    Greet(Rc<str>),
}

fn main() {
    let (tx, rx) = mpsc::channel::<Msg>();
    let actor = thread::spawn(move || {
        for msg in rx {
            match msg {
                Msg::Greet(name) => println!("hello {name}"),
            }
        }
    });
    tx.send(Msg::Greet(Rc::from("ferris"))).unwrap();
    drop(tx);
    actor.join().unwrap();
}
```

- **A.** Prints `hello ferris`
- **B.** Compile error E0277: `Rc<str>` cannot be sent between threads safely
- **C.** Compile error E0382: `tx` is used after being moved

<details>
<summary>Answer</summary>

**B.** Compile error E0277: `Rc<str>` cannot be sent between threads safely

Right. Messages cross from the sender's thread to the actor's thread, so the message type must be `Send`. rustc reports it where the `Receiver<Msg>` is moved into `thread::spawn`, and its notes walk the chain: `Rc<str>` is inside `Msg`, which makes `Receiver<Msg>` not `Send`, which makes the closure not `Send`. Use `Arc<str>` or a plain `String`.

▶ Must fail with E0277: [snippets/s02_quiz_rc_in_message.rs](snippets/s02_quiz_rc_in_message.rs)

</details>

<a id="s3"></a>

## Ask and tell

Actor operations come in two kinds, and naming them helps:

- **Tell** (fire-and-forget): send the message and return. The caller does not wait and learns nothing about the result. `send` fails only if the actor is gone.
- **Ask** (request/response): send a message that carries a reply channel, then block on that channel until the actor answers.

The reply channel is a **one-shot**: used for exactly one value, then dropped. std has no dedicated one-shot type, so you make one from `mpsc::sync_channel(1)` (or `mpsc::channel()`). Capacity 1 means the actor's `reply.send(...)` never blocks, even if the asker is slow to call `recv`, which matters because a blocked actor blocks every other caller. Do not use `sync_channel(0)` for replies: that is a rendezvous, and the actor would stall in `send` until the asker gets around to receiving.

A generic `ask` helper captures the round trip once. It takes a closure that builds the message around the reply sender:

```rust
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;
use std::time::Duration;

enum Msg {
    Deposit(u64), // tell
    Withdraw(u64, SyncSender<Result<u64, String>>), // ask: the reply can be a Result
    Balance(SyncSender<u64>), // ask
}

#[derive(Clone)]
pub struct Account {
    tx: Sender<Msg>,
}

/// One round trip: make a one-shot reply channel, send, wait.
/// `None` means the actor is gone (it stopped or panicked).
fn ask<T>(tx: &Sender<Msg>, make: impl FnOnce(SyncSender<T>) -> Msg) -> Option<T> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1); // room for exactly one reply
    tx.send(make(reply_tx)).ok()?;
    reply_rx.recv().ok()
}

impl Account {
    pub fn spawn() -> Account {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut balance = 0u64;
            for msg in rx {
                match msg {
                    Msg::Deposit(n) => balance += n,
                    Msg::Withdraw(n, reply) => {
                        let result = if n <= balance {
                            balance -= n;
                            Ok(balance)
                        } else {
                            Err(format!("insufficient funds: have {balance}, need {n}"))
                        };
                        let _ = reply.send(result);
                    }
                    Msg::Balance(reply) => {
                        let _ = reply.send(balance);
                    }
                }
            }
        });
        Account { tx }
    }

    pub fn deposit(&self, n: u64) -> bool {
        self.tx.send(Msg::Deposit(n)).is_ok() // false only if the actor is gone
    }

    pub fn withdraw(&self, n: u64) -> Option<Result<u64, String>> {
        ask(&self.tx, |reply| Msg::Withdraw(n, reply))
    }

    pub fn balance(&self) -> Option<u64> {
        ask(&self.tx, Msg::Balance) // a tuple variant is a function
    }

    /// An ask that gives up: the caller decides how long it is willing to wait.
    pub fn balance_within(&self, limit: Duration) -> Option<u64> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.tx.send(Msg::Balance(reply_tx)).ok()?;
        reply_rx.recv_timeout(limit).ok()
    }
}

fn main() {
    let acct = Account::spawn();
    acct.deposit(100);
    println!("{:?}", acct.withdraw(30));
    println!("{:?}", acct.withdraw(500));
    println!("{:?}", acct.balance());
    println!("{:?}", acct.balance_within(Duration::from_secs(1)));
}
```

▶ Run: `cargo run -p patterns-13-actors --example s03_ask_and_tell`

```text
Some(Ok(70))
Some(Err("insufficient funds: have 70, need 500"))
Some(70)
Some(70)
```

Details worth copying:

- **The reply type is up to you.** `Withdraw` answers with a `Result<u64, String>`, so the business rule ("insufficient funds") lives in the actor, and the check and the subtraction happen in one message with no window between them.
- **Two layers of failure.** `ask` returns `Option<T>`: `None` means the actor is gone (the `send` failed, or the reply `Sender` was dropped without an answer). The inner `Result` is the actor's own answer. Keep them apart; a dead actor is not "insufficient funds".
- **`let _ = reply.send(...)` in the actor.** The asker may have stopped waiting (a timeout) and dropped its `Receiver`; that is not the actor's problem, so it ignores the error instead of panicking.
- **`ask(&self.tx, Msg::Balance)`.** A tuple variant's name is also a function from its fields to the enum, so `Msg::Balance` can be passed wherever a `FnOnce(SyncSender<u64>) -> Msg` is expected.
- **Timeouts belong to the asker.** `recv_timeout` lets a caller give up without affecting the actor. The answer may still arrive later; it goes into the dropped channel and vanishes.

Tell is faster and never blocks the caller, but gives no feedback. Ask gives a result but costs a round trip: two channel operations and two thread wake-ups, typically microseconds, against nanoseconds for an uncontended `Mutex`. Use tell for commands whose outcome the caller does not need right now (logging, metrics, "record this"), and ask when the caller's next step depends on the answer.

**Quiz:** Three tells, then an ask, all from the main thread. What does this print?

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg {
    Add(i64),
    Get(Sender<i64>),
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut n = 0;
        for msg in rx {
            match msg {
                Msg::Add(k) => n += k,
                Msg::Get(reply) => {
                    let _ = reply.send(n);
                }
            }
        }
    });
    for k in [10, 20, 30] {
        tx.send(Msg::Add(k)).unwrap(); // tell: returns before the actor has run
    }
    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("{}", reply_rx.recv().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s03_quiz_tell_then_ask_order`

- **A.** `60`, always
- **B.** Anything from `0` to `60`, depending on how far the actor got
- **C.** It deadlocks: the ask waits while the tells are still queued

<details>
<summary>Answer</summary>

**A.** `60`, always

Right. The tells returned before the actor ran them, but the channel is FIFO: the `Get` was sent after the three `Add`s, so it is handled after them. Messages from one thread always arrive in the order that thread sent them. Between *different* threads there is no such promise unless something orders them, as the `join`s did in section 1.

</details>

**Quiz:** The actor answers only one key and silently skips others. What does the asker see?

```rust
use std::sync::mpsc::{self, SyncSender};
use std::thread;

enum Msg {
    Lookup(String, SyncSender<u32>),
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for msg in rx {
            match msg {
                Msg::Lookup(key, reply) => {
                    if key == "answer" {
                        let _ = reply.send(42);
                    }
                    // other keys: no reply; `reply` is dropped here
                }
            }
        }
    });
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Lookup("question".into(), reply_tx)).unwrap();
    println!("{:?}", reply_rx.recv());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s03_quiz_forgotten_reply`

- **A.** It hangs forever in `recv`
- **B.** `Err(RecvError)`
- **C.** Compile error: `reply` is unused in one branch

<details>
<summary>Answer</summary>

**B.** `Err(RecvError)`

Right. When the match arm ends, `reply` (the only `Sender` of that one-shot channel) is dropped, and a `recv` on a channel with no senders left returns `Err(RecvError)` instead of waiting. This is why asks rarely hang on a buggy actor: any path that drops the reply sender, including a panic, wakes the asker with an error. Prefer an explicit answer such as `Option<u32>` over relying on it.

</details>

<a id="s4"></a>

## Lifecycle and shutdown

An actor has to stop at some point, and usually someone wants its final state. Three mechanisms, often combined:

1. **All senders dropped.** `for msg in rx` ends when every `Sender` is gone. This is automatic and needs no extra message, but every clone of the handle keeps the actor alive, including one forgotten in a struct or a long-lived thread.
2. **An explicit `Shutdown` message.** The loop `break`s when it sees it, regardless of how many handles exist. Messages queued behind it are never handled.
3. **`join`.** `JoinHandle<T>::join` blocks until the thread finishes and returns whatever the closure returned, so the actor can hand back its final state.

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg {
    Write(String),
    Shutdown,
}

#[derive(Clone)]
struct Journal {
    tx: Sender<Msg>,
}

impl Journal {
    fn spawn() -> (Journal, JoinHandle<Vec<String>>) {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut lines = Vec::new();
            for msg in rx {
                match msg {
                    Msg::Write(line) => lines.push(line),
                    Msg::Shutdown => break, // stop even if other handles exist
                }
            }
            lines // the final state goes back through join
        });
        (Journal { tx }, worker)
    }

    fn write(&self, line: &str) -> bool {
        self.tx.send(Msg::Write(line.to_string())).is_ok()
    }

    fn shutdown(&self) {
        let _ = self.tx.send(Msg::Shutdown);
    }
}

fn main() {
    let (journal, worker) = Journal::spawn();
    let other = journal.clone(); // a second handle keeps the mailbox open

    journal.write("boot");
    other.write("ready");
    journal.shutdown();

    let lines = worker.join().unwrap(); // returns: Shutdown ended the loop
    println!("{lines:?}");

    // The actor's Receiver is gone, so every handle now fails to send.
    println!("write after shutdown: {}", other.write("late"));
}
```

▶ Run: `cargo run -p patterns-13-actors --example s04_shutdown_message`

```text
["boot", "ready"]
write after shutdown: false
```

When the actor thread returns, its `Receiver` is dropped. From then on every `send` on any clone of the handle returns `Err(SendError(msg))`, giving the message back. A handle method that returns `bool` or `Result` lets callers notice; one that `unwrap`s turns "the actor stopped" into a panic in the caller.

A process does not wait for spawned threads: when `main` returns, a detached actor is killed in the middle of whatever it was doing. If the actor buffers work (writes to a file, batches network calls), something must send it a shutdown and `join` it before exit. An owner type with a `Drop` impl does that automatically, the [RAII pattern](../04-raii/README.md) applied to threads:

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg {
    Save(u32),
    Shutdown,
}

struct Saver {
    tx: Sender<Msg>,
    worker: Option<JoinHandle<()>>, // Option so Drop can take it out
}

impl Saver {
    fn spawn(done: Sender<String>) -> Saver {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut saved = Vec::new();
            for msg in rx {
                match msg {
                    Msg::Save(n) => saved.push(n),
                    Msg::Shutdown => break,
                }
            }
            done.send(format!("flushed {saved:?}")).unwrap();
        });
        Saver { tx, worker: Some(worker) }
    }

    fn save(&self, n: u32) {
        self.tx.send(Msg::Save(n)).unwrap();
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Shutdown); // queued after every Save
        if let Some(worker) = self.worker.take() {
            let _ = worker.join(); // wait for the flush; ignore a panic here
        }
    }
}

fn main() {
    let (done_tx, done_rx) = mpsc::channel();
    {
        let saver = Saver::spawn(done_tx);
        for n in 1..=3 {
            saver.save(n);
        }
    } // Drop: Shutdown, then join
    println!("{}", done_rx.recv().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s04_drop_flushes`

```text
flushed [1, 2, 3]
```

The `Shutdown` is queued behind every `Save`, so the actor handles all of them before it stops. The `JoinHandle` sits in an `Option` because `join` takes `self` by value and `drop` only gets `&mut self`; `take()` moves it out. The `Drop` ignores a panic from the actor (`let _ =`), because panicking inside `drop` during an unwind aborts the process.

**Quiz:** What happens when you call `run()`?

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

#[derive(Clone)]
struct Handle {
    tx: Sender<u32>,
}

fn run() -> u32 {
    let (tx, rx) = mpsc::channel::<u32>();
    let actor = thread::spawn(move || rx.iter().sum::<u32>());
    let handle = Handle { tx };
    let workers = vec![handle.clone(), handle.clone()];
    for w in &workers {
        w.tx.send(1).unwrap();
    }
    drop(handle);
    actor.join().unwrap()
}
```

▶ Run: `cargo run -p patterns-13-actors --example s04_quiz_stray_clone_blocks_join` (its `main` runs `run` on a helper thread and reports whether it returned within 500 ms)

- **A.** Returns `2`
- **B.** It blocks forever
- **C.** It panics, because `join` is called while senders exist

<details>
<summary>Answer</summary>

**B.** It blocks forever

Right. `drop(handle)` drops one `Sender`, but the two clones in `workers` are still alive until the end of `run`, which is after the `join`. The actor sums both messages and then waits for more; `run` waits for the actor. Drop `workers` too (or send an explicit `Shutdown`) before joining. The example prints `still blocked after 500 ms`.

</details>

**Quiz:** A message is sent after `Shutdown`. What does this print?

```rust
use std::sync::mpsc;
use std::thread;

enum Msg {
    Add(u32),
    Shutdown,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let actor = thread::spawn(move || {
        let mut total = 0;
        for msg in rx {
            match msg {
                Msg::Add(n) => total += n,
                Msg::Shutdown => break,
            }
        }
        total
    });
    tx.send(Msg::Add(1)).unwrap();
    tx.send(Msg::Shutdown).unwrap();
    let _ = tx.send(Msg::Add(100)); // may succeed or fail, depending on timing
    println!("{}", actor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s04_quiz_after_shutdown`

- **A.** `101`
- **B.** `1`
- **C.** `1` or `101`, depending on timing

<details>
<summary>Answer</summary>

**B.** `1`

Right. The channel is FIFO, so `Add(100)` is behind `Shutdown` in the mailbox no matter when it was sent, and the loop breaks before reaching it. What *does* depend on timing is whether the third `send` succeeds: if the actor has already exited and dropped `rx`, it returns `Err`; otherwise the message is queued and then dropped unread. Either way it is never handled, which is why the example ignores the result. A shutdown that must handle every pending message should be the "all senders dropped" kind instead.

</details>

<a id="s5"></a>

## Backpressure with bounded mailboxes

`mpsc::channel()` is unbounded: `send` never blocks and never fails while the actor lives. If producers send faster than the actor handles, the difference piles up in memory. Nothing pushes back, so the producers never find out:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (tx, rx) = mpsc::channel::<[u8; 64]>();
    let actor = thread::spawn(move || {
        let _ = gate_rx.recv(); // a slow actor: it does not start until released
        rx.iter().count()
    });

    let mut queued = 0;
    for _ in 0..100_000 {
        tx.send([0; 64]).unwrap(); // never blocks, never fails
        queued += 1;
    }
    println!("queued {queued} messages (about {} KB) without blocking", queued * 64 / 1000);

    drop(gate_tx);
    drop(tx);
    println!("actor drained {}", actor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s05_unbounded_grows`

```text
queued 100000 messages (about 6400 KB) without blocking
actor drained 100000
```

(The figure is only the payload: 100,000 messages of 64 bytes. The channel's own bookkeeping adds more.) In a server, that queue is a latency bomb and eventually an out-of-memory crash.

`mpsc::sync_channel(n)` gives the actor a mailbox that holds at most `n` messages. Producers then have two choices when it is full:

| Call | When the mailbox is full | When the actor is gone |
|---|---|---|
| `send(msg)` | blocks until there is room | `Err(SendError(msg))` |
| `try_send(msg)` | `Err(TrySendError::Full(msg))` at once | `Err(TrySendError::Disconnected(msg))` |

Blocking `send` slows producers to the actor's pace: backpressure. `try_send` lets them do something else: reject the request, drop it, retry later, or report "busy" to their own caller. Both hand the message back on failure, so nothing is lost by accident.

```rust
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

pub struct Busy(pub u32); // the job comes back to the caller

pub struct Worker {
    tx: SyncSender<u32>,
    gate: SyncSender<()>,
    thread: JoinHandle<Vec<u32>>,
}

impl Worker {
    /// A worker with a mailbox of `capacity` jobs. It waits for `start`
    /// so that this example can fill the mailbox deterministically.
    pub fn spawn(capacity: usize) -> Worker {
        let (tx, rx) = mpsc::sync_channel(capacity);
        let (gate, gate_rx) = mpsc::sync_channel(1);
        let thread = thread::spawn(move || {
            let _ = gate_rx.recv();
            rx.iter().map(|job: u32| job * 10).collect()
        });
        Worker { tx, gate, thread }
    }

    /// Never blocks: either the job is queued or it comes back as Busy.
    pub fn try_submit(&self, job: u32) -> Result<(), Busy> {
        match self.tx.try_send(job) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(job)) => Err(Busy(job)),
            Err(TrySendError::Disconnected(job)) => panic!("worker died with job {job} unsent"),
        }
    }

    /// Blocks while the mailbox is full: the caller slows to the worker's pace.
    pub fn submit(&self, job: u32) {
        self.tx.send(job).expect("worker died");
    }

    pub fn start(&self) {
        let _ = self.gate.try_send(());
    }

    pub fn finish(self) -> Vec<u32> {
        drop(self.tx);
        drop(self.gate);
        self.thread.join().unwrap()
    }
}

fn main() {
    let worker = Worker::spawn(2);
    for job in 1..=3 {
        match worker.try_submit(job) {
            Ok(()) => println!("job {job}: queued"),
            Err(Busy(job)) => println!("job {job}: mailbox full, try later"),
        }
    }
    worker.start();
    worker.submit(3); // may wait until the worker makes room
    println!("{:?}", worker.finish());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s05_bounded_mailbox`

```text
job 1: queued
job 2: queued
job 3: mailbox full, try later
[10, 20, 30]
```

The worker waits for `start` before it reads anything, which makes this example deterministic: two jobs fill the mailbox and the third bounces. In a real system the worker runs freely, and whether `try_submit` succeeds depends on load, which is the point.

Choosing the capacity is a judgment call: big enough to absorb bursts, small enough that a slow actor shows up quickly. `sync_channel(0)` is a rendezvous (every `send` waits for the actor to `recv`), which suits a hand-off but makes every tell as slow as an ask.

**Quiz:** The actor is paused and its mailbox holds 2 messages. A producer thread sends 1, 2 and 3 with blocking `send`. Which values have been sent before the actor starts?

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    let actor = thread::spawn(move || {
        let _ = gate_rx.recv(); // paused until main releases it
        rx.iter().sum::<u32>()
    });
    let producer = thread::spawn(move || {
        for n in 1..=3 {
            tx.send(n).unwrap();
        }
    });
    // ... wait a while, then:
    drop(gate_tx);
    producer.join().unwrap();
    println!("sum = {}", actor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s05_quiz_send_blocks_when_full` (it records each completed send and waits 300 ms before releasing the actor)

- **A.** `[1, 2, 3]`: `send` never blocks
- **B.** `[1, 2]`: the third `send` blocks until the actor makes room
- **C.** `[1, 2]`, and then the third `send` panics with `Full`

<details>
<summary>Answer</summary>

**B.** `[1, 2]`: the third `send` blocks until the actor makes room

Right. A bounded mailbox is full after 2 messages, so the producer's third `send` waits. Once main releases the actor, it takes a message, the `send` completes, and the sum is 6. `send` on a `SyncSender` never reports `Full`; only `try_send` does. Note the trap this hides: if the thread that would release the actor were the producer itself, the blocked `send` would never return.

</details>

<a id="s6"></a>

## Failure and supervision

A panic inside the actor unwinds its thread. Every local is dropped on the way out, including the `Receiver` and the reply `Sender` of the message being handled. Everyone involved can detect it:

| Who | What they see |
|---|---|
| the asker waiting for that reply | `recv()` returns `Err(RecvError)` |
| any later `send` | `Err(SendError(msg))`, once the thread has finished unwinding |
| whoever holds the `JoinHandle` | `join()` returns `Err(payload)`, the panic payload as `Box<dyn Any + Send>` |

```rust
use std::sync::mpsc::{self, SyncSender};
use std::thread;

enum Msg {
    Div(i32, i32, SyncSender<i32>),
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let actor = thread::spawn(move || {
        for msg in rx {
            match msg {
                Msg::Div(a, b, reply) => {
                    let _ = reply.send(a / b); // panics when b == 0
                }
            }
        }
    });

    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Div(7, 2, reply_tx)).unwrap();
    println!("7 / 2 -> {:?}", reply_rx.recv());

    // 1. The asker: the reply Sender is dropped while the thread unwinds.
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Div(1, 0, reply_tx)).unwrap();
    println!("1 / 0 -> {:?}", reply_rx.recv());

    // 2. join: Err carries the panic payload.
    match actor.join() {
        Ok(()) => println!("actor finished normally"),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown".to_string());
            println!("actor panicked: {msg}");
        }
    }

    // 3. Later senders: the Receiver died with the thread.
    let (reply_tx, _reply_rx) = mpsc::sync_channel(1);
    println!("send after the crash -> ok? {}", tx.send(Msg::Div(4, 2, reply_tx)).is_ok());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s06_detect_panic`

```text
7 / 2 -> Ok(3)
1 / 0 -> Err(RecvError)
actor panicked: attempt to divide by zero
send after the crash -> ok? false
```

The panic message itself goes to stderr through the default panic hook. The example joins before the last `send` on purpose: right after the asker sees `Err(RecvError)` the thread may still be unwinding, and a `send` at that moment could still succeed into a mailbox that is about to be dropped. After `join` returns, the `Receiver` is certainly gone. (Panic handling is covered in [Concurrency: join returns a Result](../../02-advanced/06-concurrency/README.md#s1).)

Detecting is half the job; the other half is deciding what to do. Erlang's answer, which carries over well, is a **supervisor**: a piece of code whose only job is to watch a worker and restart it with fresh state when it crashes, up to some limit. The state is rebuilt from scratch because a panic may have left it half-updated.

Two ways to supervise with std threads:

- **Keep the thread, restart the loop.** The supervisor thread owns the mailbox and runs the actor's loop inside `std::panic::catch_unwind`. After a panic it calls the loop again with fresh state. Callers keep the same `Sender`, queued messages survive, and only the message that crashed is lost.
- **Restart the thread.** The supervisor `join`s the worker, sees `Err`, and spawns a new thread. The mailbox `Receiver` died with the old thread, so the supervisor must create a new channel and route callers to it, for example by keeping the work queue itself (exercise 4 does this).

The first is shorter:

```rust
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::thread::{self, JoinHandle};

enum Msg {
    Double(i32, SyncSender<i32>),
    Handled(SyncSender<u32>),
}

const MAX_RESTARTS: u32 = 2;

/// One life of the actor. Returns when the mailbox closes; panics on bad input.
fn run(rx: &Receiver<Msg>) {
    let mut handled = 0u32; // state is rebuilt on every restart
    for msg in rx.iter() {
        match msg {
            Msg::Double(n, reply) => {
                assert!(n >= 0, "negative input {n}");
                handled += 1;
                let _ = reply.send(n * 2);
            }
            Msg::Handled(reply) => {
                let _ = reply.send(handled);
            }
        }
    }
}

fn spawn_supervised() -> (Sender<Msg>, JoinHandle<u32>) {
    let (tx, rx) = mpsc::channel();
    let supervisor = thread::spawn(move || {
        let mut restarts = 0;
        loop {
            match panic::catch_unwind(AssertUnwindSafe(|| run(&rx))) {
                Ok(()) => return restarts, // mailbox closed: done
                Err(_) if restarts < MAX_RESTARTS => restarts += 1, // restart
                Err(_) => return restarts, // give up; rx is dropped
            }
        }
    });
    (tx, supervisor)
}

fn ask<T>(tx: &Sender<Msg>, make: impl FnOnce(SyncSender<T>) -> Msg) -> Option<T> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(make(reply_tx)).ok()?;
    reply_rx.recv().ok()
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep the demo's stderr quiet
    let (tx, supervisor) = spawn_supervised();

    println!("{:?}", ask(&tx, |r| Msg::Double(3, r)));
    println!("{:?}", ask(&tx, |r| Msg::Double(4, r)));
    println!("handled: {:?}", ask(&tx, Msg::Handled));
    println!("{:?}", ask(&tx, |r| Msg::Double(-1, r))); // crash 1
    println!("handled: {:?}", ask(&tx, Msg::Handled)); // fresh state
    println!("{:?}", ask(&tx, |r| Msg::Double(5, r)));

    drop(tx);
    println!("restarts: {}", supervisor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s06_supervisor`

```text
Some(6)
Some(8)
handled: Some(2)
None
handled: Some(0)
Some(10)
restarts: 1
```

Notes:

- `catch_unwind` requires its closure to be `UnwindSafe`, a marker that warns when a panic could leave captured data observably broken. `AssertUnwindSafe` tells the compiler we have handled that: `run` builds its state fresh on each call, so nothing broken survives.
- `panic::set_hook(Box::new(|_| {}))` silences the default "thread panicked" message so the demo's output is clean. Real code keeps the hook (or logs through it).
- `catch_unwind` cannot catch anything when the program is built with `panic = "abort"`; the process just exits. Supervision across that boundary needs separate processes.
- A supervisor that restarts forever turns a deterministic bug into a busy loop. Cap the restarts, and give up loudly.

**Quiz:** The panic message is built with `format!`-style arguments. Which branch prints?

```rust
use std::thread;

fn main() {
    let n = 7;
    let actor = thread::spawn(move || {
        panic!("bad input {n}");
    });
    let payload = actor.join().unwrap_err();
    if let Some(s) = payload.downcast_ref::<&str>() {
        println!("&str: {s}");
    } else if let Some(s) = payload.downcast_ref::<String>() {
        println!("String: {s}");
    } else {
        println!("unknown payload");
    }
}
```

▶ Run: `cargo run -p patterns-13-actors --example s06_quiz_panic_payload`

- **A.** `&str: bad input 7`
- **B.** `String: bad input 7`
- **C.** `unknown payload`

<details>
<summary>Answer</summary>

**B.** `String: bad input 7`

Right. `panic!` with formatting arguments allocates the message, so the payload is a `String`. A panic with a plain literal and no arguments (`panic!("boom")`) carries a `&'static str`, and so do many std panics such as the division by zero in the previous example. Code that reports panic messages should try both types, as `s06_detect_panic` does.

</details>

**Quiz:** This supervisor gives up after 2 restarts. Main asks for seven jobs, where `-1` crashes the actor. What is printed first?

```rust
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::thread;

type Msg = (i32, SyncSender<i32>);

fn run(rx: &Receiver<Msg>) {
    for (n, reply) in rx.iter() {
        assert!(n >= 0, "negative input {n}");
        let _ = reply.send(n * 2);
    }
}

fn ask(tx: &Sender<Msg>, n: i32) -> Option<i32> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send((n, reply_tx)).ok()?;
    reply_rx.recv().ok()
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let (tx, rx) = mpsc::channel::<Msg>();
    let supervisor = thread::spawn(move || {
        let mut restarts = 0;
        while panic::catch_unwind(AssertUnwindSafe(|| run(&rx))).is_err() {
            if restarts == 2 {
                break; // give up after 2 restarts
            }
            restarts += 1;
        }
        restarts
    });

    let answers: Vec<_> = [1, -1, 2, -1, 3, -1, 4].into_iter().map(|n| ask(&tx, n)).collect();
    println!("{answers:?}");
    drop(tx);
    println!("restarts: {}", supervisor.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s06_quiz_give_up`

- **A.** `[Some(2), None, Some(4), None, Some(6), None, Some(8)]`
- **B.** `[Some(2), None, Some(4), None, Some(6), None, None]`
- **C.** `[Some(2), None, None, None, None, None, None]`

<details>
<summary>Answer</summary>

**B.** `[Some(2), None, Some(4), None, Some(6), None, None]`

Right. Each `-1` crashes one life of the actor, and the asker of that job gets `None`. The first two crashes are restarted with the same mailbox, so `2` and `3` are answered. The third crash happens with `restarts == 2`, so the supervisor breaks out of its loop and returns, dropping `rx`. The ask for `4` gets `None` either way: its `send` fails if `rx` is already gone, or it lands in the mailbox just before the drop and its reply sender is dropped with it.

</details>

<a id="s7"></a>

## Actor or `Arc<Mutex<T>>`, and the pitfalls

Here is the `Tally` of section 2 again, as shared state behind a lock:

```rust
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Default)]
pub struct Tally {
    counts: Arc<Mutex<BTreeMap<String, u32>>>,
}

impl Tally {
    pub fn record(&self, word: &str) {
        *self.counts.lock().unwrap().entry(word.to_string()).or_default() += 1;
    }

    pub fn top(&self, n: usize) -> Vec<(String, u32)> {
        let counts = self.counts.lock().unwrap();
        let mut top: Vec<_> = counts.iter().map(|(w, c)| (w.clone(), *c)).collect();
        top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        top.truncate(n);
        top
    }
}

fn main() {
    let tally = Tally::default();
    let workers: Vec<_> = ["the cat sat", "the dog sat", "the end"]
        .iter()
        .map(|line| {
            let tally = tally.clone();
            thread::spawn(move || line.split_whitespace().for_each(|w| tally.record(w)))
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("{:?}", tally.top(2));
}
```

▶ Run: `cargo run -p patterns-13-actors --example s07_mutex_version`

It is shorter, has no thread of its own, and each call costs a lock rather than a round trip. For a small piece of state with short operations, that is the right choice. ([Concurrency: shared state](../../02-advanced/06-concurrency/README.md#s4) covers `Mutex` and `RwLock` in depth.) The actor earns its extra code when the shape of the problem matches its strengths:

| Concern | `Arc<Mutex<T>>` | Actor |
|---|---|---|
| Cost per operation | a lock (nanoseconds uncontended) | a message, plus a reply for asks (microseconds) |
| Who runs the work | the caller, while holding the lock | the actor thread; callers can tell and move on |
| Long or blocking operations (I/O, a slow device) | everyone else waits on the lock | others queue; only askers wait |
| Invariants across several fields | hold the lock across the whole update | one message is one atomic update |
| Many readers | `RwLock` lets them run in parallel | all reads are serialized |
| Overload | callers pile up on the lock | bounded mailbox, `try_send`, load shedding |
| Failure | a panic poisons the lock for everyone | supervise and restart; callers get `Err` |
| Non-`Send` state (`Rc`, a C library handle) | not possible | fine, it never leaves the thread |
| Async code | `std::sync::Mutex` is fine if never held across `.await` | the same shape with tokio channels |
| Code size | small | a message enum, a loop and a handle |

A useful rule: start with a lock; switch to an actor when the work is slow, owns an external resource (a socket, a file, a device), needs to keep running on its own (timers, batching), or when lock scope keeps growing to protect multi-step invariants.

Actors do not make concurrency bugs impossible. They move them.

**Quiz:** Two threads each run `let v = cell.get(); cell.set(v + 1);` 1000 times on an actor that holds a `u64`. Each message is handled atomically. What is the final value?

```rust
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;

enum Msg {
    Get(SyncSender<u64>),
    Set(u64),
}

#[derive(Clone)]
struct Cell {
    tx: Sender<Msg>,
}

impl Cell {
    fn get(&self) -> u64 {
        let (r, rx) = mpsc::sync_channel(1);
        self.tx.send(Msg::Get(r)).unwrap();
        rx.recv().unwrap()
    }
    fn set(&self, v: u64) {
        self.tx.send(Msg::Set(v)).unwrap();
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut value = 0;
        for msg in rx {
            match msg {
                Msg::Get(reply) => {
                    let _ = reply.send(value);
                }
                Msg::Set(v) => value = v,
            }
        }
    });
    let cell = Cell { tx };
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let cell = cell.clone();
            thread::spawn(move || {
                for _ in 0..1000 {
                    let v = cell.get();
                    cell.set(v + 1);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    println!("{}", cell.get());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s07_quiz_get_then_set` (the value varies between runs, so the example prints only whether it is at most 2000)

- **A.** Always `2000`: the actor serializes everything
- **B.** At most `2000`, and it can be less: updates can be lost
- **C.** It deadlocks: two threads ask the same actor at once

<details>
<summary>Answer</summary>

**B.** At most `2000`, and it can be less: updates can be lost

Right. Each *message* is atomic, but this read-modify-write is two messages. Both threads can `Get` the same value before either `Set`s, and one increment disappears: the check-then-act race from [Concurrency: deadlocks and race conditions](../../02-advanced/06-concurrency/README.md#s8), reproduced with zero locks. The fix is to put the whole operation in one message (`Msg::Incr`, or `Withdraw` in section 3), so the actor does the read and the write together.

</details>

**Deadlock between actors.** An ask blocks the asker. If the asker is itself an actor, it stops reading its own mailbox while it waits. So if actor A asks B, and B (while handling that request) asks A, each waits for the other: a deadlock with no lock in sight. The example below builds exactly that, with a timeout on every ask so it cannot hang:

```rust
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_millis(300);

enum Msg {
    Connect(Sender<Msg>), // learn the peer's address
    Name(SyncSender<String>), // answer with your name
    Greet(SyncSender<String>), // ask the peer for a handshake, then answer
    Handshake(SyncSender<String>), // ask the peer for its name, then answer
    Shutdown,
}

/// A synchronous ask from inside a handler, with a timeout.
fn ask_name(peer: &Sender<Msg>) -> Option<String> {
    let (r, reply) = mpsc::sync_channel(1);
    peer.send(Msg::Name(r)).ok()?;
    reply.recv_timeout(PATIENCE).ok()
}

fn ask_handshake(peer: &Sender<Msg>) -> Option<String> {
    let (r, reply) = mpsc::sync_channel(1);
    peer.send(Msg::Handshake(r)).ok()?;
    reply.recv_timeout(PATIENCE).ok()
}

fn spawn(name: &'static str) -> (Sender<Msg>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut peer: Option<Sender<Msg>> = None;
        for msg in rx {
            match msg {
                Msg::Connect(p) => peer = Some(p),
                Msg::Name(reply) => {
                    let _ = reply.send(name.to_string());
                }
                // While a handler waits, this actor is not reading its mailbox.
                Msg::Greet(reply) => {
                    let answer = match peer.as_ref().and_then(ask_handshake) {
                        Some(text) => format!("{name} got: {text}"),
                        None => format!("{name}: no answer from peer within 300 ms"),
                    };
                    let _ = reply.send(answer);
                }
                Msg::Handshake(reply) => {
                    let answer = match peer.as_ref().and_then(ask_name) {
                        Some(peer_name) => format!("{name} meets {peer_name}"),
                        None => format!("{name}: no answer from peer within 300 ms"),
                    };
                    let _ = reply.send(answer);
                }
                Msg::Shutdown => break,
            }
        }
    });
    (tx, handle)
}

fn main() {
    let (a, ja) = spawn("A");
    let (b, jb) = spawn("B");
    a.send(Msg::Connect(b.clone())).unwrap(); // A holds B's Sender...
    b.send(Msg::Connect(a.clone())).unwrap(); // ...and B holds A's: a cycle

    // A plain ask from outside works.
    let (r, rx) = mpsc::sync_channel(1);
    a.send(Msg::Name(r)).unwrap();
    println!("asked A directly: {}", rx.recv().unwrap());

    // A asks B, and B (inside that handler) asks A, but A is busy waiting for B.
    let (r, rx) = mpsc::sync_channel(1);
    a.send(Msg::Greet(r)).unwrap();
    println!("{}", rx.recv().unwrap());

    // Dropping our Senders would not end the actors: each holds the other's.
    a.send(Msg::Shutdown).unwrap();
    b.send(Msg::Shutdown).unwrap();
    ja.join().unwrap();
    jb.join().unwrap();
    println!("both stopped");
}
```

▶ Run: `cargo run -p patterns-13-actors --example s07_mutual_ask_deadlock`

```text
asked A directly: A
A: no answer from peer within 300 ms
both stopped
```

A gives up after 300 ms because B's question to A sits in A's mailbox while A is blocked waiting for B. Without the timeout both threads would wait forever. The example also shows a second trap: A holds a `Sender` to B and B holds one to A, so dropping every outside handle would not end either loop. Actors that know each other need an explicit `Shutdown`.

Timeouts only turn a hang into an error. The real fixes:

- **Never block inside a handler.** Send the request as a tell that includes your own address, remember who is waiting, and finish when the answer arrives as an ordinary message.
- **Ask only in one direction.** Arrange actors in a hierarchy (a parent may ask its children, children only tell their parent), and cycles of waiting cannot form.
- **Merge them.** Two actors that constantly need each other's state are often one actor.

The first fix, applied to the same pair:

```rust
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread::{self, JoinHandle};

enum Msg {
    Connect(Sender<Msg>),
    Greet(SyncSender<String>), // from outside
    WhoAreYou { reply_to: Sender<Msg> }, // peer to peer: a tell, not an ask
    IAm(&'static str), // the answer, as an ordinary message
    Shutdown,
}

fn spawn(name: &'static str) -> (Sender<Msg>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let me = tx.clone(); // our own address, to hand out as reply_to
    let handle = thread::spawn(move || {
        let mut peer: Option<Sender<Msg>> = None;
        let mut pending: Vec<SyncSender<String>> = Vec::new();
        for msg in rx {
            match msg {
                Msg::Connect(p) => peer = Some(p),
                Msg::Greet(reply) => {
                    pending.push(reply); // answer later
                    if let Some(p) = &peer {
                        let _ = p.send(Msg::WhoAreYou { reply_to: me.clone() });
                    }
                }
                Msg::WhoAreYou { reply_to } => {
                    let _ = reply_to.send(Msg::IAm(name));
                }
                Msg::IAm(peer_name) => {
                    for reply in pending.drain(..) {
                        let _ = reply.send(format!("{name} meets {peer_name}"));
                    }
                }
                Msg::Shutdown => break,
            }
        }
    });
    (tx, handle)
}

fn main() {
    let (a, ja) = spawn("A");
    let (b, jb) = spawn("B");
    a.send(Msg::Connect(b.clone())).unwrap();
    b.send(Msg::Connect(a.clone())).unwrap();

    let (r, rx) = mpsc::sync_channel(1);
    a.send(Msg::Greet(r)).unwrap();
    println!("{}", rx.recv().unwrap());
    let (r, rx) = mpsc::sync_channel(1);
    b.send(Msg::Greet(r)).unwrap();
    println!("{}", rx.recv().unwrap());

    a.send(Msg::Shutdown).unwrap();
    b.send(Msg::Shutdown).unwrap();
    ja.join().unwrap();
    jb.join().unwrap();
}
```

▶ Run: `cargo run -p patterns-13-actors --example s07_reply_as_message`

```text
A meets B
B meets A
```

`pending` is the actor's own record of who is waiting. The handler for `Greet` returns immediately, so each actor keeps reading its mailbox and can answer the other's `WhoAreYou`. Each actor also keeps a clone of its own `Sender` (`me`), which is one more reason its loop never ends on its own: shutdown has to be explicit.

**Quiz:** An actor handles `Double` by calling its own handle's `get()`. What happens?

```rust
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread;

enum Msg {
    Get(SyncSender<u32>),
    Double(SyncSender<u32>),
}

#[derive(Clone)]
struct Handle {
    tx: Sender<Msg>,
}

impl Handle {
    fn get(&self) -> u32 {
        let (r, rx) = mpsc::sync_channel(1);
        self.tx.send(Msg::Get(r)).unwrap();
        rx.recv().unwrap()
    }
}

fn spawn() -> Handle {
    let (tx, rx) = mpsc::channel();
    let me = Handle { tx: tx.clone() };
    thread::spawn(move || {
        let value = 21;
        for msg in rx {
            match msg {
                Msg::Get(reply) => {
                    let _ = reply.send(value);
                }
                Msg::Double(reply) => {
                    let _ = reply.send(me.get() * 2); // ask ourselves
                }
            }
        }
    });
    Handle { tx }
}

fn main() {
    let h = spawn();
    let (r, rx) = mpsc::sync_channel(1);
    h.tx.send(Msg::Double(r)).unwrap();
    println!("{}", rx.recv().unwrap());
}
```

▶ Run: `cargo run -p patterns-13-actors --example s07_quiz_actor_asks_itself` (it waits at most 500 ms for the reply)

- **A.** Prints `42`
- **B.** It hangs: the actor waits for a reply that only it could send
- **C.** It panics: an actor cannot send to its own mailbox

<details>
<summary>Answer</summary>

**B.** It hangs: the actor waits for a reply that only it could send

Right. Sending to your own mailbox is allowed, so the `Get` is queued. But the actor is still inside the `Double` handler, blocked in `rx.recv()`, so it never returns to the loop to handle the `Get`. This is the two-actor deadlock with one actor. Inside a handler, use the state directly (`value * 2`); never ask yourself.

</details>

**Unbounded mailboxes, revisited.** The other classic actor failure is quieter: an actor that is slightly slower than its producers, with an unbounded mailbox (section 5). Nothing fails; latency grows with the queue until memory runs out. If you cannot measure the queue, bound it.

<a id="s8"></a>

## Pipelines and async actors

Actors compose. A **pipeline** is a chain of actors, each owning one stage of the work and forwarding its output to the next one's mailbox. Every stage runs on its own thread, so all stages work at once on different items, and bounded channels between them keep a fast stage from flooding a slow one.

```rust
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

/// One pipeline stage: an actor that owns its input, transforms each item,
/// and forwards results through a bounded channel (capacity 4: backpressure).
fn stage<I, O, F>(input: Receiver<I>, mut f: F) -> (Receiver<O>, JoinHandle<()>)
where
    I: Send + 'static,
    O: Send + 'static,
    F: FnMut(I) -> Option<O> + Send + 'static,
{
    let (tx, rx) = mpsc::sync_channel(4);
    let handle = thread::spawn(move || {
        for item in input {
            if let Some(out) = f(item) {
                if tx.send(out).is_err() {
                    break; // downstream is gone: stop early
                }
            }
        }
        // `tx` drops here, which ends the next stage's loop
    });
    (rx, handle)
}

fn main() {
    let (source, input) = mpsc::sync_channel::<String>(4);

    let (numbers, h1) = stage(input, |s: String| s.trim().parse::<i64>().ok());
    let (squares, h2) = stage(numbers, |n: i64| Some(n * n));
    let mut seen = 0;
    let (labels, h3) = stage(squares, move |sq: i64| {
        seen += 1; // each stage may keep private state
        Some(format!("#{seen}: {sq}"))
    });

    let feeder = thread::spawn(move || {
        for line in ["3", " 4", "oops", "5", "-6"] {
            source.send(line.to_string()).unwrap();
        }
        // `source` drops here: shutdown cascades down the pipeline
    });

    let out: Vec<String> = labels.iter().collect();
    println!("{out:?}");
    for h in [feeder, h1, h2, h3] {
        h.join().unwrap();
    }
}
```

▶ Run: `cargo run -p patterns-13-actors --example s08_pipeline`

```text
["#1: 9", "#2: 16", "#3: 25", "#4: 36"]
```

The helper `stage` is the actor pattern in generic form: it takes ownership of an input `Receiver`, a closure (the stage's behavior and private state, like `seen`), and returns the output `Receiver` for the next stage. Shutdown needs no message at all: when the feeder finishes, its `Sender` drops, the first stage's loop ends and drops *its* `Sender`, and the end-of-input cascades down the chain. Each stage is a single thread reading a FIFO channel, so the output order matches the input order.

Errors cascade the other way. If a downstream stage stops early, its `Receiver` drops, and the upstream `send` returns `Err`, which `stage` treats as the signal to stop.

**Quiz:** The consumer takes two items and drops its `Receiver`, while the producer loops over `0..` forever. What happens?

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::sync_channel::<u32>(1);
    let producer = thread::spawn(move || {
        let mut sent = 0;
        for n in 0.. {
            if tx.send(n).is_err() {
                break;
            }
            sent += 1;
        }
        sent
    });
    let firsts: Vec<u32> = rx.iter().take(2).collect();
    drop(rx);
    let sent = producer.join().unwrap();
    println!("{firsts:?}, producer stopped after at least 2 sends: {}", sent >= 2);
}
```

▶ Run: `cargo run -p patterns-13-actors --example s08_quiz_pipeline_stops_early`

- **A.** The program hangs: the producer's loop never ends
- **B.** The producer's next `send` returns `Err` once the `Receiver` is gone, so it stops and `join` returns
- **C.** The producer panics, because it sends to a closed channel

<details>
<summary>Answer</summary>

**B.** The producer's next `send` returns `Err` once the `Receiver` is gone, so it stops and `join` returns

Right. Sending on a channel whose `Receiver` has been dropped is not a panic; it returns `Err(SendError(value))`. The producer checks it and breaks. It completed 2 or 3 sends depending on timing (the two values taken, plus possibly one left in the buffer of capacity 1), which is why the example prints only that it sent at least 2. Had it used `send(n).unwrap()`, it would have panicked instead.

</details>

### The same shape with tokio

In async code an actor is a spawned task instead of a thread, and the channels come from `tokio::sync`: `mpsc` for the mailbox (`mpsc::channel(n)` is bounded and its `send` is `async`, waiting for room; `unbounded_channel` also exists) and `oneshot` for replies. The structure is unchanged: a private message enum, a loop that owns the state, a cloneable handle with typed methods. See [Async: join, spawn and select](../../02-advanced/07-async/README.md#s5) and [Async: Send and 'static](../../02-advanced/07-async/README.md#s6) for what `tokio::spawn` requires.

<!-- not checked: needs the tokio crate; this lesson uses only std -->
```rust
use tokio::sync::{mpsc, oneshot};

enum Msg {
    Incr,
    Get(oneshot::Sender<u64>),
}

#[derive(Clone)]
pub struct Counter {
    tx: mpsc::Sender<Msg>,
}

impl Counter {
    pub fn spawn() -> Counter {
        let (tx, mut rx) = mpsc::channel(32); // bounded mailbox
        tokio::spawn(async move {
            let mut n = 0u64;
            while let Some(msg) = rx.recv().await { // None once every Sender is dropped
                match msg {
                    Msg::Incr => n += 1,
                    Msg::Get(reply) => {
                        let _ = reply.send(n);
                    }
                }
            }
        });
        Counter { tx }
    }

    pub async fn incr(&self) {
        let _ = self.tx.send(Msg::Incr).await; // waits while the mailbox is full
    }

    pub async fn get(&self) -> Option<u64> {
        let (reply, answer) = oneshot::channel();
        self.tx.send(Msg::Get(reply)).await.ok()?;
        answer.await.ok()
    }
}
```

Differences from the std version:

- An actor is a task, not an OS thread, so thousands of them are cheap; an idle one costs only its stored state.
- Never block inside the actor's loop (no `std::thread::sleep`, no blocking I/O): it would stall the runtime's worker thread and every other task scheduled on it. Use `spawn_blocking` for blocking work ([Async: blocking and runtime hygiene](../../02-advanced/07-async/README.md#s8)).
- `try_send` exists for load shedding, and `tokio::time::timeout` wraps an ask with a deadline.
- A panicking task is caught by the runtime: its `JoinHandle` resolves to `Err(JoinError)` and the other tasks keep running. The supervision ideas of section 6 carry over directly.
- Crates such as [actix](https://docs.rs/actix/latest/actix/) and [ractor](https://docs.rs/ractor/latest/ractor/) package this pattern with supervision trees, but the hand-written version above is enough for most programs.

<a id="s9"></a>

## Exercises

The exercises are real code. Each one is a module in [`src/exercises.rs`](src/exercises.rs) with `todo!()` bodies; [`tests/exercises.rs`](tests/exercises.rs) holds the tests.

- Work in `src/exercises.rs` and check with `cargo test -p patterns-13-actors` (all exercise tests fail until you fill in the stubs).
- Reference solutions are in [`src/solutions.rs`](src/solutions.rs): `cargo test -p patterns-13-actors --features solutions` runs the same tests against them.

### 1. A counter actor with a handle [Level 1]

Write `Counter::spawn()`, which starts an actor thread owning a `u64` count, and give the cloneable `Counter` handle three methods: `incr()` and `add(n)` are tells, and `get()` is an ask that returns the current count. Clones of one handle share one actor, so four threads incrementing through clones must add up. A dead actor is a bug here, so the methods may panic.

Work in module `ex1_counter` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

The stub already suggests `enum Msg { Incr, Add(u64), Get(Sender<u64>) }`. `spawn` creates the channel, moves the `Receiver` into `thread::spawn`, and returns `Counter { tx }`. `get` makes a reply channel, sends `Msg::Get(reply_tx)`, and blocks on `reply_rx.recv()`.

</details>

<details>
<summary>Show solution</summary>

This is module `ex1_counter` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex1_counter` in src/solutions.rs, which `cargo test -p patterns-13-actors --features solutions` checks -->
```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg {
    Incr,
    Add(u64),
    Get(Sender<u64>),
}

#[derive(Clone)]
pub struct Counter {
    tx: Sender<Msg>,
}

impl Counter {
    pub fn spawn() -> Counter {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut count = 0u64;
            for msg in rx {
                match msg {
                    Msg::Incr => count += 1,
                    Msg::Add(n) => count += n,
                    Msg::Get(reply) => {
                        let _ = reply.send(count);
                    }
                }
            }
        });
        Counter { tx }
    }

    pub fn incr(&self) {
        self.tx.send(Msg::Incr).expect("counter actor stopped");
    }

    pub fn add(&self, n: u64) {
        self.tx.send(Msg::Add(n)).expect("counter actor stopped");
    }

    pub fn get(&self) -> u64 {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(Msg::Get(reply_tx))
            .expect("counter actor stopped");
        reply_rx.recv().expect("counter actor stopped")
    }
}
```

The test `tells_then_ask` relies on FIFO order from one thread: the `get` is queued behind the tells, so it sees all of them.

</details>

### 2. A key-value store actor with shutdown [Level 2]

Write `spawn()`, returning a cloneable `KvHandle` and the actor's `JoinHandle<HashMap<String, String>>`. `set(key, value)` is a tell; `get(key)` and `remove(key)` are asks (`remove` returns the old value). `shutdown()` stops the actor even while other handles exist, and joining the thread then returns the final map. After the actor has stopped, every method returns `Err(Gone)`.

Work in module `ex2_kv` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

`Shutdown` makes the loop `break`, and the closure returns the map after the loop. Map both failure points of an ask (the `send` and the `recv`) to `Gone` with `map_err(|_| Gone)`. A private helper `ask(&self, make: impl FnOnce(SyncSender<Option<String>>) -> Msg)` serves both `get` and `remove`.

</details>

<details>
<summary>Show solution</summary>

This is module `ex2_kv` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex2_kv` in src/solutions.rs, which `cargo test -p patterns-13-actors --features solutions` checks -->
```rust
use std::collections::HashMap;
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread::{self, JoinHandle};

/// The actor has stopped; the request was not handled.
#[derive(Debug, PartialEq)]
pub struct Gone;

enum Msg {
    Set(String, String),
    Get(String, SyncSender<Option<String>>),
    Remove(String, SyncSender<Option<String>>),
    Shutdown,
}

#[derive(Clone)]
pub struct KvHandle {
    tx: Sender<Msg>,
}

pub fn spawn() -> (KvHandle, JoinHandle<HashMap<String, String>>) {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let mut map = HashMap::new();
        for msg in rx {
            match msg {
                Msg::Set(k, v) => {
                    map.insert(k, v);
                }
                Msg::Get(k, reply) => {
                    let _ = reply.send(map.get(&k).cloned());
                }
                Msg::Remove(k, reply) => {
                    let _ = reply.send(map.remove(&k));
                }
                Msg::Shutdown => break,
            }
        }
        map
    });
    (KvHandle { tx }, worker)
}

impl KvHandle {
    fn ask(
        &self,
        make: impl FnOnce(SyncSender<Option<String>>) -> Msg,
    ) -> Result<Option<String>, Gone> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.tx.send(make(reply_tx)).map_err(|_| Gone)?;
        reply_rx.recv().map_err(|_| Gone)
    }

    pub fn set(&self, key: &str, value: &str) -> Result<(), Gone> {
        self.tx
            .send(Msg::Set(key.to_string(), value.to_string()))
            .map_err(|_| Gone)
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, Gone> {
        self.ask(|reply| Msg::Get(key.to_string(), reply))
    }

    pub fn remove(&self, key: &str) -> Result<Option<String>, Gone> {
        self.ask(|reply| Msg::Remove(key.to_string(), reply))
    }

    pub fn shutdown(&self) -> Result<(), Gone> {
        self.tx.send(Msg::Shutdown).map_err(|_| Gone)
    }
}
```

The test `every_method_reports_gone_after_shutdown` joins before calling the methods, so the actor's `Receiver` is certainly dropped and every `send` fails. Without the `join`, a `set` right after `shutdown` could still succeed into the mailbox and be dropped unread.

</details>

### 3. A bounded work queue that reports when full [Level 3]

Write `WorkQueue::paused(capacity)`, which starts a worker with a `sync_channel(capacity)` mailbox; the worker waits until `start()` is called, or until the queue is finished, before it reads anything. `submit(job)` never blocks: it returns a `Ticket` (a one-shot reply for that job) or `Err(Full(job))` when the mailbox is full. The worker answers each job with its square, and `Ticket::wait()` returns it (`None` if the worker died). `finish()` closes the mailbox, lets the worker drain what is queued, and returns how many jobs it processed.

Work in module `ex3_queue` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Each mailbox item is `(job, SyncSender<u64>)`: the job and its reply sender. In `submit`, make the one-shot first, then `try_send` the pair; on `TrySendError::Full((job, _))` give the job back. For the gate, the worker calls `gate_rx.recv()` once and ignores the result: it returns on `start`'s message or when `finish` drops the gate `Sender`. `finish` drops both senders and joins.

</details>

<details>
<summary>Show solution</summary>

This is module `ex3_queue` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex3_queue` in src/solutions.rs, which `cargo test -p patterns-13-actors --features solutions` checks -->
```rust
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

/// The mailbox was full; the job comes back.
#[derive(Debug, PartialEq)]
pub struct Full(pub u64);

/// The one-shot reply for one submitted job.
pub struct Ticket {
    rx: Receiver<u64>,
}

impl Ticket {
    /// Waits for the job's result (its square). `None` if the worker died.
    pub fn wait(self) -> Option<u64> {
        self.rx.recv().ok()
    }
}

pub struct WorkQueue {
    tx: SyncSender<(u64, SyncSender<u64>)>,
    gate: Sender<()>,
    worker: JoinHandle<usize>,
}

impl WorkQueue {
    pub fn paused(capacity: usize) -> WorkQueue {
        let (tx, rx) = mpsc::sync_channel::<(u64, SyncSender<u64>)>(capacity);
        let (gate, gate_rx) = mpsc::channel::<()>();
        let worker = thread::spawn(move || {
            let _ = gate_rx.recv(); // wait for start (or for the queue to be finished)
            let mut done = 0;
            for (job, reply) in rx {
                let _ = reply.send(job * job);
                done += 1;
            }
            done
        });
        WorkQueue { tx, gate, worker }
    }

    pub fn submit(&self, job: u64) -> Result<Ticket, Full> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        match self.tx.try_send((job, reply_tx)) {
            Ok(()) => Ok(Ticket { rx: reply_rx }),
            Err(TrySendError::Full((job, _))) => Err(Full(job)),
            Err(TrySendError::Disconnected((job, _))) => {
                panic!("worker died before job {job}")
            }
        }
    }

    pub fn start(&self) {
        let _ = self.gate.send(());
    }

    pub fn finish(self) -> usize {
        drop(self.gate);
        drop(self.tx);
        self.worker.join().expect("worker panicked")
    }
}
```

Why the tests can check `Full` reliably: the worker is paused, so nothing leaves the mailbox until `start`. And after `t1.wait()` and `t2.wait()` return, both jobs have left the mailbox (the worker takes a job before it replies), so a third `submit` is guaranteed to fit.

</details>

### 4. A supervisor that restarts a crashing worker [Level 4]

The given `worker(jobs, results)` doubles each job and panics on a negative one. Write `supervise(jobs, max_restarts) -> Report`: run `worker` on its own thread over the jobs; when it crashes, record the job that crashed it in `skipped` and, if restarts are left, start a fresh worker on the jobs after the bad one. After `max_restarts` restarts, the next crash ends the run with `gave_up = true` (remaining jobs are not run). `results` holds the successful results in job order.

Work in module `ex4_supervisor` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Keep the pending jobs in a `VecDeque`. For each life of the worker: make fresh job and result channels, send every pending job and drop the job `Sender`, spawn, and `join`. After `join`, every result the worker sent is in the result channel; drain it with `try_iter()`, popping one job off the front per result. If `join` returned `Err`, the job now at the front is the one that crashed it.

</details>

<details>
<summary>Show solution</summary>

This is module `ex4_supervisor` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex4_supervisor` in src/solutions.rs, which `cargo test -p patterns-13-actors --features solutions` checks -->
```rust
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug, PartialEq)]
pub struct Report {
    /// Results of the jobs that succeeded, in job order.
    pub results: Vec<i64>,
    /// How many times a crashed worker was replaced.
    pub restarts: usize,
    /// True if the last crash happened with no restarts left.
    pub gave_up: bool,
    /// The jobs that crashed a worker, in order.
    pub skipped: Vec<i64>,
}

/// The worker (given): doubles each job and sends the result back.
/// It panics on a negative job.
pub fn worker(jobs: Receiver<i64>, results: Sender<i64>) {
    for job in jobs {
        assert!(job >= 0, "negative job {job}");
        results.send(job * 2).unwrap();
    }
}

pub fn supervise(jobs: Vec<i64>, max_restarts: usize) -> Report {
    let mut queue: VecDeque<i64> = jobs.into();
    let mut report = Report {
        results: Vec::new(),
        restarts: 0,
        gave_up: false,
        skipped: Vec::new(),
    };
    loop {
        let (job_tx, job_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        for &job in &queue {
            job_tx.send(job).unwrap();
        }
        drop(job_tx); // the worker stops when the jobs run out
        let outcome = thread::spawn(move || worker(job_rx, result_tx)).join();

        // Every result sent before the crash is already in the channel.
        for result in result_rx.try_iter() {
            report.results.push(result);
            queue.pop_front();
        }
        match outcome {
            Ok(()) => return report,
            Err(_) => {
                let poison = queue.pop_front().expect("a crash means a job was taken");
                report.skipped.push(poison);
                if report.restarts == max_restarts {
                    report.gave_up = true;
                    return report;
                }
                report.restarts += 1;
            }
        }
    }
}
```

This is the "restart the thread" style of section 6: the mailbox dies with each worker, so the supervisor keeps the work itself and builds a new channel for every life. Counting results to find the crashing job works because one worker handles jobs strictly in order.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Actor:** a thread that exclusively owns its state and handles messages from a `Receiver` one at a time. No lock, because nobody else can reach the state; each message is atomic. Private state may be non-`Send` (`Rc`, `RefCell`); messages must be `Send`.
- **Message enum:** one variant per operation; fields are arguments; a `Sender` field is where an answer goes. Keep it private.
- **Handle:** `#[derive(Clone)] struct Handle { tx: Sender<Msg> }` with typed methods. `Sender<T>: Clone` for any `T`.
- **Tell:** `send` and return. **Ask:** put a one-shot reply channel (`sync_channel(1)`) in the message, then `recv` (or `recv_timeout`). In the actor, `let _ = reply.send(..)`.
- **Ordering:** FIFO per sender. Between threads, only what happens-before ordering guarantees.
- **Shutdown:** the loop ends when all `Sender`s drop (every clone counts), or on an explicit `Shutdown` message (later messages are never handled). `join` returns the final state. An owner type can send `Shutdown` and `join` in `Drop`.
- **Backpressure:** `channel()` is unbounded and never pushes back. `sync_channel(n)`: `send` blocks when full, `try_send` returns `Full(msg)`. Both return the message on failure.
- **Failure:** a panicking actor drops its reply senders (`recv` gets `Err`), its `Receiver` (`send` gets `Err` after unwinding), and `join` returns `Err(payload)`; payloads are `&'static str` or `String`.
- **Supervision:** `catch_unwind(AssertUnwindSafe(..))` around the loop keeps the mailbox; restarting the thread needs a new channel. Fresh state each life; cap the restarts.
- **Pitfalls:** read-modify-write as two messages loses updates; A asks B while B asks A deadlocks (so does asking yourself); actors holding each other's `Sender`s never stop by dropping; unbounded mailboxes hide overload.
- **Pipelines:** chain stages with bounded channels; dropping the input cascades shutdown downstream, a dropped `Receiver` stops upstream.
- **tokio:** `tokio::sync::mpsc` (bounded, `send().await`) plus `oneshot` for replies, `tokio::spawn` for the loop; never block inside it.

| Situation | Reach for | Why |
|---|---|---|
| Small shared state, short operations | `Arc<Mutex<T>>` | less code, no thread, cheapest per call |
| Slow or blocking work on shared state, an owned resource | actor | callers queue instead of holding a lock |
| Caller needs the result | ask with a `sync_channel(1)` reply | one-shot; the actor never blocks on the reply |
| Caller does not need the result | tell | no round trip |
| Must not overload the actor | `sync_channel(n)` + `try_send` | bounded memory, explicit "busy" |
| Need the final state at the end | `Shutdown` message + `join` | the closure returns the state |
| Work must not be lost at exit | owner type whose `Drop` sends `Shutdown` and joins | the process does not wait for threads |
| Actor may panic on bad input | supervisor with capped restarts | fresh state, callers see `None`/`Err` |
| Two actors need each other | tell with a reply address, or a one-way hierarchy | synchronous mutual asks deadlock |
| Staged processing | pipeline of actors over bounded channels | stages run in parallel, shutdown cascades |

**Quiz:** A service keeps a connection to a slow database and receives requests from many threads. Some requests need the query result, others only log an event. Which design fits best?

- **A.** `Arc<Mutex<Connection>>`, each caller locks it and runs its query
- **B.** An actor that owns the connection, with a bounded mailbox; queries are asks with a one-shot reply, log events are tells, and the handle returns `Err` when the mailbox is full or the actor is gone
- **C.** One actor per request, each opening its own connection

<details>
<summary>Answer</summary>

**B.** An actor that owns the connection, with a bounded mailbox; queries are asks with a one-shot reply, log events are tells, and the handle returns `Err` when the mailbox is full or the actor is gone

Right. The connection is a resource with slow operations, which is where actors beat locks: with A, every caller blocks on the mutex for the whole duration of someone else's query. The actor lets log events return immediately, gives queries a result, and the bounded mailbox turns overload into an explicit error instead of a growing queue. C defeats the purpose of sharing one connection.

</details>

---

Further reading: [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html) · [mpsc::sync_channel](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html) · [SyncSender::try_send](https://doc.rust-lang.org/std/sync/mpsc/struct.SyncSender.html#method.try_send) · [Receiver::recv_timeout](https://doc.rust-lang.org/std/sync/mpsc/struct.Receiver.html#method.recv_timeout) · [JoinHandle::join](https://doc.rust-lang.org/std/thread/struct.JoinHandle.html#method.join) · [std::panic::catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html) · [The Book: message passing between threads](https://doc.rust-lang.org/book/ch16-02-message-passing.html) · [tokio::sync::mpsc](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html) · [tokio::sync::oneshot](https://docs.rs/tokio/latest/tokio/sync/oneshot/index.html)

[Back to the Rust Design Patterns overview](../README.md)

[Back to Advanced Rust](../../02-advanced/README.md)
