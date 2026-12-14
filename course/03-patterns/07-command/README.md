*Rust Design Patterns · Deep dive 7 of 10*

# Command and undo

A command turns "do this" into a value you can store, queue, log, send to another thread, replay or reverse. The classic object-oriented shape (a command object holding a pointer to its receiver) runs straight into the borrow checker, and the fixes Rust pushes you towards turn out to be better designs: pass the receiver in at execute time, make commands plain data with an inverse, and use closures where you need one-shot work. This page builds an undo/redo history with coalescing, macro commands with rollback, and thread job queues and actors. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This directory is a Cargo package, `patterns-07-command`, in the course workspace.

- Every runnable code block below is an example in [`examples/`](examples/). Run one with `cargo run -p patterns-07-command --example <name>`; the name is given under each block. Where the output is deterministic, the expected stdout is recorded at the bottom of the example file and checked.
- Every block that is meant to fail to compile (or to warn) is in [`snippets/`](snippets/), with the error code it must produce in its first lines.
- The exercises (section 9) are real code: stubs in [`src/exercises.rs`](src/exercises.rs), tests in [`tests/exercises.rs`](tests/exercises.rs), reference solutions in [`src/solutions.rs`](src/solutions.rs). Run `cargo test -p patterns-07-command` while you work, and `cargo test -p patterns-07-command --features solutions` to run the same tests against the reference solutions.
- `cargo xtask check course/03-patterns/07-command` checks everything at once: it runs every example against its recorded output, checks every snippet's error code, and runs the tests against the solutions.

**Sections:** [1 · The textbook shape](#s1) · [2 · Receiver at execute time](#s2) · [3 · Commands as enums](#s3) · [4 · Commands as closures](#s4) · [5 · Undo and redo](#s5) · [6 · Macros and transactions](#s6) · [7 · Across threads](#s7) · [8 · Choosing a shape](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The textbook shape, and why it fights the borrow checker

The Gang of Four definition: encapsulate a request as an object, so that you can parameterize clients with different requests, queue or log requests, and support undoable operations. There are four roles:

- **Command**: an interface with `execute()` (and often `undo()`).
- **Concrete command**: holds the arguments of one request and a reference to the **receiver**, the object that does the real work (a document, a light, a bank account).
- **Invoker**: stores commands and decides when to run them (a menu, a queue, an undo stack). It knows nothing about receivers.
- **Client**: builds the commands and wires them to receivers.

In Java or C# the concrete command keeps a field like `Document doc`, and the garbage collector makes it a shared, mutable alias. The literal Rust translation is a struct holding `&'a mut Document`. That compiles as long as you create one command and run it immediately. The point of the pattern, though, is to *keep* commands around: in a queue, in a history, in a macro. Here is what happens:

```rust
struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self);
}

struct Append<'a> {
    doc: &'a mut Document,
    s: String,
}

impl Command for Append<'_> {
    fn execute(&mut self) {
        self.doc.text.push_str(&self.s);
    }
}

fn main() {
    let mut doc = Document { text: String::new() };
    let mut queue: Vec<Box<dyn Command + '_>> = Vec::new();
    queue.push(Box::new(Append { doc: &mut doc, s: "hello".into() }));
    queue.push(Box::new(Append { doc: &mut doc, s: " world".into() }));
    for c in &mut queue {
        c.execute();
    }
    println!("{}", doc.text);
}
```

▶ Must fail with E0499: [snippets/s01_command_holds_mut_receiver.rs](snippets/s01_command_holds_mut_receiver.rs)

```text
error[E0499]: cannot borrow `doc` as mutable more than once at a time
  --> src/main.rs:24:39
   |
23 |     queue.push(Box::new(Append { doc: &mut doc, s: "hello".into() }));
   |                                       -------- first mutable borrow occurs here
24 |     queue.push(Box::new(Append { doc: &mut doc, s: " world".into() }));
   |                                       ^^^^^^^^ second mutable borrow occurs here
25 |     for c in &mut queue {
   |              ---------- first borrow later used here

error[E0502]: cannot borrow `doc.text` as immutable because it is also borrowed as mutable
  --> src/main.rs:28:20
   |
23 |     queue.push(Box::new(Append { doc: &mut doc, s: "hello".into() }));
   |                                       -------- mutable borrow occurs here
...
28 |     println!("{}", doc.text);
   |                    ^^^^^^^^ immutable borrow occurs here
29 | }
   | - mutable borrow might be used here, when `queue` is dropped and runs the `Drop` code for type `Vec`
```

Two separate problems show up. `E0499`: a `&mut` is an exclusive loan, so two commands cannot both hold one to the same document. `E0502`: even with a single command, the loan lasts as long as the command lives, and the queue lives until the end of `main` (note the last line: dropping a `Box<dyn Command + '_>` counts as a use of the borrow, because the compiler cannot prove the trait object's destructor will not touch it). An undo history lives for the whole editing session, so the document would be locked for the whole session. The command holds the receiver hostage.

### The escape hatch: `Rc<RefCell<_>>`

You can reproduce the GC-language shape faithfully by sharing ownership and moving the exclusivity check to runtime:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self);
}

struct Append {
    doc: Rc<RefCell<Document>>,
    s: String,
}

impl Command for Append {
    fn execute(&mut self) {
        self.doc.borrow_mut().text.push_str(&self.s);
    }
}

fn main() {
    let doc = Rc::new(RefCell::new(Document { text: String::new() }));
    let mut queue: Vec<Box<dyn Command>> = vec![
        Box::new(Append { doc: Rc::clone(&doc), s: "hello".into() }),
        Box::new(Append { doc: Rc::clone(&doc), s: " world".into() }),
    ];
    for c in &mut queue {
        c.execute();
    }
    println!("{}", doc.borrow().text); // hello world
}
```

▶ Run: `cargo run -p patterns-07-command --example s01_rc_refcell_receiver`

It works, and sometimes it is the right call (GUI callbacks that must reach shared widgets are the usual case). But you have paid three prices: a reference count and a borrow flag on every access, a type that is no longer `Send` (so the commands can never go to another thread, see section 7), and aliasing bugs that used to be compile errors are now panics.

**Quiz:** Same `Append` and `Document` as above. The UI keeps a read view of the document open while the queue runs. What happens?

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self);
}

struct Append {
    doc: Rc<RefCell<Document>>,
    s: String,
}

impl Command for Append {
    fn execute(&mut self) {
        self.doc.borrow_mut().text.push_str(&self.s);
    }
}

fn main() {
    let doc = Rc::new(RefCell::new(Document { text: String::new() }));
    let mut queue: Vec<Box<dyn Command>> = vec![
        Box::new(Append { doc: Rc::clone(&doc), s: "hello".into() }),
        Box::new(Append { doc: Rc::clone(&doc), s: " world".into() }),
    ];
    let view = doc.borrow();
    for c in &mut queue {
        c.execute();
    }
    println!("{}", view.text);
}
```

▶ Run: `cargo run -p patterns-07-command --example s01_quiz_refcell_panic` (panics on purpose)

- **A.** It prints `hello world`
- **B.** It fails to compile with E0502, since `view` borrows `doc`
- **C.** It compiles, then panics inside `execute` with `RefCell already borrowed`

<details>
<summary>Answer</summary>

**C.** It compiles, then panics inside `execute` with `RefCell already borrowed`

Right. The compiler only sees shared `Rc` handles, so it is happy. At runtime `borrow_mut()` finds the outstanding shared borrow held by `view` and panics. This is exactly the bug that `&mut` would have caught at compile time.

</details>

<a id="s2"></a>

## The Rust fix: pass the receiver at execute time

The command does not need to *own a path* to its receiver; it needs *access* to it for the duration of `execute`. So hand it in as an argument. The invoker (the history, the queue) holds the commands, the application holds the document, and the borrow lasts exactly one call:

```rust
#[derive(Debug, Default)]
struct Document {
    text: String,
}

trait Command {
    fn execute(&mut self, doc: &mut Document);
    fn undo(&mut self, doc: &mut Document);
    fn name(&self) -> String;
}

struct Append(String);

impl Command for Append {
    fn execute(&mut self, doc: &mut Document) {
        doc.text.push_str(&self.0);
    }
    fn undo(&mut self, doc: &mut Document) {
        // only valid if nothing after us is still applied (LIFO order)
        debug_assert!(doc.text.ends_with(&self.0));
        let keep = doc.text.len() - self.0.len();
        doc.text.truncate(keep);
    }
    fn name(&self) -> String {
        format!("append {:?}", self.0)
    }
}

/// Deletes the last `n` chars. It only learns WHAT it removed when it runs,
/// so it records that in `self`: this is why `execute` takes `&mut self`.
struct DeleteLast {
    n: usize,
    removed: Option<String>,
}

impl DeleteLast {
    fn new(n: usize) -> Self {
        DeleteLast { n, removed: None }
    }
}

impl Command for DeleteLast {
    fn execute(&mut self, doc: &mut Document) {
        let start = match self.n {
            0 => doc.text.len(),
            n => doc.text.char_indices().rev().nth(n - 1).map_or(0, |(i, _)| i),
        };
        self.removed = Some(doc.text.split_off(start));
    }
    fn undo(&mut self, doc: &mut Document) {
        if let Some(s) = self.removed.take() {
            doc.text.push_str(&s);
        }
    }
    fn name(&self) -> String {
        format!("delete last {}", self.n)
    }
}

fn main() {
    let mut doc = Document::default();
    let script: Vec<Box<dyn Command>> = vec![
        Box::new(Append("hello".into())),
        Box::new(Append(" wörld".into())),
        Box::new(DeleteLast::new(3)),
    ];
    let mut done: Vec<Box<dyn Command>> = Vec::new();
    for mut cmd in script {
        cmd.execute(&mut doc);
        // the document is free between commands: read it, save it, render it
        println!("{:<22} -> {:?}", cmd.name(), doc.text);
        done.push(cmd);
    }
    while let Some(mut cmd) = done.pop() {
        cmd.undo(&mut doc);
        println!("{:<22} -> {:?}", format!("undo {}", cmd.name()), doc.text);
    }
}
```

