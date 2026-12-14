# Primer: State machines

*This primer gives you the vocabulary and the mental pictures that the State machines lesson takes for granted: what a state machine is, why Rust leans on enums and ownership for it, and the handful of language details the exercises rely on. The lesson follows.*

## The big picture

A state machine is a value that can be in one of a fixed set of **states**, receives **events** one at a time, and reacts to each event with a **transition**: it moves to a new state (possibly the same one) and may produce some output. Traffic lights, TCP connections, parsers and login flows are all state machines, whether or not anyone wrote them that way.

Writing the machine down explicitly pays off because the alternative is a pile of booleans and `Option` fields that can contradict each other. A connection with `is_connected: bool`, `is_closing: bool` and `peer: Option<Addr>` has eight combinations of flags and only three of them mean anything. A state machine names the three and makes the other five impossible to build.

Rust is unusually good at this for two reasons:

- **Enums with data.** Each variant of a Rust `enum` carries exactly the fields that state needs, so `Running { url, bytes }` and `Failed { url, error }` are different shapes, and you cannot read `bytes` from a failed job.
- **Ownership.** A transition can *consume* the old state and return the new one. The old state is gone, so nothing can keep using it by mistake.

The lesson walks from the Gang of Four State pattern (trait objects) to enums, then to transitions behind `&mut self`, and finally to the state machines the compiler writes for you in `async fn` and iterators.

## Mental model

Picture the machine as a graph whose nodes are states and whose edges are labelled with events. The vending machine of exercise 2 looks like this:

```text
            Insert(c)                    Select{price} if cents >= price
   +------+ ---------> +----------+ -----------------------------------> +---------+
   | Idle |            | HasMoney | <--+                                 | Vending |
   +------+ <--------- +----------+    | Insert(c)                       +---------+
      ^       Cancel        |          |                                      |
      |                     +----------+                                      |
      +-----------------------------------------------------------------------+
                                       Take
```

Any (state, event) pair without an arrow is rejected. In code, the arrows are the arms of one `match (state, event)`, and the "no arrow" case is the final catch-all arm.

Two classic flavours are worth knowing by name, because the exercises use both:

- In a **Moore machine** the output depends only on the current state. `Light::seconds` in exercise 1 is a Moore output: Red always means 30 seconds.
- In a **Mealy machine** the output depends on the state *and* the event. The change returned by the vending machine depends on how much money was inserted and on the price in the `Select` event.

The second picture is about memory. An enum value is one block of memory big enough for its largest variant, plus a tag (the **discriminant**) saying which variant is live:

```text
  Dl (one value)
  +-----+------------------------------------------+
  | tag |  payload: room for the largest variant   |
  +-----+------------------------------------------+
   Queued   -> url
   Running  -> url, bytes
   Failed   -> url, error
```

A transition through `&mut self` rewrites that block in place. Because you only hold a borrow, you cannot simply move the `url` out of the old variant: something must stay in the slot while you build the new state. That is why the lesson's section "Transitioning through &mut self" spends so long on `mem::replace` and `mem::take`. Think of `mem::take(&mut self.state)` as lifting the whole value out and leaving a cheap placeholder (the `#[default]` variant) behind. No heap allocation and no clone happen; the bytes move.

## Why Rust does it this way

C has enums and unions but nothing ties them together: you can read the wrong union member. C++ `std::variant` is checked, but visiting it is clumsy. Go has no sum types at all, so state machines become structs with a `kind` field and comments. Java (since 21) and TypeScript come closest, with sealed classes and discriminated unions that the compiler can check for exhaustiveness.

Rust's choice is a closed set of variants plus mandatory exhaustive `match`. Adding a state is then a compiler-guided refactor: every `match` that forgot it fails with E0004 until you decide what it means. The price is that the set is closed. Code outside your crate cannot add a state, which is exactly the trade the trait-object version makes the other way round (open set of states, but transitions spread across many types and no exhaustiveness).

Ownership adds the second half. The GoF pattern swaps a state object behind a pointer and hopes nobody holds the old one. In Rust, `fn next(self, ev) -> State` makes "the old state is gone" a fact the borrow checker enforces, and `Result<State, Rejected>` lets a refused event hand the state back instead of losing it.

## Before the exercises

The exercises use these pieces of Rust without stopping to teach them.

**Tuple scrutinees move their parts.** `match (self, ev)` builds a temporary tuple, moving `self` and `ev` into it. Each arm then destructures that tuple. If an arm binds the whole thing, as in `(state, event) => Err(Rejected { state, event })`, it gets both values back by value, which is how exercise 2 returns the unchanged state. Arms are tried top to bottom, so a guarded arm (`if cents >= price`) must come before any arm that would also match without the guard.

