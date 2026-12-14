# Primer: Actors and message passing

*This primer gives you a picture of an actor (a thread that owns its state and talks only through messages), why the pattern fits Rust so well, and the std details the exercises rely on. The lesson follows.*

## The big picture

Two threads that need the same data have two broad options. They can **share** it: put it behind a lock, and each thread takes the lock, works on the data directly, and releases it. Or they can **communicate**: give the data to one thread, and have everyone else send that thread requests. The second option is the actor model.

An actor is three things: some state, a mailbox (the receiving end of a channel), and a loop that takes one message at a time and applies it to the state. Because only the actor's own thread ever touches the state, there is nothing to lock. Because messages are handled one at a time, each message is an atomic operation on the state. Callers never see the state itself; they hold a **handle**, a cheap clonable wrapper around the channel's sending end, with one method per operation.

The lesson builds every piece of this with `std::thread` and `std::sync::mpsc`, then covers shutdown, backpressure, crash recovery and the bugs actors still allow. This primer adds the mental model and the std details that the exercises take for granted.

## Mental model

```text
 thread A: handle.clone() --\
 thread B: handle.clone() ---+--> [ mailbox: msg msg msg ] --> actor thread
 thread C: handle --------- /        (FIFO per sender)          owns the state
                                                                 loop { take one,
                                                                        handle it }
```

Every handle is a `Sender`. The mailbox is a queue inside the channel. The actor thread owns the `Receiver` and the state, both moved into it by a `move` closure.

There are two kinds of operation. A **tell** drops a message in the mailbox and returns at once. An **ask** also sends a message, but the message carries a fresh reply channel, and the caller then blocks on that reply channel:

```text
caller                               actor
  | (reply_tx, reply_rx) = channel     |
  |--- Msg::Get(reply_tx) ------------>|  handles earlier messages first
  |                                    |  reply_tx.send(count)
  |<-------------- count --------------|  reply_tx dropped
  | reply_rx.recv() returns            |
```

Two lifetimes govern everything else. A channel stays open while at least one `Sender` exists; when the last one is dropped, the actor's `for msg in rx` loop ends. And when the actor thread ends, its `Receiver` is dropped, so every later `send` returns an error. Most of the lesson's shutdown and failure rules are consequences of these two facts.

## Why Rust does it this way

The actor model comes from Erlang (and its JVM cousin Akka), where every process has a mailbox and supervisors restart crashed processes. Go popularised the related idea "share memory by communicating" with goroutines and channels. Rust supports the same style without a runtime, and adds compile-time checks the others lack:

- **Ownership makes isolation a fact.** Once the state is moved into the actor's closure, no other thread can name it. In Go, nothing stops two goroutines from also sharing a map on the side.
- **`Send` checks what crosses threads.** A message type holding an `Rc` fails to compile when its `Receiver` is moved into `thread::spawn`. State that never leaves the actor may still use `Rc` or `RefCell`.
- **Channels close themselves.** In Go you close a channel explicitly, and sending on a closed channel panics. In Rust, dropping the last `Sender` disconnects the channel, and sending to a dropped `Receiver` returns `Err` with your message handed back. Disconnection is driven by ownership, like every other resource.

The cost is that an operation is a message, not a function call: a round trip for an ask costs microseconds where an uncontended lock costs nanoseconds. The lesson's section "Actor or `Arc<Mutex<T>>`, and the pitfalls" covers when that trade pays off.

## Before the exercises

**Two sender types.** `mpsc::channel()` returns a `Sender<T>` for an unbounded queue; `mpsc::sync_channel(n)` returns a `SyncSender<T>` for a queue of at most `n` messages. They are different types with the same idea, and both are `Clone`: cloning adds another way into the same queue, it never copies messages. Exercise 1 replies on a plain `Sender<u64>`; exercises 2 and 3 use `SyncSender` replies built with `sync_channel(1)`, so the actor's reply never has to wait for the asker.

**Clone, then move.** The test `clones_share_one_actor_across_threads` uses an idiom you will write constantly: `let c = c.clone();` inside the loop, then `thread::spawn(move || { ... c.incr(); ... })`. The new binding shadows the outer name, and the `move` closure takes ownership of that clone. `thread::spawn` needs a closure that owns everything it uses (it must be `'static`), so each thread gets its own handle by value, while the outer `c` stays available for the final `get`.