▶ Run: `cargo run -p patterns-07-command --example s02_receiver_at_execute_time`

```text
append "hello"         -> "hello"
append " wörld"        -> "hello wörld"
delete last 3          -> "hello wö"
undo delete last 3     -> "hello wörld"
undo append " wörld"   -> "hello"
undo append "hello"    -> ""
```

Things worth noticing:

- The commands are `Box<dyn Command>` with no lifetime parameter: they own their arguments and borrow nothing, so they are `'static`. They can live in a history for hours while the document is read, saved and rendered in between.
- `execute` and `undo` take `&mut self` because a command often has to *record* something when it runs (here, the deleted text) to be able to undo later. The alternative, `fn execute(&self, doc) -> Box<dyn Command>` returning the inverse, avoids the mutable state; section 3 does that with enums.
- Undo is only correct in reverse order. `Append::undo` assumes its text is still at the end. That is an invariant of a stack-shaped history, not of the command, and the `debug_assert!` documents it.
- `DeleteLast` walks `char_indices` so it never splits inside the two-byte `ö`; `split_off` would panic at a non-char boundary.

### More than one receiver: a context struct

When commands need several things (document, clipboard, selection), do not add parameters one by one. Bundle the borrows into a context that lives for one call. Rust lets the context hold disjoint `&mut` borrows of different fields of the same application struct at the same time:

```rust
struct App {
    doc: String,
    clipboard: String,
    status: String,
}

struct Ctx<'a> {
    doc: &'a mut String,
    clipboard: &'a mut String,
}

trait Command {
    fn execute(&mut self, cx: &mut Ctx<'_>);
}

struct CutAll;

impl Command for CutAll {
    fn execute(&mut self, cx: &mut Ctx<'_>) {
        *cx.clipboard = std::mem::take(cx.doc);
    }
}

fn main() {
    let mut app = App { doc: "draft".into(), clipboard: String::new(), status: String::new() };
    let mut cmd: Box<dyn Command> = Box::new(CutAll);
    let mut cx = Ctx { doc: &mut app.doc, clipboard: &mut app.clipboard };
    cmd.execute(&mut cx);
    app.status = format!("cut {} bytes", app.clipboard.len()); // cx is dead, app is free again
    println!("{:?} {:?} {}", app.doc, app.clipboard, app.status); // "" "draft" cut 5 bytes
}
```

▶ Run: `cargo run -p patterns-07-command --example s02_context_struct`

A generic receiver also works: `trait Command<R> { fn execute(&mut self, r: &mut R); }` lets the same history type drive documents, canvases or game worlds.

**Quiz:** You are writing an editor. Commands must be kept in an undo history for the whole session, and the renderer must read the document after every command. Which design compiles without runtime borrow checks?

- **A.** Each command stores `&'a mut Document`; the history is `Vec<Box<dyn Command + 'a>>`
- **B.** Commands own only their arguments; `execute(&mut self, doc: &mut Document)` receives the document per call
- **C.** Each command stores `Rc<RefCell<Document>>`

<details>
<summary>Answer</summary>

**B.** Commands own only their arguments; `execute(&mut self, doc: &mut Document)` receives the document per call

Right. The borrow of the document lasts one call, so the history can hold commands forever while the renderer reads the document between calls, all checked at compile time.

</details>

**Quiz:** A condensed `DeleteLast`. What does this print?

```rust
struct DeleteLast {
    n: usize,
    removed: Option<String>,
}

impl DeleteLast {
    fn execute(&mut self, doc: &mut String) {
        let start = doc.len() - self.n; // ASCII only, to keep it short
        self.removed = Some(doc.split_off(start));
    }
    fn undo(&mut self, doc: &mut String) {
        if let Some(s) = self.removed.take() {
            doc.push_str(&s);
        }
    }
}

fn main() {
    let mut doc = String::from("abc");
    let mut d = DeleteLast { n: 2, removed: None };
    d.execute(&mut doc);
    print!("{doc} ");
    d.undo(&mut doc);
    print!("{doc} ");
    d.undo(&mut doc);
    println!("{doc}");
}
```

▶ Run: `cargo run -p patterns-07-command --example s02_quiz_take_makes_undo_idempotent`

- **A.** `a abc abc`
- **B.** `a abc abcbc`
- **C.** It panics on the second `undo`

<details>
<summary>Answer</summary>

**A.** `a abc abc`

Right. `Option::take` moves the saved text out and leaves `None`, so a second undo is a harmless no-op. Using `take` makes undo idempotent for free.

</details>

<a id="s3"></a>

## Commands as enums: data, not code

A trait object command is a bundle of behaviour you can only call. An enum command is plain data: you can print it, compare it, clone it, write it to a file, send it over a socket and read it back, and the behaviour lives in one `match`. For an undo system the key move is making each variant carry enough information to build its exact **inverse**, which removes the need for `&mut self` bookkeeping.

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String }, // stores the removed text, so it can be inverted
}

impl Edit {
    /// Build a Delete by reading the text it will remove.
    fn delete(doc: &str, at: usize, len: usize) -> Edit {
        Edit::Delete { at, text: doc[at..at + len].to_string() }
    }

    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => {
                assert_eq!(&doc[*at..*at + text.len()], text, "stale delete");
                doc.replace_range(*at..*at + text.len(), "");
            }
        }
    }

    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }

    fn to_line(&self) -> String {
        match self {
            Edit::Insert { at, text } => format!("I {at} {text}"),
            Edit::Delete { at, text } => format!("D {at} {text}"),
        }
    }

    fn from_line(line: &str) -> Option<Edit> {
        let mut parts = line.splitn(3, ' ');
        let kind = parts.next()?;
        let at = parts.next()?.parse().ok()?;
        let text = parts.next()?.to_string();
        match kind {
            "I" => Some(Edit::Insert { at, text }),
            "D" => Some(Edit::Delete { at, text }),
            _ => None,
        }
    }
}

fn main() {
    let mut doc = String::new();
    let mut log: Vec<Edit> = Vec::new();

    let e1 = Edit::Insert { at: 0, text: "hello world".into() };
    e1.apply(&mut doc);
    log.push(e1);
    let e2 = Edit::delete(&doc, 5, 6); // remove " world"
    e2.apply(&mut doc);
    log.push(e2);
    let e3 = Edit::Insert { at: 5, text: ", rust".into() };
    e3.apply(&mut doc);
    log.push(e3);
    println!("{doc:?}");

    // 1. inspect: Debug for free
    println!("{:?}", log[1]);

    // 2. serialize and parse back
    let saved: Vec<String> = log.iter().map(Edit::to_line).collect();
    println!("{saved:?}");
    let loaded: Vec<Edit> = saved.iter().filter_map(|l| Edit::from_line(l)).collect();
    assert_eq!(loaded, log); // 3. compare

    // 4. replay onto a fresh document
    let mut replica = String::new();
    for e in &loaded {
        e.apply(&mut replica);
    }
    assert_eq!(replica, doc);

    // 5. undo everything with inverses, newest first
    for e in log.iter().rev() {
        e.inverse().apply(&mut doc);
    }
    println!("{doc:?} (inverse of inverse is identity: {})", log[0].inverse().inverse() == log[0]);
}
```

▶ Run: `cargo run -p patterns-07-command --example s03_enum_commands`

```text
"hello, rust"
Delete { at: 5, text: " world" }
["I 0 hello world", "D 5  world", "I 5 , rust"]
"" (inverse of inverse is identity: true)
```

In real code you would put `#[derive(Serialize, Deserialize)]` from serde on the enum instead of hand-writing `to_line`; serde supports enums with struct variants out of the box. The hand-written version is here to keep the example std-only, and to make a point: because the command is data, persistence is a formatting problem rather than a design problem. That is what makes enum commands the natural fit for undo logs that survive restarts, collaborative editing (send the edit, not the effect), crash recovery journals and test fixtures ("apply these 50 recorded edits and compare").

> Storing the deleted text inside `Delete` is the trick that makes `inverse` a pure function of `&self`. A delete that stored only a range (`Delete { at, len }`) could not be inverted without the document. Design the variants so each one is self-inverting. The `assert_eq!` in `apply` catches a delete applied to a document that has changed since it was built.

**Quiz:** Using the `Edit` enum above (condensed here). What does this print?

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

