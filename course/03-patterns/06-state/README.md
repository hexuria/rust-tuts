*Rust Design Patterns · Deep dive 6 of 10*

# State machines

The Gang of Four State pattern hands behaviour to a swappable state object. Rust can do that with trait objects, but most Rust state machines are enums: a closed set of states, each carrying exactly the data it needs, with transitions written as a `match` the compiler checks for exhaustiveness. This page starts from the Book's `Box<dyn State>` example, moves to enums, works through the borrow-checker friction of transitioning through `&mut self`, and ends with the state machines rustc writes for you: async functions and iterators. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This directory is a Cargo package, `patterns-06-state`, in the course workspace.

- Every runnable code block below is an example in [`examples/`](examples/). Run one with `cargo run -p patterns-06-state --example <name>`; the name is given under each block. Where the output is deterministic, the expected stdout is recorded at the bottom of the example file and checked.
- Every block that is meant to fail to compile (or to warn) is in [`snippets/`](snippets/), with the error code it must produce in its first lines.
- The exercises (section 9) are real code: stubs in [`src/exercises.rs`](src/exercises.rs), tests in [`tests/exercises.rs`](tests/exercises.rs), reference solutions in [`src/solutions.rs`](src/solutions.rs). Run `cargo test -p patterns-06-state` while you work, and `cargo test -p patterns-06-state --features solutions` to run the same tests against the reference solutions.
- `cargo xtask check course/03-patterns/06-state` checks everything at once: it runs every example against its recorded output, checks every snippet's error code, and runs the tests against the solutions.

