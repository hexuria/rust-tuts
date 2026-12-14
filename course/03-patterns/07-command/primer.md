# Primer: Command and undo

*This primer explains the idea behind the Command pattern, the two ways to undo, and the Rust details the exercises lean on: trait objects, `let`-`else`, byte offsets in strings, and channels between threads. The lesson follows.*

## The big picture

A **command** is a request turned into a value. Instead of calling `doc.insert(5, "x")` and forgetting about it, you build `Edit::Insert { at: 5, text: "x" }` and hand that value to something that runs it. The call happens later, or somewhere else, or more than once.

Once a request is a value, you can do things to it that you cannot do to a function call:

- **store it**, so you can undo or redo it later (an editor's history);
- **queue it**, so a worker runs it when it is free (a job queue);
- **send it** to another thread that owns the data (an actor);
- **log and replay it**, so the current state is rebuilt from the list of commands (event sourcing, and the CQRS style the lesson's section 8 touches);
- **group it** with others into one step that succeeds or fails as a whole (a macro command or transaction).

The Gang of Four describe four roles. The **command** knows what to do. The **receiver** is the thing it acts on (the document, the vector). The **invoker** decides when to run commands and keeps the history. The **client** creates the commands. In Rust the interesting question is who holds the receiver, and the lesson's answer is: nobody, until execute time.

## Mental model

Picture undo and redo as a timeline with a cursor. Everything left of the cursor has been applied; everything right of it was undone and can come back.

```text
  applied (undo stack)              undone (redo stack)
  [ e1 | e2 | e3 ]  <- cursor ->  [ e4 | e5 ]
               ^ top                ^ top

  undo: pop e3 from the left, revert it, push it on the right
  redo: pop e4 from the right, apply it, push it on the left
  new edit e6: apply it, push it on the left, and clear the right
```

Clearing the redo stack on a new edit is what keeps the history a single line. Without it, redoing `e4` after `e6` would replay an edit written for a document that no longer exists.

There are two ways to revert a command, and the exercises use both:

- **Inverse**: compute the opposite command. `Move::Up(3)` reverts with `Move::Down(3)`; `Insert { at, text }` reverts with `Delete { at, text }`. The inverse of a *sequence* is the inverses in reverse order, just like taking off socks and shoes: if you did `a` then `b`, you undo `b` first. Exercise 1's tests check exactly that, plus the fact that the inverse of an inverse is the original move.
- **Memento**: remember the old state. `Clear` has no inverse that you can compute from the command alone, because clearing forgets what was there. So `Clear` saves the old contents when it runs and puts them back on undo. That is why exercise 2's trait takes `&mut self`: the command itself changes when it executes.

## Why Rust does it this way

In Java or C#, a textbook command stores a reference to its receiver in a field, and the garbage collector keeps everything alive. In C++ the same design stores a raw pointer or reference, and nothing stops the receiver from dying first. In Rust a command that stores `&mut Document` holds an exclusive borrow for as long as the command lives, which in a history is forever, so you can never touch the document again. The lesson's first section shows that error (E0499) and the `Rc<RefCell<_>>` escape hatch that trades it for runtime checks.

The idiomatic fix is to pass the receiver at execute time: `fn execute(&mut self, doc: &mut Document)`. Commands become plain data with no borrows inside, so they can be stored, compared, printed and sent to other threads. Enums push this further: an `enum Edit` is a closed set of commands that the compiler checks for exhaustiveness, and an enum value can derive `Debug`, `Clone` and `PartialEq`, which a boxed closure never can.

The same instinct shows up in the threading part. Instead of sharing a document behind a `Mutex`, an actor thread owns it outright, and other threads send it commands. Ownership decides who may mutate, and the channel decides in which order.

## Before the exercises

**Field access through references.** In exercise 1, `apply(&self, pos: &mut (i32, i32))` updates `pos.1 -= n` without writing `(*pos).1`: the `.` operator dereferences automatically for field access and method calls. The solutions write `match *self` so the arms bind the `i32` payload by value, which works because `Move` is `Copy`; a plain `match self` would also work, with `n` bound as `&i32`.

**Trait objects and dyn compatibility.** `Box<dyn Command>` holds any type that implements `Command`, behind a pointer, with calls going through a vtable. Only a *dyn compatible* trait (older docs say "object safe") can be used that way. Roughly: every method must take `self` through a reference or a smart pointer (`&self`, `&mut self`, `self: Box<Self>`), must not be generic over types, and must not return `Self` by value. A single generic method rules out the whole trait:

```rust
use std::fmt::Write;

trait Command {
    fn execute(&mut self, v: &mut Vec<i32>);
    fn describe<W: Write>(&self, out: &mut W);
}

struct Push(i32);

impl Command for Push {
    fn execute(&mut self, v: &mut Vec<i32>) {
        v.push(self.0);
    }
    fn describe<W: Write>(&self, out: &mut W) {
        let _ = write!(out, "push {}", self.0);
    }
}

fn main() {
    let history: Vec<Box<dyn Command>> = vec![Box::new(Push(1))];
    println!("{}", history.len());
}
```

▶ Must fail with E0038: [snippets/p01_generic_method_not_dyn_compatible.rs](snippets/p01_generic_method_not_dyn_compatible.rs)

The usual fixes are `&mut dyn Write` instead of a type parameter, or `where Self: Sized` on that one method to leave it out of the vtable.

**`Default` for the history.** `#[derive(Default)]` on `History { undo: Vec<Box<dyn Command>>, redo: ... }` needs every field to be `Default`. `Vec<T>` is `Default` for every `T`, trait objects included, so the derive works without any bound on `dyn Command`. An empty `Vec` does not allocate.

**`mem::take` on a vector.** `Clear::execute` does `self.saved = std::mem::take(v)`: it moves the whole vector (pointer, length, capacity) into `saved` and leaves an empty `Vec` in its place. No element is copied. Undo does the reverse with `*v = std::mem::take(&mut self.saved)`.

**`let`-`else` and `debug_assert_eq!`.** `let Some(mut cmd) = self.undo.pop() else { return false; };` binds `cmd` when the pattern matches and otherwise runs the `else` block, which must leave the enclosing scope (`return`, `break`, `continue` or a panic). It was stabilised in Rust 1.65. The `mut` is there because the next line calls `cmd.undo(v)`, which needs `&mut`. `debug_assert_eq!` is checked only when debug assertions are on (the default for `cargo build` and `cargo test`, off for `--release`), so it documents an invariant without costing anything in release builds.

**Strings are bytes.** A `String` is UTF-8, so `é` takes two bytes and `text.len()` counts bytes, not characters. `insert_str(at, ..)` and `replace_range(a..b, ..)` take *byte* offsets and panic if an offset falls inside a character. `char_indices()` yields each character with the byte offset where it starts, and `is_char_boundary(i)` tells you whether `i` is a valid offset:

```rust
let mut doc = String::from("héllo");
println!("{} chars, {} bytes", doc.chars().count(), doc.len()); // 5 chars, 6 bytes
let pairs: Vec<String> = doc.char_indices().map(|(i, ch)| format!("{i}:{ch}")).collect();
println!("{}", pairs.join(" ")); // 0:h 1:é 3:l 4:l 5:o
println!("{} {}", doc.is_char_boundary(1), doc.is_char_boundary(2)); // true false
doc.insert_str(3, "!"); // byte 3 is where the first `l` starts
println!("{doc}"); // hé!llo
doc.replace_range(1..3, "e"); // bytes 1..3 are the two bytes of `é`
println!("{doc}"); // he!llo
```

▶ Run: `cargo run -p patterns-07-command --example p02_utf8_byte_offsets`

This is why exercise 3's `type_str` uses `s.char_indices().enumerate()`: `i` is the byte offset for `at`, while `k` counts keystrokes for the timestamp (`t0 + k as u64 * gap_ms`; `as u64` converts the `usize` count). It is also why exercise 4's actor checks `is_char_boundary` before inserting.

**Matching a pair of references to merge.** Coalescing looks at the top of the undo stack and the new edit at the same time by matching the tuple `(self.undo.last_mut(), &edit)`. `last_mut()` returns `Option<&mut Edit>`, so the bindings inside `Some(..)` are `&mut` references you can write through, and the bindings from `&edit` are shared references. Here is the shape with a two-field struct, together with `let`-`else`:

```rust
struct Insert {
    at: usize,
    text: String,
}

fn push_or_merge(stack: &mut Vec<Insert>, new: Insert) {
    // last_mut() is an Option<&mut Insert>, so `at` is a &mut usize and `text` a &mut String;
    // &new is a &Insert, so `new_at` is a &usize and `new_text` a &String
    if let (
        Some(Insert { at, text }),
        Insert {
            at: new_at,
            text: new_text,
        },
    ) = (stack.last_mut(), &new)
    {
        if *at + text.len() == *new_at {
            text.push_str(new_text);
            return;
        }
    }
    stack.push(new);
}

fn undo(stack: &mut Vec<Insert>) -> bool {
    // let-else: bind on a match, otherwise the else block must leave the function
    let Some(top) = stack.pop() else {
        return false;
    };
    println!("undo {:?} at {}", top.text, top.at); // undo "x" at 0, then undo "abc" at 0
    true
}

fn main() {
    let mut stack = Vec::new();
    push_or_merge(&mut stack, Insert { at: 0, text: "ab".into() });
    push_or_merge(&mut stack, Insert { at: 2, text: "c".into() }); // contiguous: merged
    push_or_merge(&mut stack, Insert { at: 0, text: "x".into() }); // not contiguous
    println!("{} steps", stack.len()); // 2 steps
    while undo(&mut stack) {}
}
```

▶ Run: `cargo run -p patterns-07-command --example p03_merge_into_top`

The early `return` is what skips the push after a merge. The push itself sits after the `if let`, where the borrows of `stack` and `new` taken by the pattern have ended. Two small helpers appear in the solution's conditions. `new_t.saturating_sub(*t_ms)` subtracts but stops at zero instead of overflowing (unsigned subtraction that goes below zero panics in debug builds). `new_text.starts_with(char::is_whitespace)` works because string patterns accept a `char`, a `&str`, or any function or closure of type `FnMut(char) -> bool`.

**Threads, channels and replies.** Exercise 4 uses `std::sync::mpsc` ("multiple producer, single consumer"). `mpsc::channel()` returns a `Sender` and a `Receiver`. Senders can be cloned and moved to other threads; there is only one receiver. `for msg in rx` blocks for each message and ends when every `Sender` has been dropped, which is how the actor learns it should shut down. To get an answer back, the client sends a fresh `Sender` inside the message and waits on its own receiver. `thread::spawn(move || ..)` needs a closure that is `Send + 'static`, which is why it takes ownership of the receiver. It returns a `JoinHandle<T>`, and `join()` gives `Ok(value)` with whatever the closure returned, or `Err` if the thread panicked.

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg {
    Add(i64),
    Get(Sender<i64>),
}

fn main() {
    let (tx, rx) = mpsc::channel::<Msg>();
    let actor = thread::spawn(move || {
        let mut total = 0;
        let mut handled = 0;
        for msg in rx {
            match msg {
                Msg::Add(n) => total += n,
                Msg::Get(reply) => {
                    let _ = reply.send(total); // the asker may have stopped waiting
                }
            }
            handled += 1;
        }
        handled // the loop ended because every Sender is gone
    });

    let tx2 = tx.clone();
    thread::spawn(move || tx2.send(Msg::Add(40)).unwrap()).join().unwrap();
    tx.send(Msg::Add(2)).unwrap();

    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("total = {}", reply_rx.recv().unwrap()); // total = 42

    drop(tx); // the last Sender: the actor's `for` loop ends
    println!("handled = {}", actor.join().unwrap()); // handled = 3
}
```

▶ Run: `cargo run -p patterns-07-command --example p04_reply_channel`

`send` fails only when the receiving side is gone. That is why the actor ignores bad input with `continue` instead of panicking: a panicking actor drops its `Receiver`, and every later `send(..).unwrap()` in a client turns one bad message into a cascade of panics.

## Words to know

- **Command**: a request represented as a value that can be stored, queued, sent or replayed.
- **Receiver**: the object a command acts on; in idiomatic Rust it is passed to `execute`, not stored.
- **Invoker**: the code that runs commands and keeps the history.
- **Inverse**: a command that reverts another one.
- **Memento**: a saved snapshot of state, used when no inverse can be computed.
- **Coalescing**: merging several small commands (keystrokes) into one undo step.
- **Transaction / macro command**: a group of commands applied all or nothing.
- **Actor**: a thread (or task) that owns some state and changes it only in response to messages.
- **Dyn compatible**: a trait that can be used as `dyn Trait`.
- **Char boundary**: a byte offset where a UTF-8 character starts (or the end of the string).

## Common misconceptions

- **"Undo can revert commands in any order."** Inverses are computed for the state right after the command ran. Apply them in reverse order or they may act on the wrong text, or panic. The lesson's quiz in section 3 shows an out-of-order inverse going wrong.
- **"`Rc<RefCell<_>>` is the Rust way to hold the receiver."** It compiles, but it moves borrow errors to run time. Passing the receiver to `execute` keeps commands as plain data and the checks at compile time.
- **"A closure is as good as a command enum."** A boxed closure can run, but it cannot be inspected, compared, printed, serialised or inverted unless you build all of that around it. Use closures for one-shot jobs and enums for anything you keep in a history.
- **"`text.len()` is the number of characters."** It is the number of bytes. For non-ASCII text the two differ, and byte offsets that land inside a character make `String` methods panic.
- **"`mpsc` broadcasts to every receiver."** There is exactly one receiver, and each message is delivered once. Broadcasting needs one channel per listener (the Observer lesson builds one).
- **"Dropping a `JoinHandle` stops the thread."** It detaches it: the thread keeps running, and you just lose the ability to wait for it and get its result.

## Where to go next

- The Book, "Using Message Passing to Transfer Data Between Threads": https://doc.rust-lang.org/book/ch16-02-message-passing.html
- The Book, "Using Trait Objects to Abstract over Shared Behavior": https://doc.rust-lang.org/book/ch18-02-trait-objects.html
- The Reference on dyn compatibility: https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility
- `std::sync::mpsc`: https://doc.rust-lang.org/std/sync/mpsc/index.html
- `String` and its byte-offset methods: https://doc.rust-lang.org/std/string/struct.String.html