fn main() {
    let mut doc = String::from("cat");
    let edits = [
        Edit::Insert { at: 0, text: "a ".into() },
        Edit::Delete { at: 2, text: "c".into() },
        Edit::Insert { at: 2, text: "b".into() },
    ];
    for e in &edits {
        e.apply(&mut doc);
    }
    print!("{doc} | ");
    edits[1].inverse().apply(&mut doc);
    println!("{doc}");
}
```

▶ Run: `cargo run -p patterns-07-command --example s03_quiz_out_of_order_inverse`

- **A.** `a bat | a cat`
- **B.** `a bat | a cbat`
- **C.** `a bat | a cbt`

<details>
<summary>Answer</summary>

**B.** `a bat | a cbat`

Right. The inverse of the delete is `Insert { at: 2, text: "c" }`, and inserting at byte 2 of `"a bat"` gives `"a cbat"`. Inverses are only correct when undone in reverse order: undoing an older edit while a newer one is still applied operates on a document it was not built for. (Collaborative editors solve this with operational transforms or CRDTs, which rewrite the positions.)

</details>

### The closed set is a feature

Every operation on an enum command is an exhaustive `match`. When you add a variant, the compiler walks you to every place that needs a new arm: `apply`, `inverse`, serialization, the log viewer. With trait objects, forgetting to implement `undo` sensibly for a new command is a silent bug.

**Quiz:** You add a `Replace` variant and update `apply` elsewhere, but forget `inverse`. What happens?

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
    Replace { at: usize, old: String, new: String },
}

impl Edit {
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

fn main() {
    let e = Edit::Insert { at: 0, text: "x".into() };
    println!("{:?}", e.inverse());
}
```

▶ Must fail with E0004: [snippets/s03_quiz_missing_inverse_arm.rs](snippets/s03_quiz_missing_inverse_arm.rs)

- **A.** It compiles; calling `inverse` on a `Replace` panics
- **B.** Compile error E0004: non-exhaustive patterns, `&Edit::Replace { .. }` not covered
- **C.** It compiles with a warning about an unused variant

<details>
<summary>Answer</summary>

**B.** Compile error E0004: non-exhaustive patterns, `&Edit::Replace { .. }` not covered

Right: `` error[E0004]: non-exhaustive patterns: `&Edit::Replace { .. }` not covered ``. The fix is `Edit::Replace { at, old, new } => Edit::Replace { at: *at, old: new.clone(), new: old.clone() }`. Avoid a `_ =>` arm in these matches, or you throw this safety net away.

</details>

<a id="s4"></a>

## Commands as boxed closures

A closure already is "a request as an object": code plus captured arguments. For callbacks, menu actions and job queues, `Box<dyn FnMut(&mut T)>` is often all the command pattern you need, with no trait and no struct per command. Each closure has its own anonymous type, so a heterogeneous list must box them (a `Vec<F>` with `F: FnMut` can only hold copies of one closure type).

```rust
use std::cell::Cell;
use std::rc::Rc;

struct ClosureCommand<T> {
    label: &'static str,
    run: Box<dyn FnMut(&mut T)>,
    undo: Box<dyn FnMut(&mut T)>,
}

fn main() {
    let mut volume = 5_i32;
    let mut history: Vec<ClosureCommand<i32>> = Vec::new();

    let step = 3;
    let mut louder = ClosureCommand {
        label: "louder",
        run: Box::new(move |v| *v += step),
        undo: Box::new(move |v| *v -= step),
    };
    (louder.run)(&mut volume); // a closure in a field is called as (x.field)(args)
    history.push(louder);
    println!("{volume}");

    // run and undo need to share "the value before muting": two closures, one cell
    let before = Rc::new(Cell::new(0));
    let saved = Rc::clone(&before);
    let mut mute = ClosureCommand {
        label: "mute",
        run: Box::new(move |v| {
            saved.set(*v);
            *v = 0;
        }),
        undo: Box::new(move |v| *v = before.get()),
    };
    (mute.run)(&mut volume);
    history.push(mute);
    println!("{volume}");

    while let Some(mut cmd) = history.pop() {
        (cmd.undo)(&mut volume);
        println!("undo {} -> {volume}", cmd.label);
    }
}
```

▶ Run: `cargo run -p patterns-07-command --example s04_closure_commands`

```text
8
0
undo mute -> 8
undo louder -> 5
```

This is concise, but look at what the second command needed: two closures that share state had to go through `Rc<Cell>`, because each closure owns its captures. And the commands are opaque: you cannot print one, compare two, serialize the history, or ask "is the top of the stack a typing edit I could merge with?". If you need any of that, use an enum (section 3) or a struct implementing a trait (section 2).

### `FnOnce` for one-shot jobs

A job that runs exactly once should be `Box<dyn FnOnce(...)>`. Because the caller promises to call it only once, the closure may *move* its captures out, for example hand a captured `String` to its destination without cloning. Calling a `Box<dyn FnOnce()>` directly has worked since Rust 1.35, when the standard library implemented the `Fn*` traits for `Box<dyn Fn*>`; before that you needed the unstable `FnBox` workaround, and old code still mentions it.

```rust
fn main() {
    let mut log: Vec<String> = Vec::new();
    let report = String::from("quarterly report");

    let mut jobs: Vec<Box<dyn FnOnce(&mut Vec<String>)>> = Vec::new();
    jobs.push(Box::new(move |log| log.push(report))); // moves the String: FnOnce only
    jobs.push(Box::new(|log| log.push("cleanup".to_string())));

    for job in jobs.drain(..) {
        job(&mut log); // consumes the Box
    }
    println!("{log:?}, {} jobs left", jobs.len());
}
```

▶ Run: `cargo run -p patterns-07-command --example s04_fnonce_jobs`

```text
["quarterly report", "cleanup"], 0 jobs left
```

Try to store that first closure as `FnMut` and the compiler explains why it cannot be called twice:

```rust
fn main() {
    let msg = String::from("saved");
    let mut ops: Vec<Box<dyn FnMut(&mut Vec<String>)>> = Vec::new();
    ops.push(Box::new(move |log| log.push(msg)));
    let mut log = Vec::new();
    for op in ops.iter_mut() {
        op(&mut log);
    }
    println!("{log:?}");
}
```

▶ Must fail with E0507: [snippets/s04_fnmut_cannot_move_capture.rs](snippets/s04_fnmut_cannot_move_capture.rs)

```text
error[E0507]: cannot move out of `msg`, a captured variable in an `FnMut` closure
...
  = help: `Fn` and `FnMut` closures require captured values to be able to be consumed multiple times, but `FnOnce` closures may consume them only once
```

When a one-shot callback lives in a struct you only have `&mut` to, store it as `Option<Box<dyn FnOnce()>>` and call it with `if let Some(f) = self.on_done.take() { f() }`. The `take()` moves the box out, which is what calling an `FnOnce` requires, and leaves `None` so it cannot run twice.

**Quiz:** What happens?

```rust
fn main() {
    let job: Box<dyn FnOnce() -> String> = Box::new(|| String::from("done"));
    let a = job();
    let b = job();
    println!("{a} {b}");
}
```

▶ Must fail with E0382: [snippets/s04_quiz_fnonce_called_twice.rs](snippets/s04_quiz_fnonce_called_twice.rs)

- **A.** Prints `done done`, because this closure captures nothing
- **B.** Compile error E0382: use of moved value: `job`
- **C.** It compiles and panics on the second call

<details>
<summary>Answer</summary>

**B.** Compile error E0382: use of moved value: `job`

Right. The type, not the closure body, decides: calling a `Box<dyn FnOnce>` consumes the box, so the second call uses a moved value. rustc even adds `` note: this value implements `FnOnce`, which causes it to be moved when called ``. If you need repeated calls, ask for `Box<dyn Fn() -> String>`; this closure would fit.

</details>

**Quiz:** A job runner iterates over a reference to its jobs. What happens?

```rust
fn main() {
    let mut log: Vec<String> = Vec::new();
    let jobs: Vec<Box<dyn FnOnce(&mut Vec<String>)>> = vec![
        Box::new(|l| l.push("a".into())),
        Box::new(|l| l.push("b".into())),
    ];
    for job in &jobs {
        job(&mut log);
    }
    println!("{log:?}");
}
```

▶ Must fail with E0507: [snippets/s04_quiz_fnonce_behind_ref.rs](snippets/s04_quiz_fnonce_behind_ref.rs)

- **A.** Prints `["a", "b"]`
- **B.** Compile error E0507: cannot move out of `*job` which is behind a shared reference
- **C.** Compile error E0277: `&Box<dyn FnOnce>` is not callable

<details>
<summary>Answer</summary>

**B.** Compile error E0507: cannot move out of `*job` which is behind a shared reference

Right. Calling an `FnOnce` needs ownership, and `&jobs` only lends each box. Iterate by value (`for job in jobs`), drain (`jobs.drain(..)`), or store `Option`s and `take()` them.

</details>

**Quiz:** `FnMut` commands can keep state between calls. What is the last line printed?

```rust
struct Counter {
    n: i32,
}

fn main() {
    let mut ops: Vec<Box<dyn FnMut(&mut Counter)>> = Vec::new();
    let step = 5;
    ops.push(Box::new(move |c| c.n += step));
    let mut calls = 0;
    ops.push(Box::new(move |c| {
        calls += 1;
        c.n *= 2;
        println!("doubling, call {calls}");
    }));
    let mut c = Counter { n: 1 };
    for _round in 0..2 {
        for op in ops.iter_mut() {
            op(&mut c);
        }
    }
    println!("n = {}, outer calls = {calls}", c.n);
}
```

▶ Run: `cargo run -p patterns-07-command --example s04_quiz_move_copies_counter`

