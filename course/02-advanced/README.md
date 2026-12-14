*Tutorial · 12 lessons*

# Advanced Rust

The sequel to [Rust Basics](../01-basics/README.md). Each lesson is one idea, a code sample, a "predict what happens" quiz and an exercise, with a deep dive behind it that goes all the way down: 14 to 16 quizzes, four or five graded exercises and a cheat sheet per topic.

Every snippet was compiled with rustc 1.97 on the 2024 edition (the async examples against tokio 1.54). Paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024). When you finish, carry on with [Rust Design Patterns](../03-patterns/README.md).

### How to use this page

Every code block below is real code in the [`00-overview`](00-overview/) crate (package `advanced-00-overview`):

- runnable programs are in [`00-overview/examples/`](00-overview/examples/), named by section (`s01a_...`, `s01b_quiz_...`, `s01c_exercise_...`). Each block is followed by its run command, for example `cargo run -p advanced-00-overview --example s01a_parser_next_word`;
- programs that must fail to compile (the quiz answers that are compiler errors) are in [`00-overview/snippets/`](00-overview/snippets/), each with the error code it must produce;
- the exercise solutions on this page are examples too. The graded exercises with tests are in the deep dives.

`cargo xtask check course/02-advanced/00-overview` runs every example, checks its recorded output, and checks that every snippet fails with the stated error.

