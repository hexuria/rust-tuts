# Primer: Smart pointers and interior mutability

*This primer places `Box`, `Rc`, `Weak`, `Cell` and `RefCell` on one map, explains why Rust splits them up the way it does, and covers the `Option` and lifetime tools the exercises need. The lesson follows and shows exactly how each type behaves and fails.*

## The big picture

Plain Rust gives every value one owner, and checks every borrow at compile time: many `&T` or one `&mut T`, never both. That rule is what makes Rust memory safe without a garbage collector, and most code lives happily inside it.

Some shapes of data do not fit:

- A value whose size is not known at compile time, or that contains itself (a list node pointing at the next node).
- A value with several owners and no obvious last one (a node shared by two parents, an observer registered in two places).
- A value that must change while others hold shared references to it (a cache behind `&self`, a counter inside a struct everyone reads).

Smart pointers are library types that relax one rule at a time, each in a controlled way, so that you only pay for the relaxation you use.

## Mental model

Picture two independent questions.

```text
                       mutation checked at          mutation checked at
                       compile time                 run time (interior mutability)
                     +---------------------------+------------------------------+
  one owner          | T, Box<T>                 | Cell<T>, RefCell<T>          |
                     |                           | (inside a T or a Box)        |
                     +---------------------------+------------------------------+
  shared owners      | Rc<T>  (read only)        | Rc<RefCell<T>>, Rc<Cell<T>>  |
                     |                           |                              |
                     +---------------------------+------------------------------+
                       plus Weak<T>: a non-owning handle to an Rc's value
```

- **Ownership axis.** `Box` keeps the single owner and moves the value to the heap. `Rc` counts owners and frees the value when the last one goes. `Weak` points at an `Rc` allocation without counting as an owner, so it can dangle safely: `upgrade()` tells you whether the value is still there.
- **Mutability axis.** Normally you can mutate only through `&mut`, which the compiler checks. `Cell` and `RefCell` let you mutate through `&`: `Cell` by never handing out references at all (you copy or swap values in and out), `RefCell` by counting borrows at run time and panicking on a conflict.

The axes combine. `Rc<T>` alone only gives shared, read-only access, so shared *and* mutable data is `Rc<RefCell<T>>`: `Rc` answers "who owns it?", `RefCell` answers "who may change it right now?". Exercise 3 is exactly this combination, with `Weak` for the edges that point back up.

## Why Rust does it this way

C++ has close cousins: `std::unique_ptr` is like `Box`, `std::shared_ptr` like `Rc` (or rather `Arc`, since its count is always atomic), and `std::weak_ptr` like `Weak`. What C++ does not have is the second axis. Any C++ pointer can be used to mutate, and nothing stops two parts of the program from mutating the same object at once. Garbage collected languages (Java, Python, JavaScript, Go) make every object shared and mutable by default, and leave aliasing bugs to the programmer.

Rust makes both choices explicit in the type:

- **You pay only for what you name.** `Box<T>` is one pointer with no header. `Rc` adds two counters. `RefCell` adds one borrow flag. A plain `T` costs nothing.
- **Thread safety is part of the type.** `Rc` uses non-atomic counts and `RefCell` a non-atomic flag, so both are cheap and both are rejected by the compiler if you try to share them across threads. Their thread-safe counterparts, `Arc`, `Mutex` and `RwLock`, belong to the next lesson.
- **The rule is not dropped, only moved.** `RefCell` still enforces "many readers or one writer"; it just checks at run time, so a violation is a panic instead of a compile error, and never undefined behaviour.
- **Cycles are your problem.** Reference counting cannot free a cycle, and Rust does not run a cycle collector. You decide which edges own (`Rc`) and which merely observe (`Weak`).

## Before the exercises

The lesson teaches the pointer types themselves. The exercises also lean on these tools.

**Moving a value out from behind `&mut`.** Inside `push` and `pop` you only have `&mut self`, and Rust will not let you move a field out of a borrowed struct, because that would leave a hole that the owner could still observe. The fix is always to leave something valid behind. `Option::take` moves the value out and leaves `None`. `std::mem::replace` leaves a value you supply, and `std::mem::take` leaves `Default::default()`.