- **A.** `n = 34, outer calls = 0`
- **B.** `n = 34, outer calls = 2`
- **C.** `n = 24, outer calls = 2`

<details>
<summary>Answer</summary>

**A.** `n = 34, outer calls = 0`

Right. (1 + 5) × 2 = 12, then (12 + 5) × 2 = 34, and the closure prints `call 1` and `call 2`. But `move` copied the `i32` `calls` into the closure, so the closure's counter went to 2 while the outer variable stayed 0. Copy types are copied, not shared, by `move` closures.

</details>

<a id="s5"></a>

## Undo and redo stacks

With invertible enum commands, an undo/redo history is two stacks. Undo pops from the undo stack, applies the inverse and pushes the edit onto the redo stack; redo does the opposite. A *new* command clears the redo stack: once you type after undoing, the undone future is a different timeline and its edits no longer apply to this document.

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

#[derive(Default)]
struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    fn run(&mut self, doc: &mut String, edit: Edit) {
        edit.apply(doc);
        self.undo.push(edit);
        self.redo.clear(); // a new edit forks the timeline
    }
    fn undo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.undo.pop() else { return false };
        edit.inverse().apply(doc);
        self.redo.push(edit);
        true
    }
    fn redo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.redo.pop() else { return false };
        edit.apply(doc);
        self.undo.push(edit);
        true
    }
}

fn main() {
    let mut doc = String::new();
    let mut h = History::default();
    h.run(&mut doc, Edit::Insert { at: 0, text: "one".into() });
    h.run(&mut doc, Edit::Insert { at: 3, text: " two".into() });
    h.run(&mut doc, Edit::Insert { at: 7, text: " three".into() });
    h.undo(&mut doc);
    h.undo(&mut doc);
    println!("{doc:?}, redo stack: {}", h.redo.len());
    h.redo(&mut doc);
    println!("{doc:?}, redo stack: {}", h.redo.len());
    h.run(&mut doc, Edit::Insert { at: 0, text: "> ".into() });
    println!("{doc:?}, can redo: {}", h.redo(&mut doc));
}
```

▶ Run: `cargo run -p patterns-07-command --example s05_undo_redo_stacks`

```text
"one", redo stack: 2
"one two", redo stack: 1
"> one two", can redo: false
```

The history stores the edits as they were run and computes the inverse on undo. You could store inverses instead (push `edit.inverse()` on run, apply it directly on undo); the two are equivalent for invertible commands. With trait-object commands from section 2 the stacks hold `Box<dyn Command>` and call `undo`/`execute`, and the same three rules apply.

**Quiz:** Using the `History` above: insert "a", insert "b", undo, insert "c", then `redo` twice. What does it print?

```rust
// Edit and History exactly as in the block above
fn main() {
    let ins = |at: usize, s: &str| Edit::Insert { at, text: s.to_string() };
    let mut doc = String::new();
    let mut h = History::default();
    h.run(&mut doc, ins(0, "a"));
    h.run(&mut doc, ins(1, "b"));
    h.undo(&mut doc);
    h.run(&mut doc, ins(1, "c"));
    h.redo(&mut doc);
    h.redo(&mut doc);
    println!("{doc} {}", h.undo.len());
}
```

▶ Run: `cargo run -p patterns-07-command --example s05_quiz_new_edit_clears_redo` (the example file includes `Edit` and `History`)

- **A.** `acb 3`
- **B.** `ac 2`
- **C.** `abc 3`

<details>
<summary>Answer</summary>

**B.** `ac 2`

Right. The undo moved "b" to the redo stack, then running "c" cleared it, so both `redo` calls return `false`. If `run` did not clear the redo stack, redo would insert "b" at byte 1 of `"ac"` and give `"abc"`, a document the user never typed.

</details>

### Coalescing: one undo per word, not per keystroke

Typing "hello" produces five inserts, but users expect one undo to remove the word. The fix belongs in the history, and it is easy only because enum commands are inspectable: when the new edit is an insert that continues the insert on top of the stack, extend that one instead of pushing.

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

#[derive(Default)]
struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    fn run(&mut self, doc: &mut String, edit: Edit) {
        edit.apply(doc);
        self.redo.clear();
        if let (Some(Edit::Insert { at, text }), Edit::Insert { at: new_at, text: new_text }) =
            (self.undo.last_mut(), &edit)
        {
            // continues the previous insert, and does not start a new word
            if *at + text.len() == *new_at && !new_text.starts_with(' ') {
                text.push_str(new_text);
                return;
            }
        }
        self.undo.push(edit);
    }
    fn undo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.undo.pop() else { return false };
        edit.inverse().apply(doc);
        self.redo.push(edit);
        true
    }
}

fn main() {
    let mut doc = String::new();
    let mut h = History::default();
    for (i, ch) in "hello big world".char_indices() {
        h.run(&mut doc, Edit::Insert { at: i, text: ch.to_string() });
    }
    println!("{} keystrokes, {} undo steps: {:?}", doc.len(), h.undo.len(), h.undo);
    h.undo(&mut doc);
    println!("{doc:?}");
}
```

▶ Run: `cargo run -p patterns-07-command --example s05_coalescing`

```text
15 keystrokes, 3 undo steps: [Insert { at: 0, text: "hello" }, Insert { at: 5, text: " big" }, Insert { at: 9, text: " world" }]
"hello big"
```

Real editors add more break conditions: a pause longer than some threshold, a cursor jump, a switch between inserting and deleting, or a cap on group size. The `last_mut()` plus early `return` shape compiles fine under today's borrow checker because nothing borrowed escapes the function.

> Coalesce in the history, never inside the commands. A command should describe one edit; the policy of grouping edits into user-visible undo steps is the invoker's business and changes per application.

**Quiz:** With the coalescing `History` above, the user types `"ab cd"` one char at a time, then moves the cursor to the start and types `"x"` (an insert at 0). How many undo steps are on the stack?

```rust
// Edit and the coalescing History exactly as in the block above
fn main() {
    let mut doc = String::new();
    let mut h = History::default();
    for (i, ch) in "ab cd".char_indices() {
        h.run(&mut doc, Edit::Insert { at: i, text: ch.to_string() });
    }
    h.run(&mut doc, Edit::Insert { at: 0, text: "x".into() });
    println!("{doc} {}", h.undo.len());
}
```

▶ Run: `cargo run -p patterns-07-command --example s05_quiz_coalescing_steps` (the example file includes `Edit` and the coalescing `History`)

- **A.** `xab cd 2`
- **B.** `xab cd 3`
- **C.** `xab cd 6`

<details>
<summary>Answer</summary>

**B.** `xab cd 3`

Right. "ab" merges into one step, the space starts " cd" as a second step, and the insert at 0 is not contiguous with the end of " cd" (byte 5), so it becomes a third step.

</details>

### Memento: snapshots instead of inverses

The alternative to inverse commands is to save the whole state before each change (the GoF Memento pattern). Undo swaps the current state with the last snapshot. It needs no inverse logic at all, so it works for operations that have no clean inverse (a lossy image filter, "sort lines", a random shuffle) and it cannot get positions wrong. The cost is memory, which grows with document size times history depth:

```rust
#[derive(Default)]
struct Snapshots {
    past: Vec<String>,
    future: Vec<String>,
}

impl Snapshots {
    fn change(&mut self, doc: &mut String, f: impl FnOnce(&mut String)) {
        self.past.push(doc.clone());
        self.future.clear();
        f(doc);
    }
    fn undo(&mut self, doc: &mut String) -> bool {
        let Some(prev) = self.past.pop() else { return false };
        self.future.push(std::mem::replace(doc, prev));
        true
    }
    fn redo(&mut self, doc: &mut String) -> bool {
        let Some(next) = self.future.pop() else { return false };
        self.past.push(std::mem::replace(doc, next));
        true
    }
    fn stored_bytes(&self) -> usize {
        self.past.iter().chain(&self.future).map(String::len).sum()
    }
}

fn main() {
    let mut doc = "x".repeat(10_000); // a 10 KB document
    let mut h = Snapshots::default();
    for _ in 0..1000 {
        h.change(&mut doc, |d| d.push('!')); // 1000 one-byte edits
    }
    println!("snapshots hold {} bytes for 1000 bytes of edits", h.stored_bytes());
    h.change(&mut doc, |d| {
        let mut lines: Vec<&str> = d.lines().collect();
        lines.sort();
        *d = lines.join("\n"); // no inverse needed
    });
    h.undo(&mut doc);
    h.redo(&mut doc);
    h.undo(&mut doc);
    println!("len after undo: {}", doc.len());
}
```

▶ Run: `cargo run -p patterns-07-command --example s05_memento_snapshots`

```text
snapshots hold 10499500 bytes for 1000 bytes of edits
len after undo: 11000
```

Ten megabytes for a ten kilobyte file. Practical systems mix the two: snapshots for small state (a form, a game board, a settings struct, where cloning is cheap), inverse commands for big documents, and periodic checkpoints plus a command log in between, so that replaying from the nearest checkpoint bounds the cost. Persistent data structures make snapshots cheap by sharing unchanged parts between versions; the `im` crate provides persistent vectors and maps with this structural sharing, and rope types used by editors do the same for text.

<a id="s6"></a>

## Macro commands and transactions