**Sections:** [1 · Lifetimes](#l1) · [2 · Traits](#l2) · [3 · Trait objects](#l3) · [4 · Closures](#l4) · [5 · Smart pointers](#l5) · [6 · Concurrency](#l6) · [7 · Async](#l7) · [8 · Macros](#l8) · [9 · Unsafe](#l9) · [10 · Features & cfg](#l10) · [11 · no_std](#l11) · [12 · Performance](#l12)

<a id="l1"></a>

## Lifetimes in depth

[Deep dive: lifetimes →](01-lifetimes/README.md)

A lifetime in a signature is a contract: it tells callers which input a returned reference borrows from. In a struct that holds a reference, `impl<'a>` lets a method hand out data that borrows from the original text rather than from the struct, so the result can outlive the struct itself.

```rust
struct Parser<'a> { input: &'a str, pos: usize }

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self { Parser { input, pos: 0 } }

    // The word borrows from the input text, not from the parser.
    fn next_word(&mut self) -> Option<&'a str> {
        let rest = self.input[self.pos..].trim_start();
        if rest.is_empty() { return None; }
        let start = self.input.len() - rest.len();
        let end = rest.find(' ').map_or(self.input.len(), |i| start + i);
        self.pos = end;
        Some(&self.input[start..end])
    }
}

fn main() {
    let text = String::from("hello brave world");
    let first;
    {
        let mut p = Parser::new(&text);
        first = p.next_word().unwrap();
    }                       // p is dropped here
    println!("{first}");    // hello
}
```

▶ Run: `cargo run -p advanced-00-overview --example s01a_parser_next_word`

**Quiz:** Change the method to `fn next_word(&mut self) -> Option<&str>` (the lifetime elided) and keep `main` as it is. What happens?

- **A.** Nothing changes: the compiler infers `'a`
- **B.** error[E0597]: `p` does not live long enough
- **C.** It compiles, but `first` dangles at run time

<details>
<summary>Answer</summary>

**B.** error[E0597]: `p` does not live long enough

Right. Elision ties the output to `&mut self`, so `first` now borrows from `p`, which is dropped at the end of the block while `first` is still used.

▶ Must fail with E0597: [00-overview/snippets/s01b_quiz_elided_lifetime.rs](00-overview/snippets/s01b_quiz_elided_lifetime.rs)

</details>

### Exercise

Write `struct Highlighter<'a> { text: &'a str }` with a method `first_line` whose result stays usable after a temporary `Highlighter` is gone.

<details>
<summary>Show solution</summary>

```rust
struct Highlighter<'a> { text: &'a str }
impl<'a> Highlighter<'a> {
    fn first_line(&self) -> &'a str {
        self.text.lines().next().unwrap_or("")
    }
}
fn main() {
    let doc = String::from("title\nbody");
    let line = Highlighter { text: &doc }.first_line(); // the Highlighter is a temporary
    assert_eq!(line, "title");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s01c_exercise_highlighter`

</details>

<a id="l2"></a>

## Traits and generics

[Deep dive: traits and generics →](02-traits-generics/README.md)

Generic code is monomorphized: the compiler writes a copy for each concrete type, so it costs nothing at run time. Bounds say what a type must support, associated types such as `Output` pin down the result, and a blanket impl gives a trait to every type that meets a bound.

```rust
use std::fmt::Display;
use std::ops::Add;

trait Describe {
    fn describe(&self) -> String;
}

// Blanket impl: every Display type gets Describe for free.
impl<T: Display> Describe for T {
    fn describe(&self) -> String { format!("<{self}>") }
}

// One generic function, monomorphized per T it is called with.
fn total<T>(items: &[T]) -> T
where
    T: Add<Output = T> + Copy + Default,
{
    items.iter().fold(T::default(), |acc, &x| acc + x)
}

fn main() {
    println!("{}", 42.describe());               // <42>
    println!("{}", total(&[1, 2, 3]));           // 6
    println!("{}", total(&[0.5, 0.25]));         // 0.75
}
```

▶ Run: `cargo run -p advanced-00-overview --example s02a_blanket_impl_and_total`

**Quiz:** What does rustc say about `impl fmt::Display for Vec<i32> { ... }` in your crate?

- **A.** It compiles, because `Vec<i32>` is a concrete instantiation
- **B.** error[E0119]: conflicting implementations
- **C.** error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate

<details>
<summary>Answer</summary>

**C.** error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate

Right. That's the orphan rule: either the trait or the type must be yours. Wrap it in a newtype, `struct Lens(Vec<i32>)`, and implement `Display` for that.

▶ Must fail with E0117: [00-overview/snippets/s02b_quiz_orphan_rule.rs](00-overview/snippets/s02b_quiz_orphan_rule.rs)

</details>

### Exercise

Make `total` work for a `Vec2 { x: f64, y: f64 }` by implementing `Add` and deriving what else it needs.

<details>
<summary>Show solution</summary>

```rust
use std::ops::Add;
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vec2 { x: f64, y: f64 }
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 { Vec2 { x: self.x + o.x, y: self.y + o.y } }
}
fn total<T>(items: &[T]) -> T where T: Add<Output = T> + Copy + Default {
    items.iter().fold(T::default(), |acc, &x| acc + x)
}
fn main() {
    let s = total(&[Vec2 { x: 1.0, y: 2.0 }, Vec2 { x: 3.0, y: 4.0 }]);
    assert_eq!(s, Vec2 { x: 4.0, y: 6.0 });
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s02c_exercise_vec2_total`

</details>

<a id="l3"></a>

## Trait objects and dispatch

[Deep dive: trait objects →](03-trait-objects/README.md)

`dyn Trait` trades monomorphization for one shared copy of the code and an indirect call through a vtable. A `&dyn Trait` is a fat pointer: a data pointer plus a vtable pointer. That lets one collection hold different types.

```rust
use std::mem::size_of;

trait Shape { fn area(&self) -> f64; }
struct Circle(f64);
struct Square(f64);
impl Shape for Circle { fn area(&self) -> f64 { 3.14 * self.0 * self.0 } }
impl Shape for Square { fn area(&self) -> f64 { self.0 * self.0 } }

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum(); // one vtable call each
    println!("{total}");                                     // 7.140000000000001
    println!("{} {}", size_of::<&Square>(), size_of::<&dyn Shape>()); // 8 16
}
```

▶ Run: `cargo run -p advanced-00-overview --example s03a_shapes_vtable`

**Quiz:** A trait has `fn put<T: ToString>(&mut self, value: T);`. What happens when you write `fn use_it(s: &dyn Store)`?

- **A.** error[E0038]: the trait `Store` is not dyn compatible
- **B.** It compiles, and `put` is dispatched with `T` erased

<details>
<summary>Answer</summary>

**A.** error[E0038]: the trait `Store` is not dyn compatible

Right. A vtable has one slot per method, but a generic method would need one entry per `T`. Adding `where Self: Sized` to that method removes it from the vtable and makes the trait usable as `dyn`.

▶ Must fail with E0038: [00-overview/snippets/s03b_quiz_generic_method_not_dyn.rs](00-overview/snippets/s03b_quiz_generic_method_not_dyn.rs)

</details>

### Exercise

Rescue `Store`: keep the generic `put` for concrete types and make `&mut dyn Store` usable.

<details>
<summary>Show solution</summary>

```rust
trait Store {
    fn put_str(&mut self, value: String);
    fn put<T: ToString>(&mut self, value: T) where Self: Sized {
        self.put_str(value.to_string());
    }
}
struct Log(Vec<String>);
impl Store for Log { fn put_str(&mut self, v: String) { self.0.push(v); } }
fn main() {
    let mut log = Log(vec![]);
    log.put(5);                       // generic method: fine on a concrete type
    let s: &mut dyn Store = &mut log;
    s.put_str("dyn".to_string());     // dyn-callable method
    assert_eq!(log.0, ["5", "dyn"]);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s03c_exercise_store_rescue`

</details>

<a id="l4"></a>

## Closures and iterators

[Deep dive: closures and iterators →](04-closures-iterators/README.md)

A closure is an anonymous struct holding its captures plus an impl of `Fn`, `FnMut` or `FnOnce`, picked from what the body does. Iterator adapters are lazy structs too: nothing runs until a consumer such as `collect`, `sum` or a `for` loop pulls items.

```rust
fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || { n += 1; n }      // the closure owns n
}

fn main() {
    let mut next = make_counter();
    println!("{} {} {}", next(), next(), next()); // 1 2 3

    let evens: Vec<u32> = (1..=10)
        .filter(|n| n % 2 == 0)  // nothing runs yet: adapters are lazy
        .map(|n| n * n)
        .collect();              // collect drives the whole chain
    println!("{evens:?}");       // [4, 16, 36, 64, 100]
}
```

▶ Run: `cargo run -p advanced-00-overview --example s04a_counter_and_lazy_chain`

**Quiz:** What does this print?

```rust
fn main() {
    let r: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{r:?}");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s04b_quiz_collect_result`

- **A.** `Ok([1, 3])`, skipping the bad item
- **B.** `Err(ParseIntError { kind: InvalidDigit })`
- **C.** It panics on `"x"`

<details>
<summary>Answer</summary>

**B.** `Err(ParseIntError { kind: InvalidDigit })`

Right. `Result<Vec<_>, _>` implements `FromIterator` by stopping at the first `Err` and returning it. Use `filter_map(|s| s.parse().ok())` if you want to skip failures instead.

</details>

### Exercise

Implement `Iterator` for `struct Countdown(u32)` so `Countdown(3)` yields 3, 2, 1, then use it with `filter` and `sum`.

<details>
<summary>Show solution</summary>

```rust
struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 { return None; }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}
fn main() {
    let v: Vec<u32> = Countdown(3).collect();
    assert_eq!(v, [3, 2, 1]);
    assert_eq!(Countdown(5).filter(|n| n % 2 == 1).sum::<u32>(), 9);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s04c_exercise_countdown`

</details>

<a id="l5"></a>

## Smart pointers and interior mutability

[Deep dive: smart pointers →](05-smart-pointers/README.md)

`Box` owns one heap value, `Rc` shares ownership by counting, and `Weak` refers without keeping the value alive. `RefCell` moves the borrow rules to run time, so you can mutate through a shared handle, and a conflict panics instead of failing to compile.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let other = Rc::clone(&shared);          // a second owner, not a copy
    other.borrow_mut().push(3);              // mutate through a shared handle
    println!("{:?} strong={}", shared.borrow(), Rc::strong_count(&shared)); // [1, 2, 3] strong=2

    let weak: Weak<_> = Rc::downgrade(&shared);
    drop(shared);
    drop(other);
    println!("{}", weak.upgrade().is_none()); // true: the Vec was freed
}
```

▶ Run: `cargo run -p advanced-00-overview --example s05a_rc_refcell_weak`

**Quiz:** What happens here?

```rust
use std::cell::RefCell;
fn main() {
    let c = RefCell::new(5);
    let a = c.borrow_mut();
    let b = c.borrow_mut();
    println!("{a} {b}");
}
```

▶ Run (it panics): `cargo run -p advanced-00-overview --example s05b_quiz_refcell_double_borrow`

- **A.** error[E0499] at compile time
- **B.** Prints `5 5`
- **C.** It compiles, then panics with "RefCell already borrowed"

<details>
<summary>Answer</summary>

**C.** It compiles, then panics with "RefCell already borrowed"

Right. `borrow_mut` takes `&self`, so the compiler sees nothing wrong, and RefCell's runtime counter catches the second exclusive borrow. `try_borrow_mut` returns a `Result` instead.

</details>

### Exercise

Predict the four lines this prints, then run it.

```rust
struct Noisy(&'static str);
impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    let _ = Noisy("c");
    println!("end of main");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s05c_exercise_drop_order`

<details>
<summary>Show solution</summary>

```text
drop c
end of main
drop b
drop a
```

`let _ = ...` binds nothing, so the value is dropped at once. Named locals are dropped at the end of `main` in reverse order of declaration.

</details>

<a id="l6"></a>

## Fearless concurrency

[Deep dive: concurrency →](06-concurrency/README.md)

The marker traits `Send` (safe to move to another thread) and `Sync` (safe to share by reference) turn data races into type errors. Scoped threads can borrow local data; threads made with `spawn` need `'static` data, which is where `Arc` and `Mutex` come in.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data: Vec<u64> = (1..=1000).collect();

    // Scoped threads may borrow `data`: they are joined before the scope ends.
    let total: u64 = thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(250)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("{total}"); // 500500

    // Shared mutable state across 'static threads: Arc + Mutex.
    let hits = Arc::new(Mutex::new(0));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let hits = Arc::clone(&hits);
            thread::spawn(move || *hits.lock().unwrap() += 1)
        })
        .collect();
    for w in workers { w.join().unwrap(); }
    println!("{}", *hits.lock().unwrap()); // 4
}
```

▶ Run: `cargo run -p advanced-00-overview --example s06a_scoped_threads_arc_mutex`

**Quiz:** You move an `Rc<i32>` into `thread::spawn(move || println!("{rc}"))`. What happens?

- **A.** It compiles: the closure owns the only handle
- **B.** error[E0277]: `Rc<i32>` cannot be sent between threads safely

<details>
<summary>Answer</summary>

**B.** error[E0277]: `Rc<i32>` cannot be sent between threads safely

Right. `Rc` uses a non-atomic counter, so it isn't `Send`, and `spawn` requires the closure to be `Send`. Switch to `Arc`.

▶ Must fail with E0277: [00-overview/snippets/s06b_quiz_rc_not_send.rs](00-overview/snippets/s06b_quiz_rc_not_send.rs)

</details>

### Exercise

Count to 4000 from four threads without a `Mutex`.

<details>
<summary>Show solution</summary>

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
fn main() {
    let count = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| for _ in 0..1000 { count.fetch_add(1, Ordering::Relaxed); });
        }
    });
    assert_eq!(count.load(Ordering::Relaxed), 4000);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s06c_exercise_atomic_counter`