**Sections:** [1 · GoF State and the Book's Post](#s1) · [2 · Enums as state machines](#s2) · [3 · Transitions through &mut self](#s3) · [4 · Event-driven machines](#s4) · [5 · Trait objects vs enums vs typestate](#s5) · [6 · Hierarchical states](#s6) · [7 · Async fns and iterators](#s7) · [8 · Testing and debugging](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The GoF State pattern and the Book's Post

In the classic object-oriented shape there are three roles. A *context* object is what clients talk to. It holds a reference to a *state* object behind an interface, and forwards every request to it. Each *concrete state* implements the interface its own way, and a transition is just the context swapping in a different state object. The payoff is that the big `switch (this.status)` disappears: each state's behaviour lives in its own class, and adding a state means adding a class.

The Rust Book translates this almost literally in its chapter on object-oriented design patterns, with a blog post that goes Draft, then PendingReview, then Published, and only shows its content once published. Here it is, nearly verbatim, as one program:

```rust
pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post { state: Some(Box::new(Draft)), content: String::new() }
    }
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
    pub fn content(&self) -> &str {
        self.state.as_ref().unwrap().content(self)
    }
    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }
    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    // default: nothing is visible
    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        ""
    }
}

struct Draft;
struct PendingReview;
struct Published;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { Box::new(PendingReview) }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
}
impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { Box::new(Published) }
}
impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn content<'a>(&self, post: &'a Post) -> &'a str { &post.content }
}

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");
    println!("draft: {:?}", post.content());
    post.request_review();
    println!("review: {:?}", post.content());
    post.approve();
    println!("published: {:?}", post.content());
}
```

▶ Run: `cargo run -p patterns-06-state --example s01_book_post_trait_objects`

```text
draft: ""
review: ""
published: "I ate a salad for lunch today"
```

### Why `self: Box<Self>`

A transition consumes the old state and produces a new one, so the natural signature takes `self` by value. But a by-value `self` cannot be called through `dyn State`, because the callee would need to receive an unsized value. Try `fn next(self) -> Box<dyn State>` and calling it on a `Box<dyn State>` gives `` error[E0161]: cannot move a value of type `dyn State` `` ([snippets/s01_by_value_self_through_dyn.rs](snippets/s01_by_value_self_through_dyn.rs)). The receiver `self: Box<Self>` is dispatchable: the vtable entry receives the box, so the state object can move itself out, return itself (`self` coerces to `Box<dyn State>`), or be dropped while a new box is returned.

### Why the `Option`

The context only has `&mut self`, and you cannot move the box out from behind a mutable reference, even if you put a new one back on the same line:

```rust
trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
}
struct Draft;
impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
}
struct Post { state: Box<dyn State> }
impl Post {
    fn request_review(&mut self) {
        self.state = self.state.request_review();
    }
}
fn main() {
    let mut p = Post { state: Box::new(Draft) };
    p.request_review();
}
```

▶ Must fail with E0507: [snippets/s01_move_box_out_of_mut_ref.rs](snippets/s01_move_box_out_of_mut_ref.rs)

```text
error[E0507]: cannot move out of `self.state` which is behind a mutable reference
  --> src/main.rs:11:22
   |
11 |         self.state = self.state.request_review();
   |                      ^^^^^^^^^^ ---------------- `self.state` moved due to this method call
   |                      |
   |                      move occurs because `self.state` has type `Box<dyn State>`, which does not implement the `Copy` trait
```

If `request_review` panicked between the move and the assignment, `self.state` would be left moved-out while `Post` is still reachable (for example by a destructor during unwinding). The borrow checker refuses that window. Wrapping the field in `Option` lets `take()` leave a valid `None` behind. Section 3 covers this problem and all its fixes in detail.

**Quiz:** This uses a local variable instead of a struct field. What happens?

```rust
trait State {
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn name(&self) -> &'static str;
}
struct Draft;
struct Pending;
struct Published;
impl State for Draft {
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn name(&self) -> &'static str { "draft" }
}
impl State for Pending {
    fn approve(self: Box<Self>) -> Box<dyn State> { Box::new(Published) }
    fn name(&self) -> &'static str { "pending" }
}
impl State for Published {
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn name(&self) -> &'static str { "published" }
}
fn main() {
    let mut s: Box<dyn State> = Box::new(Draft);
    for _ in 0..3 {
        s = s.approve();
    }
    print!("{} ", s.name());
    s = Box::new(Pending);
    s = s.approve();
    s = s.approve();
    println!("{}", s.name());
}
```

▶ Run: `cargo run -p patterns-06-state --example s01_quiz_reassign_local_box`

- **A.** error[E0507]: cannot move out of `s`
- **B.** Prints `draft published`
- **C.** Prints `published published`

<details>
<summary>Answer</summary>

**B.** Prints `draft published`

Right. Moving out of a local you own and reassigning it is fine: between the move and the assignment nobody else can observe `s`. The `Option` dance is only needed behind `&mut`. And approving a draft silently does nothing, which is the pattern's "invalid transitions are no-ops" behaviour.

</details>

### The downsides, honestly

- **The `Option` take dance.** Every transition is `if let Some(s) = self.state.take() { self.state = Some(...) }`, and every read is `as_ref().unwrap()`. The `None` is a state that only exists mid-transition, yet the type admits it everywhere.
- **Duplicated defaults.** Each state has to say "this event does nothing here" by returning `self`. With five events and six states that is a lot of boilerplate. Default methods cannot help for the transitions, because a default `fn approve(self: Box<Self>) -> Box<dyn State> { self }` needs `Self: Sized` to coerce `Box<Self>` into `Box<dyn State>`, and adding that bound removes the method from the vtable. Without the bound the default body fails with E0277, "the size for values of type `Self` cannot be known at compilation time" ([snippets/s01_default_transition_needs_sized.rs](snippets/s01_default_transition_needs_sized.rs)).
- **States know each other.** `Draft` constructs `PendingReview`. The transition graph is scattered across impls instead of being visible in one place.
- **Invalid transitions are silent.** `approve()` on a draft returns nothing and changes nothing. The caller cannot tell an accepted event from an ignored one without inspecting the state.
- **Rules leak.** `add_text` works in every state, because the context owns the content and nobody asked the state. Fixing it means another trait method and another round of defaults.
- **Allocation.** Each transition boxes the new state. The Book's states are zero-sized, and `Box::new` of a zero-sized type does not allocate, so this example is free; real states with fields pay a heap allocation per transition.

The Book itself follows this example with a second version that encodes each state as its own type (`DraftPost`, `PendingReviewPost`, `Post`) so invalid transitions do not compile. That is typestate, covered on the [Typestate page](../03-typestate/README.md). This page is about the runtime alternative most Rust code reaches for: the enum.

**Quiz:** You add a helper to the trait so states can be duplicated. What happens?

```rust
trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn duplicate(&self) -> Self;
}
struct Draft;
impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn duplicate(&self) -> Self { Draft }
}
fn main() {
    let s: Box<dyn State> = Box::new(Draft);
    let _ = s.request_review();
}
```

▶ Must fail with E0038: [snippets/s01_quiz_self_return_not_dyn_compatible.rs](snippets/s01_quiz_self_return_not_dyn_compatible.rs)

- **A.** Compiles; `duplicate` just cannot be called on `dyn State`
- **B.** error[E0038]: the trait `State` is not dyn compatible
- **C.** error[E0277]: the size for values of type `dyn State` cannot be known

<details>
<summary>Answer</summary>

**B.** error[E0038]: the trait `State` is not dyn compatible

Right. A method returning `Self` has no vtable signature, so the whole trait stops being dyn compatible: "method `duplicate` references the `Self` type in its return type". Adding `where Self: Sized` to `duplicate` would exclude just that method from the vtable and fix it.

</details>

<a id="s2"></a>

## Enums as state machines

An enum is a closed set of alternatives where each alternative carries its own fields. That is exactly a state machine's state: the variant is *which* state, the fields are the data that only makes sense in that state. Transitions are functions from one variant to another, usually a `match`. All the rules end up in one place where you can read the whole graph.

Here is the Post again, now with the Book's suggested extension (two approvals are needed to publish) and with editing restricted to drafts. Both were awkward with trait objects; here they are one arm each.

```rust
#[derive(Debug)]
enum Post {
    Draft { text: String },
    PendingReview { text: String, approvals: u8 },
    Published { text: String },
}

impl Post {
    fn new() -> Self {
        Post::Draft { text: String::new() }
    }

    fn add_text(&mut self, more: &str) {
        // only drafts are editable; other states ignore it
        if let Post::Draft { text } = self {
            text.push_str(more);
        }
    }

    fn request_review(self) -> Self {
        match self {
            Post::Draft { text } => Post::PendingReview { text, approvals: 0 },
            other => other,
        }
    }

    fn approve(self) -> Self {
        match self {
            Post::PendingReview { text, approvals } if approvals + 1 >= 2 => {
                Post::Published { text }
            }
            Post::PendingReview { text, approvals } => {
                Post::PendingReview { text, approvals: approvals + 1 }
            }
            other => other,
        }
    }

    fn content(&self) -> &str {
        match self {
            Post::Published { text } => text,
            Post::Draft { .. } | Post::PendingReview { .. } => "",
        }
    }
}

fn main() {
    let mut post = Post::new();
    post.add_text("salad");
    let post = post.request_review().approve();
    println!("{post:?} -> {:?}", post.content());
    let post = post.approve();
    println!("{post:?} -> {:?}", post.content());
}
```

▶ Run: `cargo run -p patterns-06-state --example s02_post_as_enum`

```text
PendingReview { text: "salad", approvals: 1 } -> ""
Published { text: "salad" } -> "salad"
```

Things to notice:

- **Data moves between states.** `text` is moved from `Draft` into `PendingReview` without a clone, because the transition takes `self` by value and destructures it.
- **State-specific data lives in the variant.** `approvals` exists only while pending. There is no stale counter hanging around on a published post.
- **No allocation, no vtable.** The whole `Post` is one value whose size is the largest variant plus a discriminant (here the discriminant costs no extra space: on a 64-bit target `size_of::<Post>()` is 32, the 24-byte `String` plus the `u8` counter and padding).
- **The transition graph is greppable.** Each method is a table of "from this variant, go to that one".

### Exhaustiveness is the safety net

`content` deliberately lists every non-published variant instead of using `_`. When someone adds a state later, every match that lists variants explicitly becomes a compile error pointing at the code that has to decide what the new state means:

```rust
enum Light { Red, Yellow, Green, FlashingRed }

fn next(l: Light) -> Light {
    match l {
        Light::Red => Light::Green,
        Light::Green => Light::Yellow,
        Light::Yellow => Light::Red,
    }
}

fn main() {
    let _ = next(Light::Red);
    let _ = Light::FlashingRed;
}
```

▶ Must fail with E0004: [snippets/s02_new_variant_non_exhaustive.rs](snippets/s02_new_variant_non_exhaustive.rs)

```text
error[E0004]: non-exhaustive patterns: `Light::FlashingRed` not covered
 --> src/main.rs:4:11
  |
4 |     match l {
  |           ^ pattern `Light::FlashingRed` not covered
```

This is the main reason to prefer enums for a set of states you own. With trait objects, a new state compiles as soon as it implements the trait, and whatever its default methods do is what happens. With an enum, the compiler walks you to every decision point. The corollary: a wildcard arm in a transition function throws that safety net away. Use `_` for "every other event does nothing" only when that is really the rule, and prefer listing states explicitly. A middle ground is matching `(state, event)` pairs with explicit arms for the states and a wildcard only on the event side.

> If the enum comes from another crate and is marked `#[non_exhaustive]`, you are forced to write a wildcard arm, and new upstream variants will land there silently. Library authors use `#[non_exhaustive]` on state or error enums precisely so they can add variants without a breaking change; consumers lose the exhaustiveness check in exchange.

**Quiz:** The author forgot the `Light::` prefix. What happens?

```rust
#[derive(Debug)]
enum Light { Red, Yellow, Green }

fn next(l: Light) -> Light {
    match l {
        Red => Light::Green,
        Green => Light::Yellow,
        Yellow => Light::Red,
    }
}

fn main() {
    println!("{:?}", next(Light::Yellow));
}
```

▶ Must fail with E0170: [snippets/s02_quiz_missing_variant_path.rs](snippets/s02_quiz_missing_variant_path.rs)

- **A.** Prints `Red`
- **B.** Prints `Green`, with an "unreachable pattern" warning
- **C.** error[E0170]: pattern binding `Red` is named the same as one of the variants of the type `Light`

<details>
<summary>Answer</summary>

**C.** error[E0170]: pattern binding `Red` is named the same as one of the variants of the type `Light`

Right. Without the path, `Red` is a fresh binding that matches anything, so the first arm would swallow every state. That would have printed `Green`, which is why the `bindings_with_variant_name` lint is deny-by-default and turns it into E0170. Write `Light::Red`, or `use Light::*;` so the names resolve to the variants.

</details>

**Quiz:** A new variant was added to an enum whose match used a wildcard. What does this print?

```rust
#![allow(dead_code)]
#[derive(Debug, Clone, Copy)]
enum Light { Red, Yellow, Green, FlashingYellow }

fn action(l: Light) -> &'static str {
    match l {
        Light::Green => "go",
        Light::Yellow => "slow down",
        _ => "stop",
    }
}

fn main() {
    println!("{}", action(Light::FlashingYellow));
}
```

▶ Run: `cargo run -p patterns-06-state --example s02_quiz_wildcard_swallows_new_variant`

- **A.** error[E0004]: non-exhaustive patterns
- **B.** Prints `stop`
- **C.** Prints `slow down`

<details>
<summary>Answer</summary>

**B.** Prints `stop`

Right. The wildcard covers it, so the program compiles and a flashing yellow (which means "proceed with caution") is treated as red. Nobody was asked. Listing `Light::Red => "stop"` explicitly instead of `_` would have turned this into an E0004 at the point of decision.

</details>

<a id="s3"></a>

## Transitioning through &mut self

Consuming transitions (`fn approve(self) -> Self`) are the cleanest, but the machine usually lives inside something else: a struct field, a `HashMap` value, a component's state. Then all you have is `&mut`, and the obvious code fails:

```rust
enum Conn {
    Idle,
    Connected { session: String },
    Closed,
}

struct Machine { state: Conn }

impl Machine {
    fn close(&mut self) {
        self.state = match self.state {
            Conn::Connected { session } => {
                println!("closing {session}");
                Conn::Closed
            }
            other => other,
        };
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle };
    m.close();
}
```

▶ Must fail with E0507: [snippets/s03_move_out_of_variant_behind_mut.rs](snippets/s03_move_out_of_variant_behind_mut.rs)

```text
error[E0507]: cannot move out of `self.state.session` as enum variant `Connected` which is behind a mutable reference
  --> src/main.rs:11:28
   |
11 |         self.state = match self.state {
   |                            ^^^^^^^^^^
12 |             Conn::Connected { session } => {
   |                               ------- data moved here
...
16 |             other => other,
   |             ----- ...and here
   |
   = note: move occurs because these variables have types that don't implement the `Copy` trait
help: consider borrowing here
   |
11 |         self.state = match &self.state {
   |                            +
```

Older compilers phrased this as "cannot move out of borrowed content"; the code is the same E0507. The compiler's suggestion (match on `&self.state`) compiles only if you then clone `session`, which is the wrong fix when the point is to move data into the next state. The real fixes all have the same shape: *put something valid in the slot first, then you own the old value*.

```rust
#![allow(dead_code)] // `reason` is only read through Debug
use std::mem;

#[derive(Debug, Default)]
enum Conn {
    #[default]
    Idle,
    Connecting { attempts: u32 },
    Connected { session: String },
    Closed { reason: String },
}

struct Machine {
    state: Conn,
    log: Vec<String>,
}

impl Machine {
    // Fix 1: mem::replace with an explicit placeholder
    fn connect(&mut self) {
        self.state = match mem::replace(&mut self.state, Conn::Idle) {
            Conn::Idle => Conn::Connecting { attempts: 1 },
            Conn::Connecting { attempts } => Conn::Connecting { attempts: attempts + 1 },
            other => other,
        };
    }

    // Fix 2: mem::take puts Default::default() in the slot
    fn established(&mut self, id: &str) {
        self.state = match mem::take(&mut self.state) {
            Conn::Connecting { attempts } => {
                self.log.push(format!("connected after {attempts} attempts"));
                Conn::Connected { session: id.to_string() }
            }
            other => other,
        };
    }

    // No move needed when the variant stays the same: edit in place
    fn rename(&mut self, id: &str) {
        if let Conn::Connected { session } = &mut self.state {
            session.clear();
            session.push_str(id);
        }
    }

    // Fix 3: consume the owner and return it; moving out of an owned value is fine
    fn close(mut self, reason: &str) -> Machine {
        if let Conn::Connected { session } = self.state {
            self.log.push(format!("closing {session}"));
        }
        self.state = Conn::Closed { reason: reason.to_string() };
        self
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle, log: Vec::new() };
    m.connect();
    m.connect();
    m.established("s-1");
    m.rename("s-2");
    let m = m.close("bye");
    println!("{:?}", m.state);
    println!("{:?}", m.log);
}
```

▶ Run: `cargo run -p patterns-06-state --example s03_replace_take_consume`

```text
Closed { reason: "bye" }
["connected after 2 attempts", "closing s-2"]
```

### Choosing among the fixes

- **`mem::replace(&mut slot, placeholder)`** works for any type. You pick the placeholder per call site, which is useful when "what should be here if we panic" differs by transition. It is cheap: a couple of moves (the enum is moved out and the placeholder moved in).
- **`mem::take(&mut slot)`** is `replace(slot, Default::default())`. Derive `Default` on the enum and mark the resting state with `#[default]` (stable since Rust 1.62). It reads best when the state has a natural "empty" variant.
- **`Option<State>` plus `take()`** is what the Book does. Prefer it only when the state type has no sensible placeholder and you cannot add one (a foreign type, or a `Box<dyn State>`). The cost is an `unwrap()` or `expect()` at every read.
- **Consume and return** (`fn close(self) -> Self`, or `fn step(self, ev) -> Self` called as `m = m.step(ev)`) avoids placeholders entirely. It fits builder-like or functional code, but you cannot call it on a value behind `&mut`, so it pushes the problem to the caller.
- **In-place edits** through `if let Variant { field } = &mut self.state` need none of the above. Only a change of variant that carries data along needs ownership.
- **`Copy` states.** If no variant holds owned data, derive `Clone, Copy` and `self.state = match self.state { ... }` just works, because matching copies.

> The placeholder is observable if a transition panics: unwinding leaves whatever `replace` or `take` put in the slot. Choose it deliberately. Some machines add an explicit `Poisoned` variant for this, the same idea as the "panicked" state rustc gives async functions (Section 7) and the poisoning of `std::sync::Mutex`. Prefer the expression form `self.state = match mem::take(..) { arms }`: every arm must produce the next state, so you cannot forget to put one back (see the final quiz for what happens with early returns).

**Quiz:** No variant holds data. What happens?

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase { Init, Running, Done }

struct Job { phase: Phase }

impl Job {
    fn tick(&mut self) {
        self.phase = match self.phase {
            Phase::Init => Phase::Running,
            Phase::Running => Phase::Done,
            Phase::Done => Phase::Done,
        };
    }
}

fn main() {
    let mut j = Job { phase: Phase::Init };
    j.tick();
    j.tick();
    j.tick();
    println!("{:?}", j.phase);
}
```

▶ Run: `cargo run -p patterns-06-state --example s03_quiz_copy_states`

- **A.** error[E0507]: cannot move out of `self.phase`
- **B.** Prints `Done`
- **C.** Prints `Running`

<details>
<summary>Answer</summary>

**B.** Prints `Done`

Right. `Phase` is `Copy`, so `match self.phase` copies the value instead of moving it, and there is no E0507. Three ticks go Init, Running, Done, Done.

</details>

**Quiz:** Someone reaches for `mem::take` on an enum without `Default`. What happens?

```rust
enum Conn { Idle, Connected { session: String }, Closed }

struct Machine { state: Conn }

impl Machine {
    fn close(&mut self) {
        self.state = match std::mem::take(&mut self.state) {
            Conn::Connected { session } => {
                println!("closing {session}");
                Conn::Closed
            }
            other => other,
        };
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle };
    m.close();
}
```

▶ Must fail with E0277: [snippets/s03_quiz_take_needs_default.rs](snippets/s03_quiz_take_needs_default.rs)

- **A.** Compiles and prints nothing
- **B.** error[E0277]: the trait bound `Conn: Default` is not satisfied
- **C.** error[E0507]: cannot move out of `self.state`

<details>
<summary>Answer</summary>

**B.** error[E0277]: the trait bound `Conn: Default` is not satisfied

Right. `mem::take` needs `T: Default` to know what to leave behind. Add `#[derive(Default)]` with `#[default]` on `Idle`, or use `mem::replace(&mut self.state, Conn::Idle)`.

</details>

<a id="s4"></a>

## Event-driven machines

The Post had one method per event. Once events arrive as data (from a socket, a UI, a message queue), it is better to have one entry point: `fn next(self, event: Event) -> Result<State, Error>`. Matching on the `(state, event)` tuple makes the transition table literal: each arm is one row.

```rust
#![allow(dead_code)] // main never sends Kick
#[derive(Debug, Clone, PartialEq)]
enum State {
    Locked { coins: u32 },
    Unlocked,
    Broken,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Event {
    Coin,
    Push,
    Kick,
    Repair,
}

#[derive(Debug, PartialEq)]
struct InvalidTransition {
    from: State,
    event: Event,
}

const PRICE: u32 = 2;

impl State {
    fn next(self, event: Event) -> Result<State, InvalidTransition> {
        match (self, event) {
            (State::Locked { coins }, Event::Coin) if coins + 1 >= PRICE => Ok(State::Unlocked),
            (State::Locked { coins }, Event::Coin) => Ok(State::Locked { coins: coins + 1 }),
            (State::Unlocked, Event::Push) => Ok(State::Locked { coins: 0 }),
            (State::Unlocked, Event::Coin) => Ok(State::Unlocked),
            (State::Broken, Event::Repair) => Ok(State::Locked { coins: 0 }),
            (_, Event::Kick) => Ok(State::Broken),
            (from, event) => Err(InvalidTransition { from, event }),
        }
    }
}

fn main() {
    let events = [Event::Coin, Event::Push, Event::Coin, Event::Coin, Event::Push, Event::Repair];
    let mut state = State::Locked { coins: 0 };
    for ev in events {
        state = match state.next(ev) {
            Ok(next) => {
                println!("ok   {ev:?} -> {next:?}");
                next
            }
            Err(InvalidTransition { from, event }) => {
                println!("skip {event:?} in {from:?}");
                from
            }
        };
    }
}
```

▶ Run: `cargo run -p patterns-06-state --example s04_turnstile_events`

```text
ok   Coin -> Locked { coins: 1 }
skip Push in Locked { coins: 1 }
ok   Coin -> Unlocked
ok   Coin -> Unlocked
ok   Push -> Locked { coins: 0 }
skip Repair in Locked { coins: 0 }
```

### Design points

- **Invalid transitions are values.** The caller decides whether an unexpected event is a bug (propagate with `?`), noise (log and keep the old state), or a protocol violation (close the connection). The trait-object version could only ignore it.
- **Give the state back in the error.** `next` consumes `self`, so an error that dropped it would lose the machine. Returning it inside `InvalidTransition` is the same trick as `Rc::try_unwrap` returning `Err(rc)` or `String::from_utf8` returning the bytes inside its error. The `(from, event)` catch-all binds both by value for exactly this.
- **Guards encode conditions.** `if coins + 1 >= PRICE` picks between two targets for the same `(state, event)` pair. Arms are tried top to bottom, so the guarded arm must come before its unguarded twin.
- **Wildcards on one side only.** `(_, Event::Kick)` means "from any state", which is a real rule. The final `(from, event)` catch-all is what makes this match total; without it, the compiler lists the uncovered pairs, which is a handy way to audit a table.
- **Composes with iterators.** Because `next` has the shape `Fn(State, Event) -> Result<State, E>`, you can replay a script with `events.into_iter().try_fold(start, State::next)`, stopping at the first invalid event.

If you need the machine behind `&mut` (as a field), combine this with Section 3: `self.state = match mem::take(&mut self.state).next(ev) { Ok(s) => s, Err(e) => { ...; e.from } };`.

**Quiz:** What does this print?

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Door { Open, Closed, Locked }

#[derive(Debug, Clone, Copy)]
enum Ev { Open, Close, Lock, Unlock }

fn next(d: Door, e: Ev) -> Result<Door, (Door, Ev)> {
    match (d, e) {
        (Door::Closed, Ev::Open) => Ok(Door::Open),
        (Door::Open, Ev::Close) => Ok(Door::Closed),
        (Door::Closed, Ev::Lock) => Ok(Door::Locked),
        (Door::Locked, Ev::Unlock) => Ok(Door::Closed),
        (d, e) => Err((d, e)),
    }
}

fn main() {
    let script = [Ev::Close, Ev::Lock, Ev::Open, Ev::Unlock];
    let r = script.into_iter().try_fold(Door::Open, next);
    println!("{r:?}");
}
```

▶ Run: `cargo run -p patterns-06-state --example s04_quiz_try_fold_door`

- **A.** `Ok(Closed)`
- **B.** `Err((Locked, Open))`
- **C.** `Ok(Locked)`

<details>
<summary>Answer</summary>

**B.** `Err((Locked, Open))`

Right. Open, Close gives Closed, Lock gives Locked, and then Open on a locked door hits the catch-all. `try_fold` short-circuits on the first `Err`, so `Unlock` is never applied.

</details>

**Quiz:** The guarded arm ended up second. What happens?

```rust
#[derive(Debug)]
enum State { Locked { coins: u32 }, Unlocked }

fn coin(s: State) -> State {
    match s {
        State::Locked { coins } => State::Locked { coins: coins + 1 },
        State::Locked { coins } if coins + 1 >= 2 => State::Unlocked,
        State::Unlocked => State::Unlocked,
    }
}

fn main() {
    let s = coin(coin(coin(State::Locked { coins: 0 })));
    println!("{s:?}");
}
```

▶ Run: `cargo run -p patterns-06-state --example s04_quiz_guard_after_twin`

▶ Compiles with a warning ("unreachable pattern"): [snippets/s04_quiz_guard_after_twin_warns.rs](snippets/s04_quiz_guard_after_twin_warns.rs)

- **A.** Prints `Unlocked`
- **B.** Compiles with an "unreachable pattern" warning and prints `Locked { coins: 3 }`
- **C.** error[E0004]: non-exhaustive patterns

<details>
<summary>Answer</summary>

**B.** Compiles with an "unreachable pattern" warning and prints `Locked { coins: 3 }`

Right. Arms are tried in order and the first one already matches every `Locked`, so the guarded arm can never run. rustc only warns ("unreachable pattern"), which is easy to miss in a big table; consider `#![deny(unreachable_patterns)]` in state-machine modules.

</details>

<a id="s5"></a>

## Trait objects vs enums vs typestate

Rust gives you three encodings of the same idea. They differ in who can add states, when an invalid transition is caught, and what you can do with a value whose state you do not know statically.

- **Trait objects** (`Box<dyn State>`): an *open* set. Any crate can add a state by implementing the trait. Behaviour per state is encapsulated; the transition graph is scattered. Invalid transitions are caught at runtime, usually as no-ops.
- **Enums**: a *closed* set owned by one crate. Data-rich variants, exhaustive matching, transitions in one place, no allocation. Invalid transitions are caught at runtime, ideally returned as values.
- **Typestate**: each state is a distinct type and transitions are methods that consume one type and return another, so an invalid transition is a *compile* error. The state must be known statically, which rules it out for states driven by runtime input. See the [Typestate page](../03-typestate/README.md).

| Question | Trait objects | Enum | Typestate |
|---|---|---|---|
| Who can add a state? | Any crate | Only the defining crate | Only the defining crate |
| Invalid transition caught | Runtime (often silently ignored) | Runtime, as a value you can match | Compile time: the method does not exist |
| New state forces review of all handlers? | No (defaults apply) | Yes, via E0004 | No; a new state type is unreachable until a transition returns it |
| Mixed states in one collection | `Vec<Box<dyn State>>` | `Vec<State>` | Needs an enum or trait object wrapper |
| State decided by runtime input | Yes | Yes | Only by erasing into an enum |
| Cost per transition | Box (unless zero-sized), vtable call | A move and a match | A move; zero-cost |
| Serialize or persist | Awkward (needs a registry of types) | Easy (derive) | Per type; restoring needs an enum anyway |

### The hybrid: an enum of per-state structs

When states grow large, give each one its own struct with its own methods, and use the enum only as the runtime container. The per-state structs form a typestate API for code that knows statically where it is; the enum is for storage and dispatch.

```rust
struct Draft { text: String }
struct Review { text: String, reviewers: Vec<String> }
struct Published { text: String, url: String }

impl Draft {
    fn submit(self, reviewer: &str) -> Review {
        Review { text: self.text, reviewers: vec![reviewer.to_string()] }
    }
}
impl Review {
    fn publish(self, slug: &str) -> Published {
        Published { text: self.text, url: format!("/posts/{slug}") }
    }
}

enum Doc {
    Draft(Draft),
    Review(Review),
    Published(Published),
}

impl Doc {
    fn label(&self) -> String {
        match self {
            Doc::Draft(d) => format!("draft, {} chars", d.text.len()),
            Doc::Review(r) => format!("in review by {}", r.reviewers.join(", ")),
            Doc::Published(p) => format!("live at {} ({} chars)", p.url, p.text.len()),
        }
    }
}

fn main() {
    let review = Draft { text: "hello".into() }.submit("ana");
    let live = Draft { text: "state machines".into() }.submit("bo").publish("sm");
    let docs = vec![
        Doc::Draft(Draft { text: "wip".into() }),
        Doc::Review(review),
        Doc::Published(live),
    ];
    for d in &docs {
        println!("{}", d.label());
    }
}
```

▶ Run: `cargo run -p patterns-06-state --example s05_enum_of_state_structs`

```text
draft, 3 chars
in review by ana
live at /posts/sm (14 chars)
```

When an enum's variants each wrap a type implementing a shared trait, the `enum_dispatch` crate can generate the forwarding `match` for you, giving trait-like ergonomics with enum dispatch. In the async ecosystem you meet small enum state machines constantly: the `futures` crate's `MaybeDone` is an enum with `Future`, `Done` and `Gone` variants, and `std::task::Poll` itself is a two-state enum.

**Quiz:** You are writing a workflow engine. Downstream crates must be able to define their own step states, each with custom behaviour, and the engine drives them without knowing their types. Which encoding fits?

- **A.** Trait objects: `Box<dyn Step>`
- **B.** An enum with one variant per step
- **C.** Typestate

<details>
<summary>Answer</summary>

**A.** Trait objects: `Box<dyn Step>`

Right. The set of states is open: the engine's crate cannot list them, so an enum is impossible and typestate cannot be driven at runtime. This is where the GoF shape earns its keep. Make transitions return values (`Result<Box<dyn Step>, E>`) rather than silent no-ops.

</details>

**Quiz:** A chat server keeps one protocol state per client in a `HashMap<ClientId, _>`. States change as frames arrive, and you want the compiler to flag every handler when you add a new state. Which encoding?

- **A.** Typestate, for compile-time guarantees
- **B.** An enum, transitions as `match (state, frame)`
- **C.** Trait objects, so each state is its own type

<details>
<summary>Answer</summary>

**B.** An enum, transitions as `match (state, frame)`

Right. A map needs one value type, the state is decided by runtime input, and exhaustiveness checking is wanted: all three point to an enum. Typestate could only be stored by erasing it back into an enum anyway.

</details>

<a id="s6"></a>

## Hierarchical and nested states

Real machines have structure. A media player is either stopped or has a track loaded; with a track loaded it is either playing or paused, and both of those have a position. Volume and mute apply in every state. Flattening all of that into one enum multiplies variants. Three tools keep it in check:

- **Data shared by all states goes in an outer struct**, next to a `state` field. Volume is not a state.
- **Data shared by some states goes in a parent variant** that contains a nested enum: `Loaded { track, playback: Playback }`. This is a superstate in statechart terms.
- **Orthogonal concerns get separate fields**, not combined variants. Mute changes independently of play/pause, so it is a `bool` beside the state, not a `PlayingMuted` variant.

```rust
#![allow(dead_code)] // main never sends Stop
#[derive(Debug, Clone, Copy, PartialEq)]
enum Playback {
    Playing { pos: u32 },
    Paused { pos: u32 },
}

#[derive(Debug, Clone, PartialEq)]
enum PlayerState {
    Stopped,
    Loaded { track: String, playback: Playback },
}

enum Cmd {
    Load(String),
    PlayPause,
    Tick,
    Stop,
    Mute,
}

struct Player {
    volume: u8,
    muted: bool,
    state: PlayerState,
}

impl Playback {
    // inner machine: only knows about play/pause/tick
    fn step(self, cmd: &Cmd) -> Playback {
        match (self, cmd) {
            (Playback::Paused { pos }, Cmd::PlayPause) => Playback::Playing { pos },
            (Playback::Playing { pos }, Cmd::PlayPause) => Playback::Paused { pos },
            (Playback::Playing { pos }, Cmd::Tick) => Playback::Playing { pos: pos + 1 },
            (other, _) => other,
        }
    }
}

impl Player {
    fn handle(&mut self, cmd: Cmd) {
        match cmd {
            // handled the same way in every state
            Cmd::Mute => self.muted = !self.muted,
            Cmd::Stop => self.state = PlayerState::Stopped,
            Cmd::Load(track) => {
                self.state = PlayerState::Loaded { track, playback: Playback::Paused { pos: 0 } };
            }
            // delegated to the nested machine, if there is one
            Cmd::PlayPause | Cmd::Tick => {
                if let PlayerState::Loaded { playback, .. } = &mut self.state {
                    *playback = playback.step(&cmd);
                }
            }
        }
    }
}

fn main() {
    let mut p = Player { volume: 5, muted: false, state: PlayerState::Stopped };
    let cmds = [
        Cmd::PlayPause, // ignored: nothing loaded
        Cmd::Load("intro.ogg".to_string()),
        Cmd::PlayPause,
        Cmd::Tick,
        Cmd::Tick,
        Cmd::Mute,
        Cmd::PlayPause,
    ];
    for c in cmds {
        p.handle(c);
    }
    println!("{:?} muted={} volume={}", p.state, p.muted, p.volume);
}
```

▶ Run: `cargo run -p patterns-06-state --example s06_nested_player`

```text
Loaded { track: "intro.ogg", playback: Paused { pos: 2 } } muted=true volume=5
```

Here the outer level handles global commands first and delegates the rest. A UML statechart does the opposite (offer the event to the innermost state, bubble up to the parent if unhandled), and that is just as easy to express: let the inner `step` return `Option<Playback>` or a "not handled" marker and fall through to the outer match when it declines. Pick one order and document it; mixing them is how events get handled twice.

Note also `*playback = playback.step(&cmd)`: `Playback` is `Copy`, so the nested machine transitions in place through a `&mut` borrow with no `mem::take`. Keeping the inner enum small and `Copy` (positions, counters, flags) while the outer variant owns the heavy data (`track`) is a pattern worth copying.

### What state explosion looks like

```rust
// Don't: every orthogonal flag doubles the variants
enum FlatPlayer {
    Stopped,
    StoppedMuted,
    Playing { track: String, pos: u32 },
    PlayingMuted { track: String, pos: u32 },
    Paused { track: String, pos: u32 },
    PausedMuted { track: String, pos: u32 },
    // add shuffle on/off and this becomes 12 variants
}
```

▶ Run: `cargo run -p patterns-06-state --example s06_state_explosion`

Every handler now has to preserve "mutedness" across transitions by hand, and `track` is repeated four times. The rule of thumb: a set of variants should be *mutually exclusive* facts. Things that vary independently are separate fields (or separate small machines). Things that share data under a common condition become a parent variant with a nested enum.

**Quiz:** Does this or-pattern across nested variants compile, and what does it print?

```rust
#![allow(dead_code)]
#[derive(Debug)]
enum Playback { Playing { pos: u32 }, Paused { pos: u32 } }

#[derive(Debug)]
enum PlayerState { Stopped, Loaded { track: String, playback: Playback } }

fn position(s: &PlayerState) -> Option<u32> {
    match s {
        PlayerState::Loaded {
            playback: Playback::Playing { pos } | Playback::Paused { pos },
            ..
        } => Some(*pos),
        PlayerState::Stopped => None,
    }
}

fn main() {
    let states = [
        PlayerState::Stopped,
        PlayerState::Loaded { track: "a".into(), playback: Playback::Playing { pos: 3 } },
        PlayerState::Loaded { track: "b".into(), playback: Playback::Paused { pos: 7 } },
    ];
    let v: Vec<_> = states.iter().map(position).collect();
    println!("{v:?}");
}
```

▶ Run: `cargo run -p patterns-06-state --example s06_quiz_nested_or_pattern`

- **A.** Compile error: a binding cannot appear in both alternatives of an or-pattern
- **B.** Prints `[None, Some(3), Some(7)]`
- **C.** Prints `[None, Some(3), None]`

<details>
<summary>Answer</summary>

**B.** Prints `[None, Some(3), Some(7)]`

Right. Nested or-patterns are allowed as long as every alternative binds the same names with the same types, and here both bind `pos: &u32`. This is how you ask a question of a superstate ("where are we in the track?") without caring which substate you are in.

</details>

<a id="s7"></a>

## Async functions and iterators: state machines rustc writes for you

An `async fn` does not run when called. It returns an anonymous type implementing `Future`, and that type is a state machine generated by the compiler. Conceptually it is an enum: one variant for "not started yet" holding the arguments, one variant per `.await` point holding the locals that are still needed after that point (plus the sub-future being awaited), and terminal variants for "returned" and "panicked". In rustc's internals these are called `Unresumed`, `Suspend0`, `Suspend1` and so on, `Returned` and `Panicked`. Each call to `poll` runs the body from the current suspension point to the next one and records the new variant. Polling a finished one panics with "`async fn` resumed after completion".

The practical consequence is size: a future must store every local that is *live across* an await. Locals that die before the first await cost nothing.

**Quiz:** Both functions create a 1 KiB array. Which statement about the sizes printed is true?

```rust
use std::future::ready;
use std::mem::size_of_val;

async fn held() -> u8 {
    let buf = [7u8; 1024];
    ready(()).await;
    buf[0] // buf is used after the await
}

async fn dropped() -> u8 {
    let first = {
        let buf = [7u8; 1024];
        buf[0]
    }; // buf is gone before the await
    ready(()).await;
    first
}

fn main() {
    println!("held: {} bytes", size_of_val(&held()));
    println!("dropped: {} bytes", size_of_val(&dropped()));
}
```

▶ Run: `cargo run -p patterns-06-state --example s07_quiz_future_sizes`

- **A.** Both are over 1024 bytes: every local of an async fn is stored in the future
- **B.** `held` is over 1024 bytes, `dropped` is a few bytes
- **C.** Both are a few bytes: arrays live on the stack of whoever calls `poll`

<details>
<summary>Answer</summary>

**B.** `held` is over 1024 bytes, `dropped` is a few bytes

Right. With rustc 1.97 it prints `held: 1026 bytes` and `dropped: 3 bytes`. Only state that survives a suspension point has to live in the future; `dropped` keeps just a `u8`, the awaited `Ready` future and the discriminant. The exact numbers are an implementation detail, but the "live across await" rule is the thing to remember.

</details>

Two more measurements worth knowing. An async fn with no await at all is just a discriminant, and an argument can be stored twice, once in the unresumed state and once as a local that lives across the await, because rustc does not currently overlap those two slots:

```rust
use std::future::ready;
use std::mem::size_of_val;

async fn no_await() -> u8 {
    let buf = [7u8; 1024];
    buf[0]
}

async fn big_arg(x: [u8; 256]) -> u8 {
    ready(()).await;
    x[0]
}

fn main() {
    println!("no_await: {}", size_of_val(&no_await()));
    println!("big_arg: {}", size_of_val(&big_arg([0; 256])));
}
```

▶ Run: `cargo run -p patterns-06-state --example s07_future_size_edge_cases`

```text
no_await: 1
big_arg: 514
```

Futures nest by value, so an outer future that awaits `held()` contains it, and so on up to the task. Deep call chains with big locals produce big futures that get moved around (into `spawn`, into a `select!`), which is why Clippy has a `large_futures` lint and why `Box::pin(fut).await` is the usual fix for one oversized branch.

### Writing the state machine by hand

Here is roughly what the compiler produces for `async fn add_later(a: u32, b: u32) -> u32 { YieldOnce.await; a + b }`, written out as an explicit enum. Because every field is `Unpin`, the enum is `Unpin` and we can use `&mut *self` and `mem::replace` (Section 3) safely. Compiler-generated futures can hold borrows of their own locals across awaits, which is why they are not `Unpin` and need `Pin` in the first place.

```rust
use std::future::Future;
use std::mem;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

// A leaf future: Pending once (after asking to be woken), then Ready.
struct YieldOnce {
    yielded: bool,
}

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

enum AddLater {
    Unresumed { a: u32, b: u32 },
    Suspend0 { a: u32, b: u32, inner: YieldOnce },
    Returned,
}

impl Future for AddLater {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        loop {
            match mem::replace(&mut *self, AddLater::Returned) {
                AddLater::Unresumed { a, b } => {
                    *self = AddLater::Suspend0 { a, b, inner: YieldOnce { yielded: false } };
                }
                AddLater::Suspend0 { a, b, mut inner } => match Pin::new(&mut inner).poll(cx) {
                    Poll::Ready(()) => return Poll::Ready(a + b),
                    Poll::Pending => {
                        *self = AddLater::Suspend0 { a, b, inner };
                        return Poll::Pending;
                    }
                },
                AddLater::Returned => panic!("AddLater polled after completion"),
            }
        }
    }
}

async fn add_later(a: u32, b: u32) -> u32 {
    YieldOnce { yielded: false }.await;
    a + b
}

// Minimal executor: poll in a loop with a waker that does nothing.
fn block_on<F: Future>(fut: F) -> (F::Output, u32) {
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
    println!("{:?}", block_on(AddLater::Unresumed { a: 2, b: 3 }));
    println!("{:?}", block_on(add_later(2, 3)));
}
```

▶ Run: `cargo run -p patterns-06-state --example s07_hand_written_future`

```text
(5, 2)
(5, 2)
```

Same result, same number of polls. The `loop` lets one `poll` call run through several states without returning, just as the generated code runs straight through until it actually hits a `Pending`. `Waker::noop()` (stable since Rust 1.85) makes a busy-polling test executor possible with std alone; a real executor parks until `wake` is called.

### Iterators are state machines too

An `Iterator` is a machine with one event (`next`) and one output per step. Writing it by hand means a struct whose fields are the state:

```rust
struct Fib {
    a: u64,
    b: u64,
}

impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.a;
        (self.a, self.b) = (self.b, self.a + self.b);
        Some(out)
    }
}

fn main() {
    let by_hand: Vec<u64> = Fib { a: 0, b: 1 }.take(8).collect();

    // the same machine with the state captured by a closure
    let (mut a, mut b) = (0u64, 1u64);
    let closure: Vec<u64> = std::iter::from_fn(move || {
        let out = a;
        (a, b) = (b, a + b);
        Some(out)
    })
    .take(8)
    .collect();

    // when the next state depends only on the previous item
    let doubling: Vec<u32> = std::iter::successors(Some(1u32), |&n| n.checked_mul(2))
        .take(6)
        .collect();

    println!("{by_hand:?}");
    println!("{closure:?}");
    println!("{doubling:?}");
}
```

▶ Run: `cargo run -p patterns-06-state --example s07_iterator_state_machines`

```text
[0, 1, 1, 2, 3, 5, 8, 13]
[0, 1, 1, 2, 3, 5, 8, 13]
[1, 2, 4, 8, 16, 32]
```

Trade-offs: a named struct can be stored in another struct, given extra methods, and implement `DoubleEndedIterator`, `ExactSizeIterator` or `FusedIterator`. A `from_fn` closure is quicker to write but its type is unnameable (return it as `impl Iterator`), and it promises nothing after the first `None`: nothing stops it from yielding again, which is what `.fuse()` guards against. Generator blocks (`gen { ... }`) would let the compiler build iterator state machines the way it builds futures; the 2024 edition reserves the `gen` keyword, but on rustc 1.97 they are still unstable (E0658, "gen blocks are experimental").

**Quiz:** The closure's state is an `Option`: `Some(n)` means running, `None` means finished. What does this print?

```rust
fn main() {
    let mut next = Some(6u32);
    let seq: Vec<u32> = std::iter::from_fn(|| {
        let cur = next?;
        next = match cur {
            1 => None,
            n if n % 2 == 0 => Some(n / 2),
            n => Some(3 * n + 1),
        };
        Some(cur)
    })
    .collect();
    println!("{seq:?}");
}
```

▶ Run: `cargo run -p patterns-06-state --example s07_quiz_from_fn_option_state`

- **A.** `[6, 3, 10, 5, 16, 8, 4, 2]`
- **B.** `[6, 3, 10, 5, 16, 8, 4, 2, 1]`
- **C.** It never terminates

<details>
<summary>Answer</summary>

**B.** `[6, 3, 10, 5, 16, 8, 4, 2, 1]`

Right. When `cur` is 1 the state moves to `None` but 1 itself is still yielded. On the following call `next?` returns `None` from the closure, ending the iterator. Emitting output and computing the next state in the same step is the essence of a Mealy-style machine.

</details>

<a id="s8"></a>

## Testing and debugging state machines

State machines are unusually pleasant to test because a transition is a pure function: `(State, Event) -> Result<State, Error>`. Three habits make that pay off.

### 1. Derive `Debug`, `Clone` and `PartialEq` on states, events and errors

`assert_eq!` needs both `PartialEq` (to compare) and `Debug` (to print on failure). `Clone` lets a test keep the "from" state for its failure message. Deriving these on a state enum costs nothing at runtime unless you call them.

### 2. Table-driven transition tests

```rust
#[derive(Debug, Clone, PartialEq)]
enum State { Locked { coins: u32 }, Unlocked, Broken }

#[derive(Debug, Clone, Copy, PartialEq)]
enum Event { Coin, Push, Kick, Repair }

#[derive(Debug, PartialEq)]
struct Invalid { from: State, event: Event }

impl State {
    fn next(self, event: Event) -> Result<State, Invalid> {
        match (self, event) {
            (State::Locked { coins }, Event::Coin) if coins + 1 >= 2 => Ok(State::Unlocked),
            (State::Locked { coins }, Event::Coin) => Ok(State::Locked { coins: coins + 1 }),
            (State::Unlocked, Event::Push) => Ok(State::Locked { coins: 0 }),
            (State::Unlocked, Event::Coin) => Ok(State::Unlocked),
            (State::Broken, Event::Repair) => Ok(State::Locked { coins: 0 }),
            (_, Event::Kick) => Ok(State::Broken),
            (from, event) => Err(Invalid { from, event }),
        }
    }
}

// In a crate this is a #[test] fn inside #[cfg(test)] mod tests.
fn transition_table() {
    use Event::*;
    let locked0 = State::Locked { coins: 0 };
    let cases = [
        (locked0.clone(), Coin, Ok(State::Locked { coins: 1 })),
        (State::Locked { coins: 1 }, Coin, Ok(State::Unlocked)),
        (State::Unlocked, Push, Ok(locked0.clone())),
        (State::Unlocked, Kick, Ok(State::Broken)),
        (State::Broken, Repair, Ok(locked0.clone())),
        (locked0.clone(), Push, Err(Invalid { from: locked0.clone(), event: Push })),
        (State::Broken, Coin, Err(Invalid { from: State::Broken, event: Coin })),
    ];
    let n = cases.len();
    for (from, event, want) in cases {
        let got = from.clone().next(event);
        assert_eq!(got, want, "from {from:?} on {event:?}");
    }
    println!("{n} transitions ok");
}

fn main() {
    transition_table();
}
```

▶ Run: `cargo run -p patterns-06-state --example s08_table_driven_tests`

```text
7 transitions ok
```

Each row reads like a line of a state diagram, a failure message names the exact edge, and adding a state means adding rows. For exhaustive coverage of small machines you can go further: put every state and every event in arrays and loop over the full cross product, asserting invariants (for example "`Kick` always leads to `Broken`") rather than specific targets. Property-testing crates such as `proptest` extend this to random event sequences checked against a simpler model.

### 3. Log transitions at one choke point

If every transition goes through one method, that method is the place to log, count, or trace:

```rust
#![allow(dead_code)] // `peer` is only read through Debug
use std::mem::{self, discriminant};

#[derive(Debug, Default)]
enum Conn {
    #[default]
    Idle,
    Connecting { attempt: u32 },
    Connected { peer: String },
}

#[derive(Debug)]
enum Ev { Dial, Accept(String), Drop }

struct Machine { state: Conn, changes: u32 }

impl Machine {
    fn handle(&mut self, ev: Ev) {
        let before = format!("{:?}", self.state);
        let old = mem::take(&mut self.state);
        let old_kind = discriminant(&old);
        self.state = match (old, ev) {
            (Conn::Idle, Ev::Dial) => Conn::Connecting { attempt: 1 },
            (Conn::Connecting { attempt }, Ev::Dial) => Conn::Connecting { attempt: attempt + 1 },
            (Conn::Connecting { .. }, Ev::Accept(peer)) => Conn::Connected { peer },
            (_, Ev::Drop) => Conn::Idle,
            (s, ev) => {
                println!("  ignored {ev:?} in {s:?}");
                s
            }
        };
        if discriminant(&self.state) != old_kind {
            self.changes += 1;
            println!("{before} => {:?}", self.state);
        }
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle, changes: 0 };
    for ev in [Ev::Dial, Ev::Dial, Ev::Accept("10.0.0.7".into()), Ev::Dial, Ev::Drop] {
        m.handle(ev);
    }
    println!("{} state changes", m.changes);
}
```

▶ Run: `cargo run -p patterns-06-state --example s08_log_at_choke_point`

```text
Idle => Connecting { attempt: 1 }
Connecting { attempt: 2 } => Connected { peer: "10.0.0.7" }
  ignored Dial in Connected { peer: "10.0.0.7" }
Connected { peer: "10.0.0.7" } => Idle
3 state changes
```

`std::mem::discriminant` compares which variant two values are, ignoring their fields and without requiring `PartialEq`, so the log shows variant changes and stays quiet for "attempt 1 to attempt 2". In a real service the `println!` becomes a `tracing` event or a metrics counter keyed by from/to variant.

### Make illegal states unrepresentable

The strongest test is the one you do not need to write. Compare:

```rust
struct Socket;

// Before: 2 x 2 x 2 combinations of the "state" fields, most of them nonsense.
// connected == true with socket == None? last_error while connected?
struct ConnFlags {
    connected: bool,
    socket: Option<Socket>,
    last_error: Option<String>,
    retries: u32,
}

// After: each variant carries exactly what is valid in it.
enum ConnState {
    Disconnected { retries: u32, last_error: Option<String> },
    Connected { socket: Socket },
}

impl ConnState {
    fn socket(&self) -> Option<&Socket> {
        match self {
            ConnState::Connected { socket } => Some(socket),
            ConnState::Disconnected { .. } => None,
        }
    }
}
```

▶ Run: `cargo run -p patterns-06-state --example s08_illegal_states_unrepresentable`

With the flags version, every method has to re-check that `connected` and `socket.is_some()` agree, and tests have to cover the combinations that "can't happen". With the enum, a connected state without a socket cannot be constructed, so there is nothing to test. When you find yourself writing `bool` plus `Option` plus a comment explaining which combinations are legal, that is an enum waiting to be extracted.

**Quiz:** A test compares two states. What happens?

```rust
#[derive(PartialEq)]
enum S { A, B }

fn main() {
    assert_eq!(S::A, S::B);
}
```

▶ Must fail with E0277: [snippets/s08_quiz_assert_eq_needs_debug.rs](snippets/s08_quiz_assert_eq_needs_debug.rs)

- **A.** Panics: assertion `left == right` failed
- **B.** error[E0277]: `S` doesn't implement `Debug`
- **C.** error[E0369]: binary operation `==` cannot be applied to type `S`

<details>
<summary>Answer</summary>

**B.** error[E0277]: `S` doesn't implement `Debug`

Right. `assert_eq!` formats both sides with `{:?}` when it fails, so it requires `Debug` even though this comparison would fail at runtime anyway. Derive `Debug` and `PartialEq` together on state types.

</details>

**Quiz:** What does this print?

```rust
#![allow(dead_code)]
use std::mem::discriminant;

enum S { Locked { coins: u32 }, Unlocked }

fn main() {
    let a = S::Locked { coins: 1 };
    let b = S::Locked { coins: 5 };
    let c = S::Unlocked;
    println!("{} {}", discriminant(&a) == discriminant(&b), discriminant(&a) == discriminant(&c));
}
```

▶ Run: `cargo run -p patterns-06-state --example s08_quiz_discriminant`

- **A.** Compile error: `S` does not implement `PartialEq`
- **B.** `false false`
- **C.** `true false`

<details>
<summary>Answer</summary>

**C.** `true false`

Right. `discriminant` returns a `Discriminant<S>`, which implements `PartialEq` and `Hash` for any `S`. Two `Locked` values have the same discriminant regardless of `coins`, so it is a cheap "same state, ignoring data" check and a good `HashMap` key for per-state counters.

</details>

<a id="s9"></a>

## Exercises

The exercises are real code. Each one is a module in [`src/exercises.rs`](src/exercises.rs) with `todo!()` bodies; [`tests/exercises.rs`](tests/exercises.rs) holds the tests.

- Work in `src/exercises.rs` and check with `cargo test -p patterns-06-state` (all exercise tests fail until you fill in the stubs).
- Reference solutions are in [`src/solutions.rs`](src/solutions.rs): `cargo test -p patterns-06-state --features solutions` runs the same tests against them.

### 1. Traffic light [Level 1]

Write `enum Light { Red, Green, Yellow }` with `fn next(self) -> Light` (Red to Green to Yellow to Red) and `fn seconds(&self) -> u32` (30, 25, 5). Then write `fn schedule(start: Light, steps: usize) -> Vec<(Light, u32)>` that returns each state visited with its duration, starting with `start`. Use no wildcard arms.

Work in module `ex1_traffic_light` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Derive `Debug, Clone, Copy, PartialEq` so the light can be copied into the vector and compared in assertions. A `for` loop that pushes and then advances with `l = l.next()` is enough; `std::iter::successors` is a fun alternative.

</details>

<details>
<summary>Show solution</summary>

This is module `ex1_traffic_light` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex1_traffic_light` in src/solutions.rs, which `cargo test -p patterns-06-state --features solutions` checks -->
```rust
/// The three lights, in the order Red, Green, Yellow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    /// Red to Green to Yellow to Red. No wildcard arms.
    pub fn next(self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }

    /// How long the light stays on: Red 30, Green 25, Yellow 5.
    pub fn seconds(&self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Yellow => 5,
        }
    }
}