The Composite pattern applied to commands: a macro is a list of commands executed as one. With an enum, it is just another variant that contains edits, and its inverse is the inverses of its steps **in reverse order**. The history does not need to know macros exist: one `Batch` is one undo step.

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
    Batch(Vec<Edit>),
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
            Edit::Batch(steps) => {
                for s in steps {
                    s.apply(doc);
                }
            }
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
            Edit::Batch(steps) => Edit::Batch(steps.iter().rev().map(Edit::inverse).collect()),
        }
    }
}

/// "Rename symbol": replace every occurrence of `from` with `to`, as ONE edit.
fn rename(doc: &str, from: &str, to: &str) -> Edit {
    let mut steps = Vec::new();
    // work right to left so earlier positions stay valid while we edit
    let hits: Vec<usize> = doc.match_indices(from).map(|(i, _)| i).collect();
    for &at in hits.iter().rev() {
        steps.push(Edit::Delete { at, text: from.to_string() });
        steps.push(Edit::Insert { at, text: to.to_string() });
    }
    Edit::Batch(steps)
}

fn main() {
    let mut doc = String::from("let x = 1; print(x); x += 1;");
    let mut undo: Vec<Edit> = Vec::new();

    let edit = rename(&doc, "x", "count");
    edit.apply(&mut doc);
    undo.push(edit);
    println!("{doc}");
    if let Edit::Batch(steps) = &undo[0] {
        println!("{} steps, 1 undo entry", steps.len());
    }

    let last = undo.pop().unwrap();
    last.inverse().apply(&mut doc);
    println!("{doc}");
}
```

▶ Run: `cargo run -p patterns-07-command --example s06_batch_macro`

```text
let count = 1; print(count); count += 1;
6 steps, 1 undo entry
let x = 1; print(x); x += 1;
```

The recursive enum costs nothing special: `Vec<Edit>` already gives the indirection a recursive type needs, so no `Box` is required. Batches can nest, and `inverse` reverses at every level.

**Quiz:** Someone "undoes" a batch by inverting its steps in *forward* order. What happens?

```rust
#[derive(Debug, Clone)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => {
                assert_eq!(&doc[*at..*at + text.len()], text, "stale delete");
                doc.replace_range(*at..*at + text.len(), "");
            }
        }
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

fn main() {
    let mut doc = String::new();
    let steps = vec![
        Edit::Insert { at: 0, text: "ab".into() },
        Edit::Insert { at: 2, text: "cd".into() },
    ];
    for s in &steps {
        s.apply(&mut doc);
    }
    for s in &steps {
        s.inverse().apply(&mut doc); // wrong order
    }
    println!("{doc:?}");
}
```

▶ Run: `cargo run -p patterns-07-command --example s06_quiz_forward_order_inverse_panics` (panics on purpose)

- **A.** Prints `""`; order does not matter for deletes
- **B.** Prints `"cd"`
- **C.** Panics: after deleting "ab", the document is `"cd"` and bytes 2..4 are out of bounds

<details>
<summary>Answer</summary>

**C.** Panics: after deleting "ab", the document is `"cd"` and bytes 2..4 are out of bounds

Right. Deleting "ab" at 0 first shifts "cd" to position 0, so the second inverse slices `2..4` of a two-byte string and panics with `end byte index 4 is out of bounds for string of length 2`. Reverse order would delete "cd" at 2 first, then "ab" at 0.

</details>

### Transactions: all or nothing

Real commands can fail: a position is out of range, a file is locked, a balance is too low. If step 3 of 5 fails, the first two must be rolled back, or the document is left half-edited. With invertible commands, the rollback is the same reverse walk, limited to the steps that succeeded:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

#[derive(Debug, PartialEq)]
enum EditError {
    OutOfRange { at: usize, len: usize },
    Mismatch { at: usize },
}

impl Edit {
    fn try_apply(&self, doc: &mut String) -> Result<(), EditError> {
        match self {
            Edit::Insert { at, text } => {
                if !doc.is_char_boundary(*at) {
                    return Err(EditError::OutOfRange { at: *at, len: doc.len() });
                }
                doc.insert_str(*at, text);
            }
            Edit::Delete { at, text } => {
                let end = *at + text.len();
                match doc.get(*at..end) {
                    None => return Err(EditError::OutOfRange { at: *at, len: doc.len() }),
                    Some(found) if found != text => return Err(EditError::Mismatch { at: *at }),
                    Some(_) => doc.replace_range(*at..end, ""),
                }
            }
        }
        Ok(())
    }
    fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete { at: *at, text: text.clone() },
            Edit::Delete { at, text } => Edit::Insert { at: *at, text: text.clone() },
        }
    }
}

fn transact(doc: &mut String, steps: &[Edit]) -> Result<(), EditError> {
    for (i, step) in steps.iter().enumerate() {
        if let Err(e) = step.try_apply(doc) {
            for done in steps[..i].iter().rev() {
                done.inverse().try_apply(doc).expect("inverse of an applied edit cannot fail");
            }
            return Err(e);
        }
    }
    Ok(())
}

fn main() {
    let mut doc = String::from("hello");
    let ok = [
        Edit::Insert { at: 5, text: " world".into() },
        Edit::Delete { at: 0, text: "h".into() },
        Edit::Insert { at: 0, text: "H".into() },
    ];
    println!("{:?} {doc:?}", transact(&mut doc, &ok));

    let bad = [
        Edit::Insert { at: 0, text: ">> ".into() },
        Edit::Delete { at: 3, text: "Hello".into() },
        Edit::Insert { at: 99, text: "!".into() }, // fails
    ];
    println!("{:?} {doc:?}", transact(&mut doc, &bad));
}
```

▶ Run: `cargo run -p patterns-07-command --example s06_transaction_rollback`

```text
Ok(()) "Hello world"
Err(OutOfRange { at: 99, len: 9 }) "Hello world"
```

Two other ways to get atomicity, with different trade-offs:

- **Snapshot and restore**: `let backup = doc.clone();` before the batch, `*doc = backup` on error. Trivially correct, costs one clone per transaction. Fine for small state.
- **Validate first, then apply infallibly**: check every step against a simulated state, and only then mutate. This is how the CQRS shape in section 8 works: `handle` validates and produces events, `apply` cannot fail.

When the rollback must also happen on an early `?` return or a panic, put it in a guard whose `Drop` rolls back unless `commit()` was called; that is the RAII transaction guard from the [RAII deep dive](../04-raii/README.md).

**Quiz:** Using `transact` above, starting from `"abc"`. What does this print?

```rust
// Edit, EditError, try_apply and transact exactly as in the block above
fn main() {
    let mut doc = String::from("abc");
    let steps = [
        Edit::Delete { at: 0, text: "a".into() },
        Edit::Insert { at: 2, text: "d".into() },
        Edit::Delete { at: 0, text: "x".into() },
    ];
    let r = transact(&mut doc, &steps);
    println!("{r:?} {doc}");
}
```

▶ Run: `cargo run -p patterns-07-command --example s06_quiz_transaction_mismatch` (the example file includes `Edit`, `EditError` and `transact`)

- **A.** `Err(Mismatch { at: 0 }) bcd`
- **B.** `Err(Mismatch { at: 0 }) abc`
- **C.** `Err(OutOfRange { at: 0, len: 3 }) abc`

<details>
<summary>Answer</summary>

**B.** `Err(Mismatch { at: 0 }) abc`

Right. After two steps the document is `"bcd"`; the third finds `"b"` where it expected `"x"` and returns `Mismatch`. The rollback deletes the "d" at 2, then inserts "a" at 0, restoring `"abc"`.

</details>

<a id="s7"></a>

## Commands across threads

Sending a command to another thread is the "queue requests" part of the GoF definition, and a channel of boxed closures is the smallest possible thread pool. The job type spells out the two requirements:

```rust
use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();

    let worker = thread::spawn(move || {
        let mut done = 0;
        for job in rx {
            // ends when every Sender is dropped
            job();
            done += 1;
        }
        done
    });

    let (result_tx, result_rx) = mpsc::channel::<(usize, u64)>();
    for i in 0..3 {
        let result_tx = result_tx.clone();
        let job: Job = Box::new(move || {
            let sum: u64 = (1..=10u64.pow(i as u32)).sum();
            result_tx.send((i, sum)).unwrap(); // the job carries its own reply channel
        });
        tx.send(job).unwrap();
    }
    drop(tx); // close the queue, or the worker waits forever
    drop(result_tx);

    for (i, sum) in result_rx {
        println!("job {i}: {sum}");
    }
    println!("worker ran {} jobs", worker.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-07-command --example s07_job_queue`

```text
job 0: 1
job 1: 55
job 2: 5050
worker ran 3 jobs
```