A pure counter needs atomicity but no ordering with other memory, so `Relaxed` is enough. Scoped threads let the closures borrow `count` directly.

</details>

<a id="l7"></a>

## Async Rust

[Deep dive: async →](07-async/README.md)

An `async fn` returns a future: a state machine that does nothing until an executor polls it. `.await` runs futures one after another; `join!` polls several at once on the same task. These examples use tokio.

```rust
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn load(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await; // yields to the runtime, no thread blocked
    format!("{name} done")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let a = load("a", 200).await;           // one after the other: about 400 ms
    let b = load("b", 200).await;
    println!("{a}, {b} in {:?}", start.elapsed());

    let start = Instant::now();
    let (a, b) = tokio::join!(load("a", 200), load("b", 200)); // concurrently: about 200 ms
    println!("{a}, {b} in {:?}", start.elapsed());
}
```

▶ Run: `cargo run -p advanced-00-overview --example s07a_sequential_vs_join`

**Quiz:** What does this program do?

```rust
async fn hello() { println!("hello"); }
#[tokio::main]
async fn main() {
    hello();
    println!("after");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s07b_quiz_unawaited_future`

- **A.** Prints `hello` then `after`
- **B.** Warns "unused implementer of `Future` that must be used" and prints only `after`
- **C.** error: `hello()` must be awaited