/// Each state visited, with its duration, starting with `start`.
pub fn schedule(start: Light, steps: usize) -> Vec<(Light, u32)> {
    std::iter::successors(Some(start), |l| Some(l.next()))
        .take(steps)
        .map(|l| (l, l.seconds()))
        .collect()
}
```

Because there are no wildcards, adding `FlashingRed` would make both `next` and `seconds` fail with E0004 until you decide what it means. `successors` is itself a tiny state machine driver: the closure is the transition function.

</details>

### 2. Vending machine with rejected events [Level 2]

States: `Idle`, `HasMoney { cents: u32 }`, `Vending { change: u32 }`. Events: `Insert(u32)`, `Select { price: u32 }`, `Take`, `Cancel`. Implement `fn next(self, ev: Event) -> Result<State, Rejected>` where `Rejected { state: State, event: Event }` gives the unchanged state back. Rules: inserting money from Idle or HasMoney adds to the balance; selecting with enough money goes to Vending with the change; selecting without enough money is rejected; Cancel from HasMoney returns to Idle; Take from Vending returns to Idle. Everything else is rejected. Replay a script with `try_fold`. The module also has `fn replay(start: State, script: &[Event]) -> Result<State, Rejected>` for the `try_fold` replay.

Work in module `ex2_vending` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Match on `(self, ev)`. Use a guard `if cents >= price` on one arm and let the insufficient case fall through to the final `(state, event) => Err(Rejected { state, event })` catch-all. Derive `PartialEq` and `Debug` on all three types so `Result`s can be compared.

</details>

<details>
<summary>Show solution</summary>

This is module `ex2_vending` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex2_vending` in src/solutions.rs, which `cargo test -p patterns-06-state --features solutions` checks -->
```rust
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    HasMoney { cents: u32 },
    Vending { change: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Insert(u32),
    Select { price: u32 },
    Take,
    Cancel,
}

/// A rejected event, with the unchanged state handed back.
#[derive(Debug, PartialEq)]
pub struct Rejected {
    pub state: State,
    pub event: Event,
}

impl State {
    /// One transition. Invalid events give the state back inside `Rejected`.
    pub fn next(self, ev: Event) -> Result<State, Rejected> {
        match (self, ev) {
            (State::Idle, Event::Insert(c)) => Ok(State::HasMoney { cents: c }),
            (State::HasMoney { cents }, Event::Insert(c)) => {
                Ok(State::HasMoney { cents: cents + c })
            }
            (State::HasMoney { cents }, Event::Select { price }) if cents >= price => {
                Ok(State::Vending {
                    change: cents - price,
                })
            }
            (State::HasMoney { .. }, Event::Cancel) => Ok(State::Idle),
            (State::Vending { .. }, Event::Take) => Ok(State::Idle),
            (state, event) => Err(Rejected { state, event }),
        }
    }
}

/// Replay a script from `start` with `try_fold`, stopping at the first rejected event.
pub fn replay(start: State, script: &[Event]) -> Result<State, Rejected> {
    script.iter().copied().try_fold(start, State::next)
}
```