- **`Send`**: the closure and everything it captures move to the worker thread, so all captures must be safe to transfer.
- **`'static`**: the worker may run the job at any time, long after the function that queued it has returned, so the closure must not borrow anything from the sender's stack. It must own its captures (or hold `Arc`s). For `Box<dyn Trait>` the default object lifetime is already `'static`, so `Box<dyn FnOnce() + Send>` means the same thing; writing it out documents intent.
- **`FnOnce`**: each job runs once, and may move captured values out (the reply sender, a buffer to fill).

**Quiz:** A job tries to bump a counter shared through `Rc<RefCell>`. What happens?

```rust
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();
    let worker = thread::spawn(move || {
        for job in rx {
            job();
        }
    });
    let hits = Rc::new(RefCell::new(0));
    let h = Rc::clone(&hits);
    tx.send(Box::new(move || *h.borrow_mut() += 1)).unwrap();
    drop(tx);
    worker.join().unwrap();
    println!("{}", hits.borrow());
}
```

▶ Must fail with E0277: [snippets/s07_quiz_rc_job_not_send.rs](snippets/s07_quiz_rc_job_not_send.rs)

- **A.** Prints `1`
- **B.** Compiles, then panics with a borrow error on the worker
- **C.** Compile error E0277: `Rc<RefCell<i32>>` cannot be sent between threads safely

<details>
<summary>Answer</summary>

**C.** Compile error E0277: `Rc<RefCell<i32>>` cannot be sent between threads safely

Right. The cast to `Box<dyn FnOnce() + Send>` requires the closure to be `Send`, and its capture `Rc<RefCell<i32>>` is not (two threads could bump the non-atomic count at once). Use `Arc<Mutex<i32>>` or `Arc<AtomicUsize>`, or better, send the result back over a channel.

</details>

Breaking `'static` instead gives a borrow error that points at the channel's type:

```rust
use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();
    let worker = thread::spawn(move || {
        for job in rx {
            job();
        }
    });
    let name = String::from("report.txt");
    let r = &name;
    tx.send(Box::new(move || println!("saving {r}"))).unwrap();
    drop(tx);
    worker.join().unwrap();
}
```

▶ Must fail with E0597: [snippets/s07_job_borrows_local.rs](snippets/s07_job_borrows_local.rs)

```text
error[E0597]: `name` does not live long enough
  --> src/main.rs:14:13
   |
 7 |     let (tx, rx) = mpsc::channel::<Job>();
   |          -- assignment requires that `name` is borrowed for `'static`
...
13 |     let name = String::from("report.txt");
   |         ---- binding `name` declared here
14 |     let r = &name;
   |             ^^^^^ borrowed value does not live long enough
```

The fix is to move the `String` itself into the closure (`move || println!("saving {name}")`). If you genuinely need jobs that borrow from the caller and finish before it returns, that is `std::thread::scope`, not a queue.

**Quiz:** What happens when you call `run_jobs()`?

```rust
use std::sync::mpsc;
use std::thread;

pub fn run_jobs() -> usize {
    let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
    let worker = thread::spawn(move || {
        let mut n = 0;
        for job in rx {
            job();
            n += 1;
        }
        n
    });
    for _ in 0..3 {
        tx.send(Box::new(|| {})).unwrap();
    }
    worker.join().unwrap()
}
```

▶ Run: `cargo run -p patterns-07-command --example s07_quiz_join_before_drop_deadlocks` (its `main` calls `run_jobs` on a helper thread and shows that it is still blocked after 500 ms)

- **A.** Returns 3
- **B.** It hangs forever
- **C.** It panics: `send` fails once the worker is busy

<details>
<summary>Answer</summary>

**B.** It hangs forever

Right. The worker runs the 3 jobs, then blocks in `for job in rx` waiting for more, because `tx` is still alive. Meanwhile the main thread blocks in `join`. Each waits for the other: a deadlock. `drop(tx)` before `join` closes the channel and the loop ends.

</details>

### Actors: a channel of enum commands

Closures let the *sender* decide what code runs. The alternative is to send *data*: an enum of messages handled by a thread that owns the state outright. This is the actor shape. The state needs no `Mutex` because only one thread ever touches it, the message enum documents the full API, and a query carries a reply `Sender` (a hand-rolled request/response):

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg {
    Append(String),
    Len(Sender<usize>),
    Snapshot(Sender<String>),
}

fn spawn_doc() -> (Sender<Msg>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut text = String::new(); // owned by this thread alone: no lock
        for msg in rx {
            match msg {
                Msg::Append(s) => text.push_str(&s),
                Msg::Len(reply) => {
                    let _ = reply.send(text.len()); // the asker may have gone away
                }
                Msg::Snapshot(reply) => {
                    let _ = reply.send(text.clone());
                }
            }
        }
    });
    (tx, handle)
}

fn main() {
    let (doc, actor) = spawn_doc();
    let writers: Vec<_> = (0..3)
        .map(|id| {
            let doc = doc.clone();
            thread::spawn(move || {
                for _ in 0..2 {
                    doc.send(Msg::Append(id.to_string())).unwrap();
                }
            })
        })
        .collect();
    for w in writers {
        w.join().unwrap();
    }

    let (reply_tx, reply_rx) = mpsc::channel();
    doc.send(Msg::Len(reply_tx)).unwrap();
    println!("len = {}", reply_rx.recv().unwrap()); // len = 6 (digit order varies)

    let (reply_tx, reply_rx) = mpsc::channel();
    doc.send(Msg::Snapshot(reply_tx)).unwrap();
    let mut digits: Vec<char> = reply_rx.recv().unwrap().chars().collect();
    digits.sort();
    println!("{digits:?}"); // ['0', '0', '1', '1', '2', '2']

    drop(doc);
    actor.join().unwrap();
}
```

▶ Run: `cargo run -p patterns-07-command --example s07_actor`

Messages are processed one at a time in arrival order, which makes every command atomic with respect to the others for free. In async code the same shape uses tokio's `mpsc` plus `oneshot` channels for replies. Enum messages also make the actor easy to test (feed it a `Vec<Msg>`) and easy to put behind a network boundary later.

<a id="s8"></a>

## Choosing a shape, and the command pattern in the wild

| Need | Enum | Trait object | Closure |
|---|---|---|---|
| Inspect, log, compare | derive `Debug`, `PartialEq` | add methods by hand (`name()`) | opaque |
| Serialize, replay, send over network | derive serde, done | needs a registry or tag per type | impossible |
| Undo | pure `inverse(&self)` | `undo(&mut self, ..)` with recorded state | a second closure, shared state via `Rc<Cell>` |
| Coalesce or rewrite edits | match on the top of the stack | needs downcasting or extra methods | impossible |
| Add new commands | edit the enum (closed set, compiler finds every match) | any crate can add one (open set) | anyone, anywhere |
| Allocation per command | none beyond its fields | one `Box` | one `Box` (zero if it captures nothing) |
| Boilerplate | low | a struct and impl per command | lowest |

Rules of thumb that fall out of the table:

- **Undo, persistence, collaboration, auditing**: enum. Most serious undo systems end up here because inspection is what coalescing, serialization and debugging need.
- **Plugins add commands**: trait objects, with the receiver passed in. Add `fn name(&self)` and maybe `fn to_json(&self)` to the trait so the history can still describe what it holds. An enum with a `Custom(Box<dyn Command>)` escape-hatch variant combines both.
- **Fire-and-forget work, callbacks, thread pools**: closures, `FnOnce` for jobs, `FnMut` for repeatable actions.
- **Don't build the pattern at all** when there is no queue, no history and no deferred execution. A method call is already a perfectly good command; wrapping every operation in a command object "in case we need undo later" adds a layer you will maintain for nothing. Add the enum when the first real requirement (undo, macro recording, a job queue) appears.

### CQRS-style command enums

Backend services use the same idea under the name Command Query Responsibility Segregation, often with event sourcing: a command enum expresses intent ("withdraw 30"), a pure `handle` function validates it against current state and returns events (facts that happened), and an infallible `apply` folds events into state. The event log, not the state, is the source of truth, and replaying it rebuilds the state:

```rust
#[derive(Debug)]
enum AccountCmd {
    Open { owner: String },
    Deposit(u64),
    Withdraw(u64),
}

#[derive(Debug, Clone, PartialEq)]
enum Event {
    Opened { owner: String },
    Deposited(u64),
    Withdrew(u64),
}

#[derive(Debug, Default, PartialEq)]
struct Account {
    owner: Option<String>,
    balance: u64,
}

impl Account {
    /// Validate a command. Never mutates: it only decides what happened.
    fn handle(&self, cmd: AccountCmd) -> Result<Vec<Event>, String> {
        match (cmd, &self.owner) {
            (AccountCmd::Open { owner }, None) => Ok(vec![Event::Opened { owner }]),
            (AccountCmd::Open { .. }, Some(_)) => Err("already open".into()),
            (_, None) => Err("account not open".into()),
            (AccountCmd::Deposit(n), Some(_)) => Ok(vec![Event::Deposited(n)]),
            (AccountCmd::Withdraw(n), Some(_)) if n > self.balance => {
                Err(format!("insufficient funds: {} < {n}", self.balance))
            }
            (AccountCmd::Withdraw(n), Some(_)) => Ok(vec![Event::Withdrew(n)]),
        }
    }

    /// Fold one event into state. Cannot fail: events are facts.
    fn apply(&mut self, e: &Event) {
        match e {
            Event::Opened { owner } => self.owner = Some(owner.clone()),
            Event::Deposited(n) => self.balance += n,
            Event::Withdrew(n) => self.balance -= n,
        }
    }
}

fn main() {
    let mut acct = Account::default();
    let mut log: Vec<Event> = Vec::new();
    let cmds = vec![
        AccountCmd::Deposit(5),
        AccountCmd::Open { owner: "alice".into() },
        AccountCmd::Deposit(50),
        AccountCmd::Withdraw(80),
        AccountCmd::Withdraw(30),
    ];
    for cmd in cmds {
        match acct.handle(cmd) {
            Ok(events) => {
                for e in &events {
                    acct.apply(e);
                }
                log.extend(events);
            }
            Err(why) => println!("rejected: {why}"),
        }
    }
    println!("balance {} after {} events", acct.balance, log.len());

    let mut rebuilt = Account::default();
    for e in &log {
        rebuilt.apply(e);
    }
    assert_eq!(rebuilt, acct);
    println!("rebuilt from log: {:?}", rebuilt);
}
```