<details>
<summary>Answer</summary>

**B.** Warns "unused implementer of `Future` that must be used" and prints only `after`

Right. Calling an async fn only builds the future. It's dropped unpolled, so its body never runs, and rustc notes that futures do nothing unless you `.await` or poll them.

▶ Compiles with a warning: [00-overview/snippets/s07b_quiz_unawaited_future_warning.rs](00-overview/snippets/s07b_quiz_unawaited_future_warning.rs) (the same call without tokio, so plain rustc can check the warning)

</details>

### Exercise

Three calls to `fetch` each sleep 150 ms. Get all three results in under 300 ms.

<details>
<summary>Show solution</summary>

```rust
use std::time::{Duration, Instant};
use tokio::time::sleep;
async fn fetch(id: u32) -> u32 { sleep(Duration::from_millis(150)).await; id * 10 }
#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b, c) = tokio::join!(fetch(1), fetch(2), fetch(3));
    assert_eq!(a + b + c, 60);
    assert!(start.elapsed() < Duration::from_millis(300));
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s07c_exercise_join_three`

</details>

<a id="l8"></a>

## Macros

[Deep dive: macros →](08-macros/README.md)

`macro_rules!` matches token patterns with fragment specifiers like `$k:expr` and repeats with `$( ... ),*`. Procedural macros (derive, attribute, function-like) are compiler plugins that take and return token streams, usually written with syn and quote.

