# Primer: Observer: callbacks, Weak and channels

*This primer sets up the ideas behind the Observer lesson: what the pattern is for, why it collides with Rust's ownership rules, how to picture strong and weak links, and the smaller Rust details the exercises use without explaining. The lesson follows.*

## The big picture

Observer solves a one-to-many problem. One thing changes (a price, a document, a button), and an unknown number of other things want to react (a chart, a log, an autosave). The **subject** keeps a list of **observers** and, when something happens, **notifies** each of them. The subject does not know what the observers do, and observers can come and go at run time. GUI toolkits, DOM events, Node's `EventEmitter`, reactive signals, pub/sub buses and file watchers are all variations on it.

In a garbage-collected language that is the whole story: the subject stores references to observers and calls them. Rust makes you answer three questions that the GC hid:

1. **Who owns the observers?** If the subject owns them, nothing else can read them. If someone else owns them, the subject must not outlive them, or must hold a link that can detect their death.
2. **Who may mutate during a notification?** While the subject walks its list it is borrowed. An observer that tries to change the subject, or to emit another event, is aliasing a borrowed value.
3. **When does a subscription end?** Explicitly, when the observer dies, or when some handle goes out of scope?

The lesson answers each question with a different shape: owned callback lists, `Rc<RefCell<_>>` observers, `Weak` links, subscription tokens, channels, and a queue for re-entrant emission.

## Mental model

Draw every reference as an arrow, solid for strong (`Rc`, `Box`, owning fields) and dashed for weak (`Weak`). A value lives as long as at least one solid arrow points at it.

```text
  owner code ===> Rc<RefCell<Sum>> <- - - - Subject.observers[0]  (Weak)
                                    <- - - - Subject.observers[1]  (Weak, same observer twice)

  Subscription token - - - -> Rc<RefCell<BTreeMap<id, handler>>> <=== Bus (strong)
```