```rust
use std::mem;

struct Slot {
    item: Option<String>,
    name: String,
}

fn main() {
    let mut s = Slot { item: Some("old".to_string()), name: "a".to_string() };
    let r = &mut s; // all we have is a &mut, like inside a method

    let taken = r.item.take(); // moves the value out, leaves None behind
    let old_name = mem::replace(&mut r.name, "b".to_string()); // leaves a new value
    let emptied = mem::take(&mut r.name); // leaves String::default()

    println!("{taken:?} {:?}", r.item); // Some("old") None
    println!("{old_name} {emptied} {:?}", r.name); // a b ""
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example p01_take_and_replace`

In the stack's `pop`, `self.head.take().map(|boxed| { ... })` works in this order: `take()` finishes first and returns an owned `Option<Box<Node>>`, so the closure is free to assign `self.head` and `self.len` again. Inside it, `*boxed` moves the `Node` out of its `Box` (the lesson's section 1 explains why only `Box` allows that).

**Looking through an `Option<Box<T>>`.** `as_deref()` turns `&Option<Box<T>>` into `Option<&T>`, borrowing through the box; `as_deref_mut()` gives `Option<&mut T>`. The result is a plain `Option` of a reference, and `Option<&T>` is `Copy`. That is why the stack iterator can call `self.next.map(...)` without `take()`: the map works on a copy.

```rust
let boxed: Option<Box<String>> = Some(Box::new("hi".to_string()));

// Option<Box<String>> -> Option<&String>: borrows through the Box
let r: Option<&String> = boxed.as_deref();
let copy = r; // Option<&T> is Copy, so r is still usable
println!("{:?} {:?}", r.map(|s| s.len()), copy); // Some(2) Some("hi")

let mut slot: Option<Box<String>> = Some(Box::new("a".to_string()));
if let Some(s) = slot.as_deref_mut() {
    s.push('!'); // s is &mut String
}
println!("{slot:?}"); // Some("a!")
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example p02_as_deref`

**An iterator struct that borrows.** `Iter<'a, T>` holds a reference into the stack, so it needs a lifetime parameter, and its `Item` is `&'a T`. The important detail is *which* lifetime the items carry: `'a`, the lifetime of the borrowed data, not the short `&mut self` borrow of the iterator inside `next`. So the items stay valid after the iterator is gone, and `collect` can gather them into a `Vec<&T>`. `fn iter(&self) -> Iter<'_, T>` ties `'a` to the borrow of the stack.

```rust
// The items borrow from the data ('a), not from the iterator itself
struct Items<'a> {
    rest: &'a [String],
}

impl<'a> Iterator for Items<'a> {
    type Item = &'a String;

    fn next(&mut self) -> Option<&'a String> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(first)
    }
}

fn main() {
    let data = vec!["x".to_string(), "y".to_string()];
    let first;
    {
        let mut it = Items { rest: &data };
        first = it.next().unwrap();
    } // the iterator is gone here
    println!("{first}"); // x
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example p03_items_outlive_iterator`

`let first;` declares a variable and initializes it later. The tests use the same trick (`let keep;`) to move a guard out of an inner block, so that it drops with its new owner instead of at the end of the block.