```rust
use std::collections::HashMap;

macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

fn main() {
    let ages = hashmap! { "ana" => 31, "ben" => 27, };
    println!("{}", ages["ben"]); // 27
}
```

▶ Run: `cargo run -p advanced-00-overview --example s08a_hashmap_macro`

**Quiz:** What happens?

```rust
macro_rules! make_x {
    () => { let x = 1; };
}
fn main() {
    make_x!();
    println!("{x}");
}
```

▶ Must fail with E0425: [00-overview/snippets/s08b_quiz_macro_hygiene.rs](00-overview/snippets/s08b_quiz_macro_hygiene.rs)

- **A.** Prints `1`
- **B.** error[E0425]: cannot find value `x` in this scope

<details>
<summary>Answer</summary>

**B.** error[E0425]: cannot find value `x` in this scope

Right. That's hygiene: a local variable introduced by a macro lives in the macro's syntax context and is invisible to the caller. Pass the name in, `make_x!(x)` with `$name:ident`, to share it.

</details>

### Exercise

Write `max!` taking one or more expressions, evaluating each only once.

<details>
<summary>Show solution</summary>

```rust
macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}
fn main() {
    assert_eq!(max!(3), 3);
    assert_eq!(max!(3, 9, 2), 9);
    assert_eq!(max!(1.5, -2.0), 1.5);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s08c_exercise_max_macro`

</details>

<a id="l9"></a>

## Unsafe Rust and FFI

[Deep dive: unsafe and FFI →](09-unsafe-ffi/README.md)

`unsafe` doesn't switch off the borrow checker. It unlocks a few operations the compiler can't check, such as dereferencing raw pointers, and makes you responsible for upholding the rules. The goal is a small unsafe core behind a safe API, with a SAFETY comment saying why it's sound.