**A path to a function is a value.** `State::next` is a *function item*: a zero-sized value that implements `Fn`, `FnMut` and `FnOnce` with the function's signature. You can pass it anywhere a closure is expected, which is why `try_fold(start, State::next)` works in exercise 2. `Iterator::try_fold(init, f)` threads an accumulator through `f` and stops at the first `Err` (or `None`), returning it. `.iter().copied()` turns an iterator of `&Event` into one of `Event`, which requires `Event: Copy`; that is why the stub derives `Copy` on `Event`.

```rust
#[derive(Debug, Clone, Copy)]
enum Ev {
    Up,
    Down,
}

#[derive(Debug)]
struct Floor(u8);

impl Floor {
    fn next(self, ev: Ev) -> Result<Floor, String> {
        match (self.0, ev) {
            (3, Ev::Up) => Err("already at the top".to_string()),
            (0, Ev::Down) => Err("already at the bottom".to_string()),
            (n, Ev::Up) => Ok(Floor(n + 1)),
            (n, Ev::Down) => Ok(Floor(n - 1)),
        }
    }
}

fn main() {
    let script = [Ev::Up, Ev::Up, Ev::Down];
    // The path `Floor::next` is a value that implements FnMut(Floor, Ev) -> Result<..>
    let r = script.iter().copied().try_fold(Floor(0), Floor::next);
    println!("{r:?}"); // Ok(Floor(1))
    // The same call with the closure written out
    let r = script.iter().copied().try_fold(Floor(0), |f, e| f.next(e));
    println!("{r:?}"); // Ok(Floor(1))
    // try_fold stops at the first Err: the last two events are never applied
    let r = [Ev::Down, Ev::Up, Ev::Up].into_iter().try_fold(Floor(0), Floor::next);
    println!("{r:?}"); // Err("already at the bottom")
    // A function item is a zero-sized value
    println!("{}", std::mem::size_of_val(&Floor::next)); // 0
}
```

▶ Run: `cargo run -p patterns-06-state --example p01_fn_item_as_transition`

**Default binding modes.** `Light::seconds(&self)` matches on `self`, which is a `&Light`, with patterns like `Light::Red` that are written for a `Light`. This works because of *match ergonomics*: when a non-reference pattern meets a reference, the compiler matches through the reference and turns every binding into a reference. Through `&` you get `&T` bindings, through `&mut` you get `&mut T` bindings that you can assign through with `*`.

```rust
enum Dl {
    Running { url: String, bytes: u64 },
    Done,
}

fn describe(d: &Dl) -> String {
    // `d` is a &Dl but the patterns are written for a Dl: the bindings
    // become references (url: &String, bytes: &u64) and nothing is moved
    match d {
        Dl::Running { url, bytes } => format!("{url}: {bytes} bytes"),
        Dl::Done => "done".to_string(),
    }
}

fn add(d: &mut Dl, n: u64) {
    // Through a &mut, the bindings are &mut: bytes is a &mut u64
    if let Dl::Running { bytes, .. } = d {
        *bytes += n;
    }
}

fn main() {
    let mut d = Dl::Running {
        url: "a.bin".to_string(),
        bytes: 10,
    };
    add(&mut d, 5);
    println!("{}", describe(&d)); // a.bin: 15 bytes
    println!("{}", describe(&Dl::Done)); // done
}
```

▶ Run: `cargo run -p patterns-06-state --example p02_default_binding_modes`

Edition 2024 tightened these rules. Writing `mut`, `ref` or `ref mut` on a binding while the compiler is implicitly borrowing is now an error ("cannot mutably bind by value within an implicitly-borrowing pattern"), so the old habit below no longer compiles. Copy the value into a local inside the arm instead, or match on `*cents`.

```rust
fn total(cents: &Option<u32>) -> u32 {
    match cents {
        Some(mut c) => {
            c += 5;
            c
        }
        None => 0,
    }
}

fn main() {
    println!("{}", total(&Some(10)));
}
```

▶ Must fail: [snippets/p03_mut_binding_under_reference.rs](snippets/p03_mut_binding_under_reference.rs)

Exercise 3 avoids the question by matching on an owned value: `mem::take(&mut self.state)` returns a `Dl`, not a `&mut Dl`, so the arms move `url` straight into the new variant. Field init shorthand (`Dl::Running { url, bytes: 0 }`) and the rest pattern `..` (ignore the other fields) do the rest.