In the `recovering_from_rejections` test, the rejected `Cancel` while vending and the rejected `Take` while idle both hand the state back, so the loop can carry on. The guard plus catch-all means "not enough money" needs no arm of its own; if you want a distinct error for it, add an arm before the catch-all that returns a richer error type.

</details>

### 3. Download job through &mut self [Level 3]

A `Job { state: Dl, retries: u32 }` holds `enum Dl { Queued { url: String }, Running { url: String, bytes: u64 }, Done { url: String, bytes: u64 }, Failed { url: String, error: String } }`. Implement `fn on(&mut self, p: Progress)` for `enum Progress { Start, Chunk(u64), Finish, Error(String), Retry }`: Start moves Queued to Running at 0 bytes, Chunk adds bytes while Running, Finish moves Running to Done, Error moves Running to Failed, Retry moves Failed back to Queued and increments `retries`. Other combinations leave the state alone. The `url` must be moved between states, never cloned. `Job::new(url)` is provided and builds a queued job.

Work in module `ex3_download` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

`Dl` has no natural default, so use `mem::replace(&mut self.state, placeholder)` or add a `Poisoned` variant marked `#[default]` and use `mem::take`. Write it as `self.state = match (mem::take(&mut self.state), p) { ... }` so every arm must produce a state. Incrementing `retries` inside an arm is fine: the match scrutinee no longer borrows `self.state`.