```rust
fn split_at_mut<T>(v: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = v.len();
    assert!(mid <= len);
    let p = v.as_mut_ptr();
    // SAFETY: p is valid for len elements, and the two ranges
    // [0, mid) and [mid, len) do not overlap, so the two &mut never alias.
    unsafe {
        (
            std::slice::from_raw_parts_mut(p, mid),
            std::slice::from_raw_parts_mut(p.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut nums = [1, 2, 3, 4, 5];
    let (a, b) = split_at_mut(&mut nums, 2);
    a[0] = 10;
    b[0] = 30;
    println!("{nums:?}"); // [10, 2, 30, 4, 5]
}
```

▶ Run: `cargo run -p advanced-00-overview --example s09a_split_at_mut`

**Quiz:** What happens?

```rust
fn main() {
    let x = 5;
    let p = &raw const x;
    println!("{}", *p);
}
```

▶ Must fail with E0133: [00-overview/snippets/s09b_quiz_raw_pointer_deref.rs](00-overview/snippets/s09b_quiz_raw_pointer_deref.rs)

- **A.** error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
- **B.** error: creating a raw pointer requires an unsafe block
- **C.** Prints `5`

<details>
<summary>Answer</summary>

**A.** error[E0133]: dereference of raw pointer is unsafe and requires unsafe block

Right. Making a raw pointer, here with `&raw const`, is safe. Only reading or writing through it needs `unsafe`.

</details>

### Exercise

Swap two `i32` values through raw pointers inside a safe function, with a SAFETY comment.

<details>
<summary>Show solution</summary>

```rust
fn swap_raw(a: &mut i32, b: &mut i32) {
    let pa: *mut i32 = a;
    let pb: *mut i32 = b;
    // SAFETY: both pointers come from live, distinct &mut, so they are
    // valid, aligned and do not alias.
    unsafe {
        let tmp = *pa;
        *pa = *pb;
        *pb = tmp;
    }
}
fn main() {
    let (mut x, mut y) = (1, 2);
    swap_raw(&mut x, &mut y);
    assert_eq!((x, y), (2, 1));
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s09c_exercise_swap_raw`

</details>

<a id="l10"></a>

## Cargo features, cfg and build scripts

[Deep dive: Cargo features, cfg and build scripts →](10-cargo-features/README.md)

`#[cfg(predicate)]` deletes an item before type checking when the predicate is false; `cfg!(predicate)` is just a `true` or `false` value, so both branches still compile. Cargo features become `feature = "name"` cfgs, are unified across the dependency graph (one copy of a crate, the union of all requested features) and must therefore be additive. Build scripts run on the host before the crate compiles and can set cfgs, environment variables for `env!`, and generate code into `OUT_DIR`.

```rust
#[cfg(unix)]
fn family() -> &'static str { "unix" }

#[cfg(windows)]
fn family() -> &'static str { "windows" }

#[cfg(not(any(unix, windows)))]
fn family() -> &'static str { "other" }

fn main() {
    println!("{}", family());                    // unix
    let build = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("{build}");                          // debug (plain cargo run)
    println!("{}", env!("CARGO_PKG_NAME"));       // advanced-00-overview
}
```

▶ Run: `cargo run -p advanced-00-overview --example s10a_cfg_and_cfg_macro` (the first line is `unix` on Linux and macOS)

**Quiz:** Built without the `fast` feature, what happens?

```rust
#[cfg(feature = "fast")]
fn turbo() -> u32 { 2 }

fn main() {
    let n = if cfg!(feature = "fast") { turbo() } else { 1 };
    println!("{n}");
}
```

▶ Must fail with E0425: [00-overview/snippets/s10b_quiz_cfg_macro_keeps_code.rs](00-overview/snippets/s10b_quiz_cfg_macro_keeps_code.rs)

- **A.** Prints `1`
- **B.** error[E0425]: cannot find function `turbo` in this scope

<details>
<summary>Answer</summary>