**Throwing errors away on purpose.** Inside the actor, `let _ = reply.send(value);` ignores a failed reply: the asker may have given up and dropped its `Receiver`, which is not the actor's problem. In the handle, the solution to exercise 2 writes `send(msg).map_err(|_| Gone)`. A `SendError<Msg>` contains the unsent message; `map_err(|_| Gone)` discards it and reports only that the actor has stopped. `RecvError` carries nothing at all. Two `HashMap` details from the same exercise: `map.get(&k).cloned()` turns an `Option<&String>` into an `Option<String>` you can send, and `map.remove(&k)` returns the old value.

**Getting the state back with `join`, and moving fields out of `self`.** `thread::spawn` returns a `JoinHandle<T>`, where `T` is whatever the closure returns, so an actor can return its final state when its loop ends. Exercise 3's `finish(self)` consumes the queue, drops two of its fields and joins the third. Moving fields out of `self` one by one (a **partial move**) is allowed for an ordinary struct:

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

// No Drop impl, so a method that takes `self` may move fields out one by one.
struct Worker {
    tx: Sender<u32>,
    handle: JoinHandle<u32>,
}

impl Worker {
    fn spawn() -> Worker {
        let (tx, rx) = mpsc::channel::<u32>();
        // The thread's return value comes back through `join`.
        let handle = thread::spawn(move || rx.iter().sum());
        Worker { tx, handle }
    }

    fn finish(self) -> u32 {
        drop(self.tx); // the last Sender: the actor's loop ends
        self.handle.join().unwrap() // then wait for its final state
    }
}

fn main() {
    let w = Worker::spawn();
    w.tx.send(2).unwrap();
    w.tx.send(3).unwrap();
    println!("{}", w.finish()); // 5
}
```

▶ Run: `cargo run -p patterns-13-actors --example p01_finish_by_value`

It is not allowed once the type implements `Drop`, because `drop` would later run on a half-empty value. This is why a type like the lesson's `Drop`-based owner keeps its `JoinHandle` in an `Option` and calls `take()` instead:

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

struct Worker {
    tx: Sender<u32>,
    handle: JoinHandle<u32>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        println!("dropping worker");
    }
}

impl Worker {
    fn finish(self) -> u32 {
        drop(self.tx); // moving a field out of `self`...
        self.handle.join().unwrap() // ...is not allowed when the type has a Drop impl
    }
}

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let handle = thread::spawn(move || rx.iter().sum());
    tx.send(2).unwrap();
    println!("{}", Worker { tx, handle }.finish());
}
```

▶ Must fail with E0509: [snippets/p02_move_out_of_drop_type.rs](snippets/p02_move_out_of_drop_type.rs)

**A channel as a gate.** Exercise 3's worker must not read any job until `start()` is called, so that the tests can fill the mailbox deterministically. The given struct has a field `gate: Sender<()>` for this. The worker calls `gate_rx.recv()` before its loop. That call returns in two cases: a `()` arrives (`Ok`), or every `Sender` of the gate is dropped (`Err`). Both release the worker, which is exactly what `finish` needs when `start` was never called:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // A channel of () used as a one-time gate. `recv` returns as soon as
    // either a signal arrives (Ok) or every Sender is gone (Err).
    let (gate, gate_rx) = mpsc::channel::<()>();
    let opened = thread::spawn(move || gate_rx.recv().is_ok());
    gate.send(()).unwrap();
    println!("{}", opened.join().unwrap()); // true

    let (gate, gate_rx) = mpsc::channel::<()>();
    let opened = thread::spawn(move || gate_rx.recv().is_ok());
    drop(gate); // never opened, but the waiting thread is released anyway
    println!("{}", opened.join().unwrap()); // false
}
```

▶ Run: `cargo run -p patterns-13-actors --example p03_gate_channel`

So the order inside `finish` matters: drop the gate (the worker passes it if it was still waiting), drop the job sender (the worker's loop ends after the queued jobs), then join.

**`try_send` hands the message back.** On a full `SyncSender`, `try_send(msg)` returns `Err(TrySendError::Full(msg))` with your message inside. In exercise 3 the message is a tuple `(job, reply_tx)`, so the pattern to recover the job is `Err(TrySendError::Full((job, _)))`: one set of parentheses for the variant, one for the tuple. With capacity 0 (a rendezvous channel) there is no buffer, and `try_send` succeeds only if a receiver happens to be blocked in `recv` at that moment. The paused worker is not receiving, so every `try_send` is `Full`, which is what the test `capacity_zero_rejects_while_paused` expects.

**Restarting a thread, and what `join` guarantees.** Exercise 4's supervisor runs each life of the worker as `thread::spawn(...).join()`, back to back. That looks pointless (why spawn a thread only to wait for it?) but it isolates the panic: a panic unwinds only the worker thread, and the supervisor sees it as `Err` from `join`. After `join` returns, every `send` the worker made is already in the results channel, so `Receiver::try_iter` (which takes only what is queued now and never blocks) collects them all:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<i64>();
    let worker = thread::spawn(move || {
        for job in [1, 2, -3, 4] {
            assert!(job >= 0, "negative job {job}");
            tx.send(job * 10).unwrap();
        }
    });

    // join waits for the thread to end, normally or by panic. Every send the
    // thread made before that point is already in the channel.
    let crashed = worker.join().is_err();

    // try_iter takes what is queued now and never blocks.
    let got: Vec<i64> = rx.try_iter().collect();
    println!("{crashed} {got:?}"); // true [10, 20]
}
```