▶ Run: `cargo run -p patterns-07-command --example s08_cqrs_account`

```text
rejected: account not open
rejected: insufficient funds: 50 < 80
balance 20 after 3 events
rebuilt from log: Account { owner: Some("alice"), balance: 20 }
```

Notice that the command enum and the event enum are different types. Commands can be rejected; events cannot. Keeping them apart is what makes replay safe.

### Where else the pattern shows up

- **Editors** keep histories of edit values with computed inverses, coalesce typing, and treat multi-cursor edits or "replace all" as one transaction. Vim goes further and keeps an undo *tree* rather than two stacks, so undone branches are not lost when you type.
- **Thread pools and executors** are queues of `FnOnce + Send + 'static` jobs, as in section 7. `std::thread::spawn` itself takes exactly that bound.
- **Actor frameworks** and hand-written tokio actors are channels of enum messages with reply senders.
- **`std::process::Command` is not the command pattern**, despite the name. It is a builder (see the [Builder deep dive](../02-builder/README.md)): you configure a process with chained `&mut self` methods, then call `spawn`, `status` or `output`. It is reusable, though, which gives it a command-ish flavour: one configured `Command` can be run several times.

```rust
use std::process::Command;

fn main() {
    let mut cmd = Command::new("git");
    cmd.arg("log").args(["--oneline", "-n", "3"]).current_dir("/tmp");
    println!("{:?}", cmd.get_program());
    let args: Vec<_> = cmd.get_args().collect();
    println!("{args:?}");
    // cmd.status() would run it; nothing is executed until then
}
```

▶ Run: `cargo run -p patterns-07-command --example s08_process_command_builder`

```text
"git"
["log", "--oneline", "-n", "3"]
```

**Quiz:** `Command::arg` takes and returns `&mut Command`. What does this print?

```rust
use std::process::Command;

fn main() {
    let mut c = Command::new("ls");
    c.arg("-l");
    let c2 = c.arg("-a");
    c2.arg("/tmp");
    println!("{}", c.get_args().count());
}
```

▶ Run: `cargo run -p patterns-07-command --example s08_quiz_command_reborrow`

- **A.** `1`
- **B.** Compile error E0499: `c` is borrowed by `c2`
- **C.** `3`

<details>
<summary>Answer</summary>

**C.** `3`

Right. Every call mutates the same `Command`; `c2` is just a reborrow of `c`, and that borrow has ended by the time `c.get_args()` runs (non-lexical lifetimes). Three arguments: `-l`, `-a`, `/tmp`.

</details>

<a id="s9"></a>

## Exercises

The exercises are real code. Each one is a module in [`src/exercises.rs`](src/exercises.rs) with `todo!()` bodies; [`tests/exercises.rs`](tests/exercises.rs) holds the tests.

- Work in `src/exercises.rs` and check with `cargo test -p patterns-07-command` (all exercise tests fail until you fill in the stubs).
- Reference solutions are in [`src/solutions.rs`](src/solutions.rs): `cargo test -p patterns-07-command --features solutions` runs the same tests against them.

### 1. Invertible cursor moves [Level 1]

Write `enum Move { Up(i32), Down(i32), Left(i32), Right(i32) }` with `apply(&self, pos: &mut (i32, i32))` (x grows to the right, y grows downwards) and `inverse(&self) -> Move`. Check that applying a list of moves and then their inverses in reverse order returns to the start, and that `m.inverse().inverse() == m` for every move.

Work in module `ex1_moves` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Derive `Debug, Clone, Copy, PartialEq`. Each variant's inverse is its opposite direction with the same amount. Use `iter().rev()` for the undo walk.

</details>

<details>
<summary>Show solution</summary>

This is module `ex1_moves` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex1_moves` in src/solutions.rs, which `cargo test -p patterns-07-command --features solutions` checks -->
```rust
/// A cursor move. x grows to the right, y grows downwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Move {
    Up(i32),
    Down(i32),
    Left(i32),
    Right(i32),
}

impl Move {
    pub fn apply(&self, pos: &mut (i32, i32)) {
        match *self {
            Move::Up(n) => pos.1 -= n,
            Move::Down(n) => pos.1 += n,
            Move::Left(n) => pos.0 -= n,
            Move::Right(n) => pos.0 += n,
        }
    }

    pub fn inverse(&self) -> Move {
        match *self {
            Move::Up(n) => Move::Down(n),
            Move::Down(n) => Move::Up(n),
            Move::Left(n) => Move::Right(n),
            Move::Right(n) => Move::Left(n),
        }
    }
}
```

Moves commute, so here even forward-order undo would work; text edits do not commute, which is why the habit of undoing in reverse matters.

</details>

### 2. A generic history over trait-object commands [Level 2]

Define `trait Command { fn execute(&mut self, v: &mut Vec<i32>); fn undo(&mut self, v: &mut Vec<i32>); }` and two commands: `Push(i32)` and `Clear`, where `Clear` must remember the old contents to undo. Write a `History` with `run`, `undo` and `redo` over `Box<dyn Command>`, where `run` clears the redo stack. Test that a run after an undo makes `redo` return `false`. The tests check exactly that.

Work in module `ex2_history` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

`Clear` can hold `saved: Vec<i32>`; `execute` does `self.saved = std::mem::take(v)` and `undo` does `*v = std::mem::take(&mut self.saved)`. That is a memento living inside one command. Redo calls `execute` again, so make sure `execute` works a second time.

</details>

<details>
<summary>Show solution</summary>

This is module `ex2_history` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex2_history` in src/solutions.rs, which `cargo test -p patterns-07-command --features solutions` checks -->
```rust
pub trait Command {
    fn execute(&mut self, v: &mut Vec<i32>);
    fn undo(&mut self, v: &mut Vec<i32>);
}

/// Pushes its value; undo pops it again.
pub struct Push(pub i32);

impl Command for Push {
    fn execute(&mut self, v: &mut Vec<i32>) {
        v.push(self.0);
    }
    fn undo(&mut self, v: &mut Vec<i32>) {
        let popped = v.pop();
        debug_assert_eq!(popped, Some(self.0));
    }
}

/// Clears the vector; remembers the old contents so it can undo.
#[derive(Default)]
pub struct Clear {
    saved: Vec<i32>,
}

impl Command for Clear {
    fn execute(&mut self, v: &mut Vec<i32>) {
        self.saved = std::mem::take(v);
    }
    fn undo(&mut self, v: &mut Vec<i32>) {
        *v = std::mem::take(&mut self.saved);
    }
}

#[derive(Default)]
pub struct History {
    undo: Vec<Box<dyn Command>>,
    redo: Vec<Box<dyn Command>>,
}

impl History {
    /// Execute `cmd`, push it on the undo stack and clear the redo stack.
    pub fn run(&mut self, v: &mut Vec<i32>, mut cmd: Box<dyn Command>) {
        cmd.execute(v);
        self.undo.push(cmd);
        self.redo.clear();
    }

    /// Undo the newest command. Returns `false` if there was nothing to undo.
    pub fn undo(&mut self, v: &mut Vec<i32>) -> bool {
        let Some(mut cmd) = self.undo.pop() else {
            return false;
        };
        cmd.undo(v);
        self.redo.push(cmd);
        true
    }

    /// Redo the newest undone command. Returns `false` if there was nothing to redo.
    pub fn redo(&mut self, v: &mut Vec<i32>) -> bool {
        let Some(mut cmd) = self.redo.pop() else {
            return false;
        };
        cmd.execute(v);
        self.undo.push(cmd);
        true
    }
}
```

The history never sees a `Vec` borrow outlive a call, so `v` is free to inspect between every step. `Clear` shows that trait-object commands can mix inverse logic and snapshots per command.

</details>

### 3. Coalescing with a time window [Level 3]

Extend the coalescing history: each edit is `Insert { at: usize, text: String, t_ms: u64 }`. Merge into the top of the undo stack only if the new insert is contiguous, does not start with whitespace, and arrives less than 500 ms after the previous keystroke of that group. Keep the time of the latest merged keystroke. Write `type_str(&mut self, doc, start_at, s, t0, gap_ms)` that types `s` one char at a time, `gap_ms` apart, and test that a slow typist gets more undo steps than a fast one.

Work in module `ex3_coalescing` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Match on `(self.undo.last_mut(), &edit)` as in section 5 and add a condition on `t_ms - last_t`. Update the stored `t_ms` when you merge, so a long word typed steadily stays one step. Remember to use byte offsets from `char_indices` for `at`.

</details>

<details>
<summary>Show solution</summary>

This is module `ex3_coalescing` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex3_coalescing` in src/solutions.rs, which `cargo test -p patterns-07-command --features solutions` checks -->
```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    Insert { at: usize, text: String, t_ms: u64 },
}

impl Edit {
    pub fn apply(&self, doc: &mut String) {
        let Edit::Insert { at, text, .. } = self;
        doc.insert_str(*at, text);
    }
    pub fn undo(&self, doc: &mut String) {
        let Edit::Insert { at, text, .. } = self;
        doc.replace_range(*at..*at + text.len(), "");
    }
}

pub const WINDOW_MS: u64 = 500;