**B.** error[E0425]: cannot find function `turbo` in this scope

Right. `cfg!` does not remove the dead branch, it only evaluates to `false`, so the call to the configured-out `turbo` must still resolve. Put `#[cfg(feature = "fast")]` on the code that uses it instead.

</details>

### Exercise

Make a struct derive `Debug` only in debug builds with `cfg_attr`, and print it only where that derive exists, so the program builds with and without `--release`.

<details>
<summary>Show solution</summary>

```rust
#[cfg_attr(debug_assertions, derive(Debug))]
struct Config { retries: u32 }

fn main() {
    let c = Config { retries: 3 };
    println!("retries = {}", c.retries);
    #[cfg(debug_assertions)]
    println!("{c:?}");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s10c_exercise_debug_only_derive`

</details>

<a id="l11"></a>

## no_std, core and alloc

[Deep dive: no_std, core and alloc →](11-no-std/README.md)

The standard library is three layers. `core` needs nothing (no heap, no OS), `alloc` adds `Vec`, `String`, `Box` and `BTreeMap` once there is an allocator, and `std` adds the operating system: files, threads, `HashMap`, `println!`. A `#![no_std]` crate keeps only `core` (plus `alloc` if it asks with `extern crate alloc;`), which is how firmware and portable libraries are written. `core::fmt::Write` still lets you format into a fixed buffer.

```rust
#![no_std]
extern crate alloc;
extern crate std; // only for println! in this demo

use alloc::collections::BTreeMap;
use core::fmt::Write;
use std::println;

struct Buf { bytes: [u8; 32], len: usize }

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        let dest = self.bytes.get_mut(self.len..end).ok_or(core::fmt::Error)?;
        dest.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn main() {
    // core only: format into a stack buffer, no heap.
    let mut buf = Buf { bytes: [0; 32], len: 0 };
    let celsius = 21;
    write!(buf, "temp={celsius}C").unwrap();
    println!("{}", core::str::from_utf8(&buf.bytes[..buf.len]).unwrap()); // temp=21C

    // alloc: collections, but no HashMap (its random seed needs std).
    let mut counts = BTreeMap::new();
    for w in ["led", "fan", "led"] {
        *counts.entry(w).or_insert(0) += 1;
    }
    println!("{counts:?}"); // {"fan": 1, "led": 2}
}
```

▶ Run: `cargo run -p advanced-00-overview --example s11a_stack_format_and_btreemap`

**Quiz:** What happens when this `#![no_std]` library is compiled?

```rust
#![no_std]

pub fn distance(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}
```

- **A.** It compiles: `sqrt` is a CPU instruction, so it is in `core`
- **B.** error[E0599]: no method named `sqrt` found for type `f64` in the current scope
- **C.** It compiles, but fails to link without a math library

<details>
<summary>Answer</summary>

**B.** error[E0599]: no method named `sqrt` found for type `f64` in the current scope

Right. Float functions such as `sqrt`, `floor` and `sin` are added by `std`, which forwards them to the platform's math library. `abs`, `min`, `max` and `clamp` are in `core`. In no_std code, use the `libm` crate.

▶ Must fail with E0599: [00-overview/snippets/s11b_quiz_sqrt_no_std.rs](00-overview/snippets/s11b_quiz_sqrt_no_std.rs)

</details>

### Exercise

Write `fn u16_to_str(n: u16, buf: &mut [u8; 5]) -> &str` using only `core`: no `format!`, no `String`.

<details>
<summary>Show solution</summary>

```rust
// Uses only core: no format!, no String, no heap.
fn u16_to_str(n: u16, buf: &mut [u8; 5]) -> &str {
    let mut i = buf.len();
    let mut n = n;
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 { break; }
    }
    core::str::from_utf8(&buf[i..]).unwrap()
}

fn main() {
    let mut buf = [0u8; 5];
    assert_eq!(u16_to_str(0, &mut buf), "0");
    assert_eq!(u16_to_str(8080, &mut buf), "8080");
    assert_eq!(u16_to_str(u16::MAX, &mut buf), "65535");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-00-overview --example s11c_exercise_digits`