Two rules follow from the picture. A cycle of solid arrows is never freed (the lesson's section 4 shows the leak). And a dashed arrow can always be followed safely, because `Weak::upgrade` returns `None` once the target is gone. In exercise 2 the subject holds only dashed arrows, so dropping the last `Rc` kills the observer; in exercise 3 the token holds a dashed arrow back to the bus, so a token that outlives the bus does nothing when dropped.

The second picture is time. Notification can be **depth-first**, where an event emitted by a handler is delivered immediately (a nested call), or **breadth-first**, where it waits in a queue until the current event has reached every handler:

```text
  emit(1): h1 sees 1 and emits 2, h2 sees 1 ...

  depth-first (recursive)        breadth-first (queued, exercise 4)
  h1 1                           h1 1
    h1 2                         h2 1
    h2 2                         h1 2
  h2 1                           h2 2
```

Depth-first is what a naive `emit` that calls itself does, and in Rust it usually dies with "already borrowed" before it gets that far. Breadth-first needs a queue and a flag that says "a dispatch is already running", and it keeps the stack flat however long the chain of follow-up events is.

## Why Rust does it this way

Java's listeners and JavaScript's event handlers rely on the garbage collector, and they pay for it with the *lapsed listener* problem: a forgotten subscription keeps the observer (and everything it references) alive forever. C++ has the opposite problem: the subject can call into an observer that has already been destroyed. Both bugs come from ownership being implicit.

Rust forces the ownership choice into the types. `Vec<Box<dyn FnMut(..)>>` says "the subject owns its callbacks". `Vec<Weak<RefCell<dyn Observer>>>` says "observers are owned elsewhere and may die". A `Subscription` that unsubscribes in `Drop` ties the subscription to a scope, the same idea as a `MutexGuard`. Re-entrancy, which other languages allow and debug later, shows up in Rust either as a compile error (aliasing `&mut`) or as a `RefCell` panic at the exact line where it happens.

The cost is ceremony: `Rc`, `RefCell`, `Weak` and `'static` bounds appear in code that would be three lines in Python. The lesson's last section is honest about when a channel or a plain function call is the better design.

## Before the exercises

**Which closure trait.** A closure that only reads its captures implements `Fn`; one that mutates them implements `FnMut`; one that moves a capture out implements only `FnOnce`. Exercise 1's `emit(&self)` holds only a shared reference to the handler list, so it can only call `Fn` handlers; exercise 3's `publish` gets `&mut` access through `borrow_mut()` and `values_mut()`, so its handlers can be `FnMut`. A boxed closure is called like a function: `h(x)` works on a `&Box<dyn Fn(u32)>` because `Box<F>` implements the closure traits when `F` does.

**`Cell` versus `RefCell`.** Both let you mutate through `&self`. `Cell<T>` never hands out a reference to its contents: you `get` a copy (for `Copy` types), `set` a new value, or `replace` it and receive the old one. That makes `Cell` free of runtime borrow tracking and impossible to misuse into a panic. `RefCell<T>` hands out guarded references (`borrow`, `borrow_mut`) and panics if they would overlap. The tests count with `Rc<Cell<u32>>`; exercise 4 uses `Cell<bool>::replace(true)` as a one-line "was a dispatch already running?" check:

```rust
use std::cell::Cell;

struct Gate {
    busy: Cell<bool>,
}

impl Gate {
    fn enter(&self, depth: u32) {
        // replace stores the new value and hands back the old one
        if self.busy.replace(true) {
            println!("depth {depth}: busy, queue it instead"); // depth 1: busy, queue it instead
            return;
        }
        println!("depth {depth}: running"); // depth 0: running
        self.enter(depth + 1); // a nested call through the same &self
        self.busy.set(false);
    }
}

fn main() {
    let gate = Gate {
        busy: Cell::new(false),
    };
    gate.enter(0);
    println!("busy afterwards: {}", gate.busy.get()); // busy afterwards: false
}
```

▶ Run: `cargo run -p patterns-08-observer --example p01_cell_replace_flag`

**How long a `RefCell` guard lives.** `borrow_mut()` returns a `RefMut` guard, and the borrow lasts until the guard is dropped. A guard created in an ordinary statement is a temporary dropped at the semicolon. A guard created in the scrutinee of `while let` (and of `match`, and in the then-branch of `if let`) lives until the end of the whole block. That is why exercise 4's solution pops the queue in a separate `let` before testing the result: a handler that calls `emit` needs to push onto the same queue while the loop body runs.

```rust
use std::cell::RefCell;

fn main() {
    let queue = RefCell::new(vec![1, 2]);

    // The RefMut returned by borrow_mut() is a temporary of the `while let`
    // scrutinee, so it stays alive for the whole loop body
    while let Some(x) = queue.borrow_mut().pop() {
        let free = queue.try_borrow_mut().is_ok();
        println!("while let: got {x}, free: {free}"); // got 2, then got 1, both with free: false
    }

    // Binding the value first ends the borrow at the semicolon
    queue.borrow_mut().extend([3, 4]);
    loop {
        let next = queue.borrow_mut().pop();
        let Some(x) = next else { break };
        let free = queue.try_borrow_mut().is_ok();
        println!("let + let-else: got {x}, free: {free}"); // got 4, then got 3, both with free: true
    }
}
```

▶ Run: `cargo run -p patterns-08-observer --example p02_scrutinee_temporaries`

Edition 2024 shortened one of these scopes (an `if let` scrutinee's temporaries are now dropped before its `else` branch runs) but not the `while let` case shown here.

**Counting references.** `Rc::clone(&x)` (the spelling the Book recommends, so readers see a cheap refcount bump and not a deep copy) adds a strong reference. `Rc::downgrade(&x)` makes a `Weak` without keeping the value alive. `Rc::strong_count` and `Rc::weak_count` report the counts, and the tests use them to prove that the subject holds no strong link and that the closures were freed with the bus.

**`retain` with side effects.** `Vec::retain(|w| ..)` keeps the elements for which the closure returns `true`, in their original order. Its closure is `FnMut`, so it may update a captured counter as it goes. Exercise 2 uses one pass to notify live observers, count them and drop dead entries.

**Coercing to `dyn` needs `'static`.** A field typed `Vec<Weak<RefCell<dyn Observer>>>` really means `dyn Observer + 'static`: a trait object in a type with no lifetime defaults to `'static`. Pushing a `Weak<RefCell<O>>` into it coerces `O` to the trait object, which is only allowed if `O: 'static`, meaning `O` holds no short-lived borrows. Forget the bound and the push fails:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer {
    fn notify(&mut self, v: i32);
}

#[derive(Default)]
struct Subject {
    observers: Vec<Weak<RefCell<dyn Observer>>>,
}

impl Subject {
    fn attach<O: Observer>(&mut self, o: &Rc<RefCell<O>>) {
        let w: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(w);
    }
}

fn main() {
    let s = Subject::default();
    println!("{}", s.observers.len());
}
```

▶ Must fail with E0310: [snippets/p04_dyn_field_needs_static.rs](snippets/p04_dyn_field_needs_static.rs)

The same default explains the `impl Fn(u32) + 'static` parameters in exercises 1 and 3, which the lesson's section "The hidden `'static`" covers in detail.

**Ordered maps and type aliases.** `BTreeMap<u64, _>` iterates in key order, so increasing ids give subscription order, and removing an id leaves the others in place. `type Handlers = BTreeMap<u64, Box<dyn FnMut(&str)>>;` and `pub type Handler<E> = Rc<dyn Fn(&Bus<E>, &E)>;` are only names for long types; they create no new type.

**Why `Rc<dyn Fn>` in exercise 4.** The bus snapshots its handler list (`self.handlers.borrow().clone()`) and releases the borrow before calling anyone, so a handler may subscribe during dispatch. Cloning a `Vec<Rc<..>>` bumps reference counts; a `Vec<Box<dyn Fn>>` could not be cloned at all. Handlers are `Fn`, not `FnMut`, because a shared `Rc` only gives shared access.

**Let chains.** The tests write `if let Ev::Ping(n) = e && *n > 0 { .. }`. Chaining `let` patterns and boolean conditions with `&&` inside `if` and `while` was stabilised in Rust 1.88 and is available only in edition 2024:

```rust
enum Ev {
    Ping(u32),
    Hello,
}

fn follow_up(e: &Ev) -> Option<u32> {
    // A let chain: the pattern must match and the condition must hold
    if let Ev::Ping(n) = e
        && *n > 0
    {
        return Some(n - 1);
    }
    None
}

fn main() {
    for e in [Ev::Ping(2), Ev::Ping(0), Ev::Hello] {
        println!("{:?}", follow_up(&e)); // Some(1), then None, then None
    }
}
```

▶ Run: `cargo run -p patterns-08-observer --example p03_let_chain`

## Words to know

- **Subject**: the thing that changes and sends notifications (also emitter, publisher, bus, signal).
- **Observer**: a party that receives notifications (also listener, handler, subscriber).
- **Push / pull**: the event carries the data, or the observer fetches it from the subject.
- **Strong / weak reference**: an `Rc` keeps its target alive; a `Weak` does not and must be upgraded before use.
- **Upgrade / downgrade**: `Weak::upgrade` gives `Option<Rc<T>>`; `Rc::downgrade` makes a `Weak<T>`.
- **Pruning**: removing dead `Weak` entries from the list.
- **Subscription token**: a value whose `Drop` unsubscribes, tying a subscription to a scope.
- **Re-entrancy**: a handler causing another notification while one is already running.
- **Breadth-first dispatch**: queueing events raised during dispatch until the current event has reached every handler.
- **Interior mutability**: changing data through a shared reference, via `Cell`, `RefCell`, `Mutex` and friends.

## Common misconceptions

- **"`Weak` prevents leaks automatically."** Only if you put it on the right edge. Any cycle made entirely of strong references still leaks; you have to decide which direction is the weak one.
- **"A dead observer disappears from the list."** Its `Weak` stays in the `Vec` until something prunes it. That is why exercise 2's `len` counts dead entries until the next `emit`.
- **"Snapshotting the handler list makes re-entrant emit safe."** It lets a handler subscribe during dispatch, but a nested `emit` still re-runs handlers that are in the middle of running. Re-entrant emission needs a queue.
- **"`RefCell` borrows end when I stop using the value."** They end when the guard is dropped, which for scrutinee temporaries is the end of the whole `while let`, `match` or `if let` block.
- **"The queued bus is panic-proof."** If a handler panics and the panic is caught further up, exercise 4's `dispatching` flag is never reset, so every later `emit` only queues and nothing is delivered again. Production code resets such flags in a guard's `Drop` so that unwinding also clears them.
- **"Observers should mutate the subject when notified."** That is pull style with writes, and in Rust it means a re-entrant borrow. Put what observers need in the event and let them send requests back through a queue or channel instead.

## Where to go next

- The Book, "Reference Cycles Can Leak Memory" (`Rc`, `Weak`): https://doc.rust-lang.org/book/ch15-06-reference-cycles.html
- The Book, "`RefCell<T>` and the Interior Mutability Pattern": https://doc.rust-lang.org/book/ch15-05-interior-mutability.html
- `std::cell` module documentation (`Cell`, `RefCell`): https://doc.rust-lang.org/std/cell/index.html
- `std::rc::Weak`: https://doc.rust-lang.org/std/rc/struct.Weak.html
- The Reference on temporary scopes (destructors): https://doc.rust-lang.org/reference/destructors.html