#[derive(Default)]
pub struct History {
    pub undo: Vec<Edit>,
}

impl History {
    /// Apply `edit`, merging it into the top of the stack when it is contiguous,
    /// does not start with whitespace, and comes less than `WINDOW_MS` after the
    /// latest keystroke of that group.
    pub fn run(&mut self, doc: &mut String, edit: Edit) {
        edit.apply(doc);
        if let (
            Some(Edit::Insert { at, text, t_ms }),
            Edit::Insert {
                at: new_at,
                text: new_text,
                t_ms: new_t,
            },
        ) = (self.undo.last_mut(), &edit)
        {
            let contiguous = *at + text.len() == *new_at;
            let same_word = !new_text.starts_with(char::is_whitespace);
            let quick = new_t.saturating_sub(*t_ms) < WINDOW_MS;
            if contiguous && same_word && quick {
                text.push_str(new_text);
                *t_ms = *new_t;
                return;
            }
        }
        self.undo.push(edit);
    }

    /// Type `s` one char at a time at byte offset `start_at`, the first key at
    /// `t0` and each following key `gap_ms` later.
    pub fn type_str(
        &mut self,
        doc: &mut String,
        start_at: usize,
        s: &str,
        t0: u64,
        gap_ms: u64,
    ) {
        for (k, (i, ch)) in s.char_indices().enumerate() {
            let edit = Edit::Insert {
                at: start_at + i,
                text: ch.to_string(),
                t_ms: t0 + k as u64 * gap_ms,
            };
            self.run(doc, edit);
        }
    }

    /// Undo the newest step. Returns `false` if there was nothing to undo.
    pub fn undo(&mut self, doc: &mut String) -> bool {
        let Some(edit) = self.undo.pop() else {
            return false;
        };
        edit.undo(doc);
        true
    }
}
```

Comparing against the time of the *latest* keystroke, not the first one of the group, is what keeps a steady burst together. Comparing against the first would split every word longer than 500 ms of typing.

</details>

### 4. An undoable document actor [Level 4]

Build an actor thread that owns a `String` and an undo/redo history of enum edits. Its message enum is `Insert { at, text }`, `Undo`, `Redo`, and `Get(Sender<String>)`. Invalid inserts (not on a char boundary) must be ignored rather than crash the actor. Drive it from two client threads and check the final document and undo behaviour from `main`. The actor must shut down cleanly when the last sender is dropped and return how many edits it applied. In the crate you write `spawn_doc`; a `get` helper that sends `Msg::Get` and waits for the reply is provided, and the tests play the role of `main`.

Work in module `ex4_actor` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

The actor loop is `for msg in rx { match msg { ... } }`, returning a count from the thread closure so `join()` hands it back. Keep `Edit` as in section 5 and add `Msg::Get(reply)` that sends `doc.clone()`. To make the two client threads deterministic, have each send its whole batch as a single `Insert`, and join the first before starting the second.

</details>

<details>
<summary>Show solution</summary>

This is module `ex4_actor` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex4_actor` in src/solutions.rs, which `cargo test -p patterns-07-command --features solutions` checks -->
```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, text: String },
}

impl Edit {
    pub fn apply(&self, doc: &mut String) {
        match self {
            Edit::Insert { at, text } => doc.insert_str(*at, text),
            Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
        }
    }
    pub fn inverse(&self) -> Edit {
        match self {
            Edit::Insert { at, text } => Edit::Delete {
                at: *at,
                text: text.clone(),
            },
            Edit::Delete { at, text } => Edit::Insert {
                at: *at,
                text: text.clone(),
            },
        }
    }
}

pub enum Msg {
    Insert { at: usize, text: String },
    Undo,
    Redo,
    Get(Sender<String>),
}

/// Spawn the actor. It owns the document and its undo/redo history, ignores
/// inserts that are not on a char boundary, and when the last `Sender` is
/// dropped it returns how many edits it applied.
pub fn spawn_doc() -> (Sender<Msg>, JoinHandle<usize>) {
    let (tx, rx) = mpsc::channel::<Msg>();
    let handle = thread::spawn(move || {
        let mut doc = String::new();
        let mut undo: Vec<Edit> = Vec::new();
        let mut redo: Vec<Edit> = Vec::new();
        let mut applied = 0;
        for msg in rx {
            match msg {
                Msg::Insert { at, text } => {
                    if !doc.is_char_boundary(at) {
                        continue; // ignore bad input, keep serving
                    }
                    let e = Edit::Insert { at, text };
                    e.apply(&mut doc);
                    undo.push(e);
                    redo.clear();
                    applied += 1;
                }
                Msg::Undo => {
                    if let Some(e) = undo.pop() {
                        e.inverse().apply(&mut doc);
                        redo.push(e);
                    }
                }
                Msg::Redo => {
                    if let Some(e) = redo.pop() {
                        e.apply(&mut doc);
                        undo.push(e);
                    }
                }
                Msg::Get(reply) => {
                    let _ = reply.send(doc.clone());
                }
            }
        }
        applied
    });
    (tx, handle)
}

/// Ask the actor for a copy of the document and wait for the reply.
pub fn get(doc: &Sender<Msg>) -> String {
    let (tx, rx) = mpsc::channel();
    doc.send(Msg::Get(tx)).unwrap();
    rx.recv().unwrap()
}
```

Because messages from one sender arrive in order and the actor handles one at a time, each `Get` sees every earlier message from the test thread applied. Only edits count in `applied`: the rejected insert and the undo/redo messages do not. Dropping the last `Sender` ends the `for` loop and the thread returns its count.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Do not store `&mut Receiver` in a command**: a stored command makes the loan as long as the queue or history, which locks the receiver (E0499, E0502). `Rc<RefCell>` works but trades compile errors for runtime panics and loses `Send`.
- **Pass the receiver at execute time**: `fn execute(&mut self, doc: &mut Document)`. Use a context struct of disjoint borrows when several receivers are needed.
- **Enum commands are data**: derive `Debug`, `Clone`, `PartialEq`, serde; make each variant self-inverting (store deleted text) so `inverse(&self)` is pure. Exhaustive matches guide you when variants are added.
- **Closures**: `Box<dyn FnMut(&mut T)>` for repeatable actions, `Box<dyn FnOnce(..)>` for one-shot jobs (callable directly since 1.35, consumes the box). Opaque: no printing, comparing or serializing.
- **Undo/redo**: two stacks; undo applies the inverse and moves to redo; a new command clears redo; undo strictly newest first. Coalesce in the history by inspecting the top of the stack.
- **Memento**: snapshots need no inverse logic but cost size × depth memory; good for small state or as checkpoints.
- **Macros**: a `Batch(Vec<Edit>)` variant; its inverse is the inverted steps in reverse order. Transactions roll back the applied prefix in reverse, or restore a snapshot.
- **Threads**: `Box<dyn FnOnce() + Send + 'static>` jobs over `mpsc`; drop all senders to end the worker loop. Actors receive enum messages and own their state, with reply senders for queries.
- **`std::process::Command`** is a builder, not a GoF command.

| Situation | Reach for | Why |
|---|---|---|
| Undo in an editor or drawing app | enum commands with `inverse`, two stacks | inspectable for coalescing, serializable, compiler-checked |
| Operation with no clean inverse | snapshot (memento) for that step | restore the old state instead of computing it |
| Third parties add commands | trait with `execute(&mut self, &mut R)`, `Box<dyn>` | open set; receiver passed per call |
| Callback or menu action | `Box<dyn FnMut(&mut T)>` | least boilerplate; no inspection needed |
| Run once later, maybe on another thread | `Box<dyn FnOnce() + Send + 'static>` | may move captures out; safe to transfer |
| Shared mutable state behind a thread | actor with an enum message channel | one owner, no locks, documented API |
| All-or-nothing multi-step change | batch with reverse rollback, or snapshot, or an RAII guard | no half-applied state on failure |
| Audit trail, rebuild state from history | CQRS: command enum, event enum, `handle` and `apply` | commands can be rejected, events are facts |
| No queue, no history, no deferral | a plain method call | the pattern adds a layer for nothing |

**Quiz:** A note-taking app must sync edits to a server, show a human-readable activity log, and support undo across restarts. Which command representation fits best?

- **A.** `Box<dyn FnMut(&mut Note)>` pairs for do and undo
- **B.** A `Command` trait object per operation, holding `Rc<RefCell<Note>>`
- **C.** A serializable `enum Edit` with `apply` and `inverse`, kept in undo/redo stacks

<details>
<summary>Answer</summary>

**C.** A serializable `enum Edit` with `apply` and `inverse`, kept in undo/redo stacks

Right. All three requirements need commands to be data: syncing and restarts need serialization, the activity log needs `Debug` or a description, and undo needs a computable inverse. Only the enum gives all of that without extra machinery.

</details>

---

Further reading: [Command in the Rust Design Patterns book](https://rust-unofficial.github.io/patterns/patterns/behavioural/command.html) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) · [std::ops::FnOnce](https://doc.rust-lang.org/std/ops/trait.FnOnce.html) · [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html) · [std::process::Command](https://doc.rust-lang.org/std/process/struct.Command.html) · [Rust 1.35 release notes (Box<dyn FnOnce>)](https://blog.rust-lang.org/2019/05/23/Rust-1.35.0.html) · [im (persistent collections)](https://docs.rs/im/latest/im/)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Observer](../08-observer/README.md)