**The `Future` contract.** Exercise 4 implements `Future` by hand. A future does nothing until something calls `poll`. Each call returns `Poll::Ready(value)` when the work is done or `Poll::Pending` when it is not. The rule that makes executors work: a future that returns `Pending` must first arrange for `cx.waker()` to be woken when it is worth polling again. `Delay` does that crudely with `wake_by_ref()` on every poll. The `block_on` in the exercise ignores wake-ups entirely and polls in a loop, which is fine for a test and wrong for a real program, where a real executor sleeps until `wake` is called. Polling a future again after it returned `Ready` is a logic error: the trait allows it to panic, which is what `Chain::Done` does.

**`Pin` in one paragraph.** `poll` takes `self: Pin<&mut Self>`, a `&mut Self` with a promise attached: the value will not be moved again. Compiler-generated futures need that promise because they may hold references into their own fields. Types with no such self-references implement the auto trait `Unpin`, and for them the promise costs nothing: `Pin::new(&mut x)` works, and `Pin<&mut T>` hands out `&mut T` (so `&mut *self` and `mem::replace` are allowed). `Delay` and `Chain` only hold integers, so both are `Unpin`. An `async` block is not, so `Pin::new` refuses it:

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Waker};

fn main() {
    let mut fut = async { 42 };
    let mut cx = Context::from_waker(Waker::noop());
    let _ = Pin::new(&mut fut).poll(&mut cx);
}
```

▶ Must fail with E0277: [snippets/p04_pin_new_needs_unpin.rs](snippets/p04_pin_new_needs_unpin.rs)

The fix, used by `block_on`, is `std::pin::pin!(fut)` (stable since Rust 1.68), which moves the future into a local that can no longer be named and gives you a `Pin<&mut F>`. Calling `poll` would consume that pin, so the loop calls `fut.as_mut().poll(..)`, which reborrows a fresh `Pin<&mut F>` each time.

**Test attributes and assertions.** `#[should_panic(expected = "polled after completion")]` makes a test pass only if it panics with a message that *contains* that text. `assert_eq!(left, right, "on {event:?}")` takes an optional format string that is printed when the assertion fails, which is how the table-driven test in exercise 2 tells you which row broke. That table also calls `state.clone().next(event)`: `next` consumes its state, so the test clones it to keep a copy for the comparison.

## Words to know

- **State**: one of the finite set of situations the machine can be in; in Rust, usually one enum variant.
- **Event**: an input that may cause a transition.
- **Transition**: the move from one state to the next, plus any output; in Rust, one `match` arm.
- **Moore / Mealy**: output determined by the state alone, or by the state and the event.
- **Discriminant**: the hidden tag that records which variant an enum value holds.
- **Exhaustiveness**: the compiler's check that a `match` covers every possible value (error E0004 if not).
- **Placeholder (or poisoned) state**: a cheap variant left in the slot while a transition runs; visible only if the transition panics.
- **Typestate**: encoding each state as a separate type, so invalid transitions fail to compile rather than at run time.
- **Future / poll / waker**: a value that produces a result later; the method an executor calls to make progress; the handle a future uses to ask to be polled again.
- **`Unpin`**: an auto trait meaning "moving this value is always fine, even after it was pinned".

## Common misconceptions

- **"Typestate is always better than a runtime enum."** Typestate only works when the sequence of transitions is known at compile time. When events arrive from a network, a user or a file, the state must be a runtime value, and an enum is the right tool.
- **"`mem::take` copies the state."** It moves the value out and writes the default variant in its place. Nothing is cloned and nothing is allocated, as long as the default variant itself does not allocate.
- **"`use Event::*` is just shorter."** It is, until you misspell a variant. With the variants glob-imported, a pattern like `Gren` (for `Green`) is not an error: it is a new variable that matches everything, so it silently becomes a catch-all. rustc only warns (unused variable, non-snake-case name, unreachable pattern). Keep such imports local, as the tests do, and read the warnings.
- **"An `async fn` starts running when you call it."** Calling it only builds the state machine. Nothing happens until it is polled, by `.await` or by an executor.
- **"Returning `Pending` means the executor will try again."** Only if the future arranged a wake-up. A future that returns `Pending` without registering the waker can hang forever under a real executor; busy-polling test executors hide this bug.
- **"`Pin` keeps a value at a fixed address by itself."** `Pin` is a wrapper around a pointer that restricts what safe code may do with it. It generates no code; the guarantee comes from the API, not from the hardware.

## Where to go next

- The Book, "Implementing an Object-Oriented Design Pattern" (the `Post` example the lesson starts from): https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html
- The Reference on patterns and binding modes: https://doc.rust-lang.org/reference/patterns.html
- `std::mem` (`take`, `replace`, `swap`): https://doc.rust-lang.org/std/mem/index.html
- `std::pin` module documentation, the clearest explanation of pinning: https://doc.rust-lang.org/std/pin/index.html
- The async book: https://rust-lang.github.io/async-book/