</details>

<details>
<summary>Show solution</summary>

This is module `ex3_download` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex3_download` in src/solutions.rs, which `cargo test -p patterns-06-state --features solutions` checks -->
```rust
use std::mem;

#[derive(Debug, Default, PartialEq)]
pub enum Dl {
    Queued {
        url: String,
    },
    Running {
        url: String,
        bytes: u64,
    },
    Done {
        url: String,
        bytes: u64,
    },
    Failed {
        url: String,
        error: String,
    },
    /// Only visible if a transition panics (the `mem::take` placeholder).
    #[default]
    Poisoned,
}

#[derive(Debug)]
pub enum Progress {
    Start,
    Chunk(u64),
    Finish,
    Error(String),
    Retry,
}

#[derive(Debug)]
pub struct Job {
    pub state: Dl,
    pub retries: u32,
}

impl Job {
    /// A queued job with no retries yet.
    pub fn new(url: &str) -> Job {
        Job {
            state: Dl::Queued {
                url: url.to_string(),
            },
            retries: 0,
        }
    }

    /// Apply one progress event. The `url` is moved between states, never cloned.
    pub fn on(&mut self, p: Progress) {
        self.state = match (mem::take(&mut self.state), p) {
            (Dl::Queued { url }, Progress::Start) => Dl::Running { url, bytes: 0 },
            (Dl::Running { url, bytes }, Progress::Chunk(n)) => Dl::Running {
                url,
                bytes: bytes + n,
            },
            (Dl::Running { url, bytes }, Progress::Finish) => Dl::Done { url, bytes },
            (Dl::Running { url, .. }, Progress::Error(error)) => Dl::Failed { url, error },
            (Dl::Failed { url, .. }, Progress::Retry) => {
                self.retries += 1;
                Dl::Queued { url }
            }
            (unchanged, _) => unchanged,
        };
    }
}
```

`mem::take` moves the real state out and leaves `Poisoned`, so every arm owns its `url` and can move it onward. The expression form guarantees the slot is refilled on every non-panicking path. Note that the progress bytes from the failed attempt are dropped on retry, because `Queued` has no field for them: the type decides what survives a transition.

</details>

### 4. Hand-written future: two awaits in sequence [Level 4]

Given the leaf future `Delay { remaining: u32, value: u32 }` (returns `Pending` `remaining` times, waking itself each time, then `Ready(value)`), write an enum `Chain` implementing `Future<Output = u32>` that behaves like

<!-- not checked: uses `Delay` from the exercise; the same function is `chain()` in src/solutions.rs, run by the tests -->
```rust
async fn chain() -> u32 {
    let a = Delay::new(2, 3).await;
    let b = Delay::new(1, a + 4).await;
    a * b
}
```

Show with a counting `block_on` (built on `Waker::noop()`) that your `Chain` and the real `async fn` produce the same output in the same number of polls, and that `Chain` panics if polled after completion. `Delay` is provided. In the crate, `Chain`, `chain` and `block_on` are all yours to write; the tests compare them.

Work in module `ex4_chain` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Variants: `Start`, `First { fut: Delay }`, `Second { a: u32, fut: Delay }`, `Done`. In `poll`, loop over `mem::replace(&mut *self, Chain::Done)`; on `Pending`, put the variant back and return. `Delay` only has `u32` fields, so it and `Chain` are `Unpin` and `Pin::new(&mut fut).poll(cx)` works. The panic message must contain "polled after completion": the test uses `#[should_panic(expected = "polled after completion")]`. (Outside a test, `std::panic::catch_unwind` checks a panic, and `std::panic::set_hook(Box::new(|_| {}))` silences its message.)