</details>

<a id="l12"></a>

## Memory layout and performance

[Deep dive: memory layout and performance →](12-performance/README.md)

Every type has a size and an alignment, and the compiler adds padding to keep fields aligned. Without a `repr` attribute it may reorder fields to save space; `#[repr(C)]` keeps declaration order. Enums hide their tag in a niche (a bit pattern the payload can never hold) when there is one. On the heap side, the cheapest allocation is the one you never make: size buffers up front and reuse them. All sizes here are for a 64-bit target.

```rust
use std::num::NonZeroU32;

#[allow(dead_code)]
#[repr(C)]
struct InOrder { a: u8, b: u32, c: u16 } // C layout: declaration order, padded

#[allow(dead_code)]
struct Rusty { a: u8, b: u32, c: u16 } // the compiler may reorder fields

fn main() {
    println!("{} {}", size_of::<InOrder>(), size_of::<Rusty>()); // 12 8
    println!("{} {}", size_of::<Option<u32>>(), size_of::<Option<NonZeroU32>>()); // 8 4: zero is the niche

    let mut v = Vec::with_capacity(1000); // one allocation up front
    v.extend(0..1000u32);
    v.clear(); // length 0, the buffer stays for reuse
    println!("{} {}", v.len(), v.capacity()); // 0 1000
}
```

▶ Run: `cargo run -p advanced-00-overview --example s12a_layout_and_niches`

**Quiz:** What happens?

```rust
#[repr(C, packed)]
struct Header {
    tag: u8,
    len: u32,
}

fn main() {
    let h = Header { tag: 1, len: 512 };
    println!("{} {}", h.tag, h.len);
}
```

▶ Must fail with E0793: [00-overview/snippets/s12b_quiz_packed_println.rs](00-overview/snippets/s12b_quiz_packed_println.rs)

- **A.** Prints `1 512`
- **B.** error[E0793]: reference to field of packed struct is unaligned
- **C.** It compiles, but reading `h.len` is undefined behaviour

<details>
<summary>Answer</summary>

**B.** error[E0793]: reference to field of packed struct is unaligned

Right. `println!` borrows its arguments, and a `&u32` to a field at offset 1 would be misaligned, which is undefined behaviour even if never read. The compiler rejects it. Copy the field first (`let len = h.len;`) or write `{ h.len }`. `h.tag` is fine, because a `u8` is always aligned.

</details>

### Exercise

`enum Command { Quit, Move { x: i32, y: i32 }, Upload([u8; 4096]) }` is 4100 bytes because of one rare variant, so a queue of moves wastes 4 KiB per entry. Make it at most 16 bytes without removing the variant.

<details>
<summary>Show solution</summary>

```rust
#[allow(dead_code)]
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Upload(Box<[u8; 4096]>), // was [u8; 4096]: every Command took 4100 bytes
}

fn main() {
    assert!(size_of::<Command>() <= 16);
    let queue = vec![Command::Move { x: 1, y: 2 }, Command::Upload(Box::new([0; 4096])), Command::Quit];
    println!("{} bytes per command, {} commands", size_of::<Command>(), queue.len());
}
```

▶ Run: `cargo run -p advanced-00-overview --example s12c_exercise_boxed_variant`

Boxing the payload moves it to the heap, so only `Upload` pays for it. Clippy's `large_enum_variant` lint points out enums like the original.

</details>

---

## Suggested order

The deep dives build on each other in the order above: lifetimes feed into traits and trait objects, closures lead into smart pointers, and Send and Sync from the concurrency page explain the errors tokio::spawn gives on the async page. The last three pages are about building for real: Cargo features and build scripts set up the `std` feature that the no_std page relies on, and the performance page measures the layout and allocation costs behind everything before it. Each deep dive ends with a link to the next.

[Back to Rust Basics](../01-basics/README.md)

[Start: Lifetimes in depth](01-lifetimes/README.md)

[Next part: Rust Design Patterns](../03-patterns/README.md)