**Recursion has a depth limit.** Dropping a `Box<Node>` drops its `next` field, which drops the next node, and so on: one nested call per node. A million nodes means a million stack frames. The test harness normally runs each test on a spawned thread, and spawned threads get a smaller stack than the main thread (the `std::thread` docs give 2 MiB as today's default, adjustable with the `RUST_MIN_STACK` environment variable), so the recursive drop overflows there and the process aborts. A loop that detaches each node before dropping it uses constant stack. The same concern applies to any recursive function over deep data, which is worth remembering for `path_to_root` too: it walks up with a `while let` loop, not recursion.

**Why the solutions write `Default` by hand.** The repository runs `clippy -D warnings`, and clippy's `new_without_default` lint asks every public type with a `pub fn new() -> Self` to implement `Default` too. `#[derive(Default)]` would add a bound on every type parameter, so `Stack<T>` would only be `Default` when `T: Default`, even though an empty stack needs no `T` at all:

```rust
#[derive(Default)] // generates impl<T: Default> Default for Bag<T>
struct Bag<T> {
    items: Vec<T>,
}

struct Token; // no Default

fn main() {
    let b: Bag<Token> = Bag::default();
    println!("{}", b.items.len());
}
```

▶ Must fail with E0277: [snippets/p04_derive_default_bound.rs](snippets/p04_derive_default_bound.rs)

rustc's own help line says it: "consider manually implementing `Default` to avoid undesired bounds".

**A value with `Drop` keeps its borrows alive until it drops.** Exercise 1's `Guard<'a>` holds `&'a RefCell<..>` and implements `Drop`, and its `drop` uses that reference. So the compiler insists that the `RefCell` outlive every guard. Locals drop in reverse order of declaration, so the log must be declared first:

```rust
use std::cell::RefCell;

struct Guard<'a> {
    log: &'a RefCell<Vec<&'static str>>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push("guard");
    }
}

fn main() {
    let _g;
    let log = RefCell::new(Vec::new()); // declared after _g, so dropped before it
    _g = Guard { log: &log };
}
```

▶ Must fail with E0597: [snippets/p05_drop_keeps_borrow.rs](snippets/p05_drop_keeps_borrow.rs)

The note in the error is "borrow might be used here, when `_g` is dropped and runs the `Drop` code for type `Guard`". Remove the `Drop` impl and the same program compiles, because nothing would use the reference at that point. This check is called the drop check.

**Small things.** `Weak::new()` makes a `Weak` that points at nothing (it allocates nothing, and `upgrade()` always returns `None`), which is the natural "no parent yet" value for a fresh node. `Rc::downgrade(&rc)` makes a `Weak` from an `Rc`. In exercise 4, `if let Some(&v) = ...get(&n)` uses a `&v` pattern to copy the `u64` out of the `&u64` that `HashMap::get` returns, so no reference into the map survives the `if let`. `drop(s.pop())` in the tests drops the popped value immediately.

## Words to know

- **Smart pointer**: a type that acts like a pointer (through `Deref`) and adds behaviour, usually ownership or bookkeeping.
- **Heap allocation**: memory requested at run time, freed when its owner drops it.
- **Reference count**: the number of owners an `Rc` tracks; strong counts keep the value alive, weak counts only keep the allocation.
- **Strong / weak reference**: an `Rc` (owns) versus a `Weak` (observes, must `upgrade()` to use).
- **Interior mutability**: mutating through a shared reference, made sound by `Cell`, `RefCell` and friends.
- **Borrow guard**: the `Ref` or `RefMut` that `RefCell::borrow` and `borrow_mut` return; the borrow lasts as long as the guard.
- **Drop glue**: the compiler-generated code that drops each field of a value.
- **Drop check**: the rule that a value with a `Drop` impl must not outlive anything its destructor might use.
- **Memory leak**: memory never freed; safe in Rust, and what an `Rc` cycle causes.

## Common misconceptions

- **"`Box` is for performance."** It usually costs an allocation. Use it when you need a known size (recursive types, trait objects) or a stable heap address, not to make things faster.
- **"`Rc` makes data shared and mutable."** It makes data shared and *read only*. Add `RefCell` or `Cell` for mutation.
- **"`RefCell` turns off the borrow checker."** It enforces the same rule at run time. Breaking it panics with `RefCell already borrowed` or `RefCell already mutably borrowed`.
- **"Rust prevents memory leaks."** Safe Rust prevents use-after-free and double free, not leaks. `Rc` cycles and `mem::forget` leak without any `unsafe`.
- **"`clone()` on an `Rc` copies the data."** It copies the pointer and increments the count. Writing `Rc::clone(&x)` makes that visible to readers.
- **"`Cell` is only for numbers."** `Cell<T>` works for any `T`; `get` needs `T: Copy` and `take` needs `T: Default`, but `set` and `replace` work for every type.

## Where to go next

- [The Book, chapter 15: Smart pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [std::cell module](https://doc.rust-lang.org/std/cell/index.html)
- [std::rc module](https://doc.rust-lang.org/std/rc/index.html)
- [std::mem module (take, replace, swap)](https://doc.rust-lang.org/std/mem/index.html)
- [The Rustonomicon: Drop check](https://doc.rust-lang.org/nomicon/dropck.html)