</details>

<details>
<summary>Show solution</summary>

This is module `ex4_chain` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex4_chain` in src/solutions.rs, which `cargo test -p patterns-06-state --features solutions` checks -->
```rust
use std::future::Future;
use std::mem;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// Leaf future: `Pending` `remaining` times (waking itself each time), then `Ready(value)`.
pub struct Delay {
    remaining: u32,
    value: u32,
}

impl Delay {
    pub fn new(remaining: u32, value: u32) -> Self {
        Delay { remaining, value }
    }
}

impl Future for Delay {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.remaining == 0 {
            Poll::Ready(self.value)
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// The state machine of `chain()`, written by hand.
pub enum Chain {
    Start,
    First { fut: Delay },
    Second { a: u32, fut: Delay },
    Done,
}

impl Future for Chain {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        loop {
            match mem::replace(&mut *self, Chain::Done) {
                Chain::Start => {
                    *self = Chain::First {
                        fut: Delay::new(2, 3),
                    }
                }
                Chain::First { mut fut } => match Pin::new(&mut fut).poll(cx) {
                    Poll::Ready(a) => {
                        *self = Chain::Second {
                            a,
                            fut: Delay::new(1, a + 4),
                        }
                    }
                    Poll::Pending => {
                        *self = Chain::First { fut };
                        return Poll::Pending;
                    }
                },
                Chain::Second { a, mut fut } => match Pin::new(&mut fut).poll(cx) {
                    Poll::Ready(b) => return Poll::Ready(a * b),
                    Poll::Pending => {
                        *self = Chain::Second { a, fut };
                        return Poll::Pending;
                    }
                },
                Chain::Done => panic!("Chain polled after completion"),
            }
        }
    }
}

/// The compiler-generated version, for comparison.
pub async fn chain() -> u32 {
    let a = Delay::new(2, 3).await;
    let b = Delay::new(1, a + 4).await;
    a * b
}

/// Busy-poll `fut` to completion with `Waker::noop()`.
/// Returns the output and how many times `poll` was called.
pub fn block_on<F: Future>(fut: F) -> (F::Output, u32) {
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
```

Four polls: two `Pending`s from the first delay, then the first delay completes and the loop immediately polls the second delay in the same call (one `Pending`), and the fourth poll finishes. The generated future does exactly the same, because it also runs straight through until a child returns `Pending`. The `Done` placeholder doubles as the "returned" state, which is how a finished future can detect being polled again.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **GoF State in Rust** is `Box<dyn State>` with `self: Box<Self>` transitions. It fits an open set of states; it costs an `Option` take dance, duplicated no-op defaults, scattered transitions and silent invalid events.
- **Enums are the default** for states you own: per-state data in variants, transitions as `match`, no allocation, and E0004 when a new state is not handled. Avoid `_` on the state side of a match.
- **Behind `&mut`**, moving data out of the current variant is E0507. Fix with `mem::replace`, `mem::take` plus `#[derive(Default)]`/`#[default]`, `Option::take`, consuming `self`, or `Copy` states. Prefer `self.state = match mem::take(..) { .. }`.
- **Event-driven**: `fn next(self, ev) -> Result<State, E>` over `match (state, ev)`; guards before their unguarded twin; return the state inside the error; replay with `try_fold`.
- **Typestate** moves invalid transitions to compile time but needs statically known states; an enum of per-state structs bridges the two.
- **Hierarchy**: shared data in an outer struct, shared-by-some data in a parent variant with a nested enum, orthogonal flags as separate fields.
- **Async fns** compile to state machines that store only what is live across an await; check `size_of_val` and `Box::pin` large branches. **Iterators** are one-event machines: a named struct for reusable ones, `from_fn`/`successors` for quick ones.
- **Testing**: derive `Debug, Clone, PartialEq`; table-driven `(from, event, expected)` rows; one choke point for logging; `mem::discriminant` for "same variant"; replace `bool` plus `Option` with an enum.

| Situation | Reach for | Why |
|---|---|---|
| Fixed set of states, data per state | `enum State { A { .. }, B { .. } }` | Exhaustive matching, no allocation, data lives where it is valid |
| Other crates add states | `Box<dyn State>`, `self: Box<Self>` | Open set; only trait objects allow it |
| Misuse must not compile | Typestate | The invalid method does not exist on that type |
| Change variant through `&mut self` | `self.s = match mem::take(&mut self.s) { .. }` | Owns the old state; every arm must refill the slot |
| No natural default state | `mem::replace(&mut s, Placeholder)` or a `Poisoned` variant | Explicit about what is left if a transition panics |
| Events arrive as data | `match (state, event)` returning `Result` | The table is the code; invalid events are values |
| Same edge, different targets | Match guard, placed first | Arms are tried top to bottom |
| Flags multiplying variants | Outer struct fields plus nested enums | Avoids state explosion |
| Future is unexpectedly large | `size_of_val`, drop locals before `.await`, `Box::pin` | Locals live across awaits are stored inline |
| Log only real state changes | `std::mem::discriminant` | Compares variants without `PartialEq` |

**Quiz:** This machine uses the statement form of `mem::replace` with a `Poisoned` placeholder. What does it print?

```rust
#[derive(Debug)]
enum Upload {
    Idle,
    Sending { sent: u32 },
    Done,
    Poisoned,
}

impl Upload {
    fn chunk(&mut self, n: u32) {
        match std::mem::replace(self, Upload::Poisoned) {
            Upload::Idle => *self = Upload::Sending { sent: n },
            Upload::Sending { sent } if sent + n >= 10 => *self = Upload::Done,
            Upload::Sending { sent } => *self = Upload::Sending { sent: sent + n },
            Upload::Done => return,
            Upload::Poisoned => unreachable!(),
        }
    }
}

fn main() {
    let mut u = Upload::Idle;
    for n in [4, 4, 4, 4] {
        u.chunk(n);
    }
    println!("{u:?}");
}
```

▶ Run: `cargo run -p patterns-06-state --example s10_quiz_statement_form_replace`

- **A.** `Done`
- **B.** `Poisoned`
- **C.** Panics with "internal error: entered unreachable code"

<details>
<summary>Answer</summary>

**B.** `Poisoned`

Right. Chunks go Idle, Sending 4, Sending 8, Done. The fourth chunk replaces `Done` with `Poisoned` and the `Done` arm returns without putting anything back. No panic, because the loop ends before another `chunk` would see `Poisoned`. Writing `*self = match mem::replace(..) { Upload::Done => Upload::Done, .. }` makes this bug impossible.

</details>

---

Further reading: [The Rust Book: Implementing an Object-Oriented Design Pattern](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html) · [Patterns book: mem::take and mem::replace in changed enums](https://rust-unofficial.github.io/patterns/idioms/mem-replace.html) · [Rust Design Patterns book](https://rust-unofficial.github.io/patterns/) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) · [std::mem::replace](https://doc.rust-lang.org/std/mem/fn.replace.html) · [std::mem::take](https://doc.rust-lang.org/std/mem/fn.take.html) · [std::mem::discriminant](https://doc.rust-lang.org/std/mem/fn.discriminant.html) · [std::iter::from\_fn](https://doc.rust-lang.org/std/iter/fn.from_fn.html) · [E0004](https://doc.rust-lang.org/error_codes/E0004.html) · [E0507](https://doc.rust-lang.org/error_codes/E0507.html) · [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Command and undo](../07-command/README.md)