▶ Run: `cargo run -p patterns-13-actors --example p04_try_iter_after_join`

When you run this, or the exercise 4 tests, the default panic hook prints a "panicked at ... negative job" message to stderr. That is expected; the tests still pass. The rest of the supervisor is bookkeeping with a `VecDeque<i64>` (`jobs.into()` converts the `Vec`, since `VecDeque` implements `From<Vec<T>>`): each result received means the front job succeeded, so pop it; after a crash the front job is the one that crashed (the "poison" job), so pop it into `skipped`; then feed what is left to a fresh worker on a fresh channel, because the old `Receiver` died with the old thread.

## Words to know

- **Actor**: a thread or task that owns its state and changes it only by handling messages, one at a time.
- **Mailbox**: the actor's incoming queue, the `Receiver` end of a channel.
- **Handle**: a clonable struct wrapping a `Sender`, with typed methods that hide the message enum.
- **Tell**: a fire-and-forget message; the caller does not wait.
- **Ask**: a request that carries a reply channel; the caller blocks until the answer arrives.
- **One-shot channel**: a channel used for exactly one reply, then dropped.
- **Disconnected**: a channel whose other side is gone: no senders left (receiving ends) or no receiver left (sending fails).
- **Backpressure**: slowing producers down to the consumer's pace, here with a bounded `sync_channel`.
- **Rendezvous channel**: `sync_channel(0)`; every send waits for a receiver to take the message.
- **Supervisor**: code that watches a worker and restarts it after a crash, up to a limit.
- **Poison message**: a message that crashes the actor every time it is handled.
- **Partial move**: moving some fields out of a struct value, leaving the rest; not allowed for types with a `Drop` impl.

## Common misconceptions

- **"Actors make race conditions impossible."** Each message is atomic, but a sequence of messages is not. A `get` followed by a `set` from two callers can lose an update, exactly as with unlocked shared state.
- **"Dropping my handle stops the actor."** Only dropping the **last** sender does. A clone kept in a struct or a long-lived thread keeps the actor alive, and a `join` on it then waits forever.
- **"A `Shutdown` message also handles the messages queued behind it."** The loop breaks when it reaches `Shutdown`; anything queued after it is dropped unread.
- **"Messages arrive in the order they were sent."** Only per sender. Messages from different threads interleave in whatever order they reach the queue.
- **"A panic in the actor crashes the program."** It ends the actor's thread. The rest of the program sees errors from `send`, `recv` and `join`, and decides what to do.
- **"A bounded channel of capacity 0 cannot carry anything."** It carries every message, but each send is a hand-off that waits for the receiver.

## Where to go next

- [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html): `channel`, `sync_channel`, `try_send`, `try_iter` and the error types.
- [`std::thread`](https://doc.rust-lang.org/std/thread/index.html): `spawn`, `JoinHandle::join` and what a panic does to a thread.
- The Book, [Using Message Passing to Transfer Data Between Threads](https://doc.rust-lang.org/book/ch16-02-message-passing.html).
- The Rustonomicon on [Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html).
- The [async book](https://rust-lang.github.io/async-book/), for the task-based version of the same pattern.
