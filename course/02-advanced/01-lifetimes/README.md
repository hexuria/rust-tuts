*Advanced Rust · Deep dive 1 of 9*

# Lifetimes in depth

How the borrow checker turns lifetimes into constraints, and what variance, higher-ranked bounds and the 2024 capture rules mean for the signatures you write. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

**Sections:** [1 · Constraints](#s1) · [2 · Structs and impls](#s2) · [3 · Outlives bounds](#s3) · [4 · 'static](#s4) · [5 · Variance](#s5) · [6 · HRTB](#s6) · [7 · dyn and impl Trait](#s7) · [8 · Borrow checker limits](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## Lifetimes are constraints, not durations

Quick recap of what you already know. Every reference has a lifetime. Since non-lexical lifetimes (NLL), a borrow lasts from where it is created to its last use, not to the closing brace. Elision fills in signatures: each elided input lifetime gets its own parameter, a single input lifetime flows to all elided outputs, and with `&self` or `&mut self` the output gets the lifetime of `self`. When elision cannot decide, you write `'a` yourself, as in `longest`.

### What the borrow checker actually solves

Inside the compiler a lifetime is a *region*: a set of points in the function's control-flow graph (MIR). Each reference type gets a region variable, and the borrow checker collects two kinds of constraints:

- **Liveness constraints:** if a reference may still be used at point P, its region must contain P.
- **Outlives constraints:** `'x: 'y` ("`'x` outlives `'y`") means every point of `'y` is also in `'x`. Assignments, calls and subtyping generate these.

It then finds the smallest regions that satisfy everything, and checks each loan: at every point where the loan's region is live, no conflicting access to the borrowed place may happen, and the owner may not be moved or dropped. An error is a constraint that cannot be met.

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let r = &v[0];      // region of r starts here
    println!("{r}");    // ... and ends here (last use)
    v.push(4);          // fine: no live borrow overlaps this point
    println!("{v:?}");
}
```

Liveness counts implicit uses too. A value whose type implements `Drop` uses its fields when it is dropped at the end of scope, so a borrow stored in it stays live until then:

```rust
struct Guard<'a>(&'a mut i32);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
    }
}

fn main() {
    let mut x = 0;
    let _g = Guard(&mut x);
    println!("{x}"); // error: _g's drop at the end of main still uses the &mut
}
```

```text
error[E0502]: cannot borrow `x` as immutable because it is also borrowed as mutable
```

### Signatures are the contract

Named lifetime parameters on a function are *universal* regions. The body must be correct for every choice the caller could make, knowing only the bounds you declared. At a call site the parameters become fresh inference variables, and the caller is checked against the signature alone. Neither side looks at the other's code. That is what lets the borrow checker work one function at a time.

```rust
fn first<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    x
}

fn main() {
    let s;
    {
        let t = String::from("temporary");
        s = first("hello", &t); // the result is tied to 'a only
    }
    println!("{s}");
}
```

**Quiz:** This `longest` only ever returns `x`. What happens?

```rust
fn longest<'a>(x: &'a str, _y: &'a str) -> &'a str {
    x
}

fn main() {
    let s;
    {
        let t = String::from("temporary");
        s = longest("hello", &t);
    }
    println!("{s}");
}
```

- **A.** It compiles and prints `hello`, because the body never returns `_y`.
- **B.** Error E0597: `` `t` does not live long enough ``.

<details>
<summary>Answer</summary>

**B.** Error E0597: `` `t` does not live long enough ``.

Right. The caller only sees `-> &'a str` with both inputs tied to `'a`, so `&t` must live as long as `s` is used. The body is irrelevant at the call site.

</details>

**Quiz:** Now the other direction. Does this compile?

```rust
fn first<'a, 'b>(_x: &'a str, y: &'b str) -> &'a str {
    y
}

fn main() {
    println!("{}", first("a", "b"));
}
```

- **A.** No: `lifetime may not live long enough`, with a help line suggesting `'b: 'a`.
- **B.** Yes, because both arguments are string literals and therefore `'static`.

<details>
<summary>Answer</summary>

**A.** No: `lifetime may not live long enough`, with a help line suggesting `'b: 'a`.

Right. The body is checked against the signature for every possible `'a` and `'b`, not against this particular call. rustc says the function "was supposed to return data with lifetime `'a` but it is returning data with lifetime `'b`". Note this error has no code.

</details>

### Pitfalls

- Annotations never change how long a value lives. They only state constraints; the compiler accepts or rejects.
- Reusing one lifetime for unrelated inputs over-constrains every caller. Give each input its own lifetime unless the output really can come from either.
- `lifetime may not live long enough` (no error code) almost always means a body, of a function or a closure, cannot satisfy its own signature. Fix the signature or the body, not the caller.
- A type with a `Drop` impl that holds a borrow keeps it live until the value is dropped. Call `drop(guard)` explicitly to end it earlier.

<a id="s2"></a>

## Lifetimes in structs and impls

A struct holding a reference is a *view* into data it does not own, and the lifetime parameter names that data. In `impl<'a> Parser<'a>` the first `<'a>` declares the parameter and the second uses it, exactly like a generic type parameter.

```rust
struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser { input, pos: 0 }
    }

    // Tied to the input, not to the borrow of self.
    fn next_word(&mut self) -> Option<&'a str> {
        let rest = &self.input[self.pos..];
        let rest_trim = rest.trim_start();
        if rest_trim.is_empty() {
            return None;
        }
        let start = self.pos + (rest.len() - rest_trim.len());
        let len = rest_trim.find(' ').unwrap_or(rest_trim.len());
        self.pos = start + len;
        Some(&self.input[start..start + len])
    }
}

fn main() {
    let text = String::from("alpha beta gamma");
    let (a, b);
    {
        let mut p = Parser::new(&text);
        a = p.next_word().unwrap();
        b = p.next_word().unwrap(); // a is still alive here
    } // p is dropped; a and b borrow text, not p
    println!("{a} {b}");
}
```

The return type `Option<&'a str>` is the important choice. If you write `Option<&str>` instead, elision rule three ties the output to `&mut self`, and every returned word keeps the parser mutably borrowed.

**Quiz:** Same parser, but `next_word` returns the elided `Option<&str>`. What happens?

```rust
struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn next_word(&mut self) -> Option<&str> {
        let rest = &self.input[self.pos..];
        let len = rest.find(' ').unwrap_or(rest.len());
        let word = &rest[..len];
        self.pos = (self.pos + len + 1).min(self.input.len());
        Some(word)
    }
}

fn main() {
    let text = String::from("alpha beta");
    let mut p = Parser { input: &text, pos: 0 };
    let a = p.next_word().unwrap();
    let b = p.next_word().unwrap();
    println!("{a} {b}");
}
```

- **A.** It compiles: the words point into `text`, so the compiler knows they don't borrow `p`.
- **B.** Error E0502: cannot borrow `p` as immutable.
- **C.** Error E0499: `` cannot borrow `p` as mutable more than once at a time ``.

<details>
<summary>Answer</summary>

**C.** Error E0499: `` cannot borrow `p` as mutable more than once at a time ``.

Right. The signature says the result borrows `*self` mutably, and `a` is used after the second call, so two mutable borrows overlap. What the body actually returns does not matter.

</details>

**Quiz:** `first_of` builds a parser locally and returns what it produced. Does it compile?

```rust
struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    fn first_word(&self) -> &'a str {
        self.input.split(' ').next().unwrap_or("")
    }
}

fn first_of(text: &str) -> &str {
    let p = Parser { input: text };
    p.first_word()
}

fn main() {
    let s = String::from("hello world");
    println!("{}", first_of(&s));
}
```

- **A.** Yes, it prints `hello`.
- **B.** No, E0515: cannot return value referencing local variable `p`.

<details>
<summary>Answer</summary>

**A.** Yes, it prints `hello`.

Right. `first_word` returns `&'a str`, and `'a` is the lifetime of `text`, so the result outlives the local parser. With the elided `fn first_word(&self) -> &str` you would get exactly E0515, because the result would borrow `p`.

</details>

### The anonymous lifetime `'_`

`'_` means "a lifetime goes here; infer it or elide it". In an impl header it introduces a fresh unnamed parameter, which is handy when the body never names it. In a path it makes a hidden lifetime visible:

```rust
struct Parser<'a> {
    input: &'a str,
}

impl Parser<'_> {
    fn len(&self) -> usize {
        self.input.len()
    }
}

fn make(input: &str) -> Parser<'_> {
    Parser { input }
}

fn main() {
    let p = make("abc");
    assert_eq!(p.len(), 3);
}
```

Two lints are involved when you leave the lifetime out of a path entirely. `elided_lifetimes_in_paths` is allow-by-default (it is part of the `rust_2018_idioms` group), so `fn show(p: &Parser)` compiles silently unless you opt in, in which case it warns `hidden lifetime parameters in types are deprecated`. Separately, `mismatched_lifetime_syntaxes` is warn-by-default and fires when an input and output share a lifetime but spell it differently:

```rust
struct Parser<'a> {
    input: &'a str,
}

fn make(input: &str) -> Parser { // warning: write Parser<'_>
    Parser { input }
}

fn main() {
    let p = make("abc");
    println!("{}", p.input);
}
```

```text
warning: hiding a lifetime that's elided elsewhere is confusing
```

### Pitfalls

- Returning elided `&str` from a `&mut self` method on a view type: callers cannot call another `&mut self` method while holding the result. Return `&'a str` when the data comes from the input.
- Writing `fn bump(&'a mut self)` inside `impl<'a> Parser<'a>`: the mutable borrow must last for all of `'a`, so a second call fails with E0499. Let `self` keep its own elided lifetime.
- Hiding the lifetime as `-> Parser`: it compiles with a warning. Write `Parser<'_>` so readers see the borrow.
- View structs cannot be stored long term or sent to `'static` threads. If you need that, own the data instead.

<a id="s3"></a>

## Outlives bounds and implied bounds

Two forms of bound talk about lifetimes:

- `'b: 'a`: the region `'b` contains `'a` ("`'b` outlives `'a`"). Read the colon as "outlives".
- `T: 'a`: every lifetime that appears inside `T` outlives `'a`. A type with no references, like `i32` or `String`, satisfies `T: 'a` for every `'a`.

```rust
fn pick<'a, 'b: 'a>(_x: &'a str, y: &'b str) -> &'a str {
    y // fine: 'b outlives 'a, so &'b str is usable as &'a str
}

fn main() {
    println!("{}", pick("a", "b"));
}
```

### Implied bounds

A function may assume that every type in its signature is well formed. `&'a T` is only well formed if `T: 'a`, so mentioning `&'a T` gives you `T: 'a` for free. This applies to argument types and to the return type.

**Quiz:** There is no `where` clause. Does `peel` compile?

```rust
fn peel<'a, 'b>(x: &'a &'b str) -> &'a str {
    *x
}

fn main() {
    let s: &str = "hi";
    println!("{}", peel(&s));
}
```

- **A.** Yes: the argument type implies `'b: 'a`.
- **B.** No: it needs `where 'b: 'a`, like `pick` above.

<details>
<summary>Answer</summary>

**A.** Yes: the argument type implies `'b: 'a`.

Right. `&'a &'b str` is only well formed if `&'b str: 'a`, which means `'b: 'a`. That implied bound lets `*x`, a `&'b str`, be returned as `&'a str`.

</details>

Structs get the same treatment at the definition. Since the 2018 edition (RFC 2093, inferred outlives requirements), you no longer write `T: 'a` on a struct that holds `&'a T`; the compiler infers it from the fields. Writing it anyway is harmless, and the allow-by-default lint `explicit_outlives_requirements` reports `outlives requirements can be inferred` if you enable it.

```rust
#[derive(Debug)]
struct Ref<'a, T> {
    r: &'a T, // no `T: 'a` needed on the struct
}

fn wrap<'a, T>(r: &'a T) -> Ref<'a, T> {
    Ref { r } // and none here: implied by the argument type
}

fn main() {
    let x = vec![1, 2];
    let w = wrap(&x);
    println!("{:?}", w.r);
}
```

### Where you must still write the bound

Implied bounds come only from types in signatures, impl headers and struct fields. A type that appears somewhere else, such as an associated type value or an arbitrary `where` clause, gets no help.

**Quiz:** What does rustc say about this impl?

```rust
trait Borrowed<'a> {
    type Out;
}

impl<'a, T> Borrowed<'a> for T {
    type Out = &'a T;
}
```

- **A.** Nothing: `T: 'a` is inferred, as it is for structs.
- **B.** Error E0309: `` the parameter type `T` may not live long enough ``.
- **C.** Error E0310, because `T` has no lifetime and is treated as `'static`.

<details>
<summary>Answer</summary>

**B.** Error E0309: `` the parameter type `T` may not live long enough ``.

Right. The impl header `Borrowed<'a> for T` implies nothing about `T` and `'a`, so `&'a T` is not known to be well formed. The fix the compiler suggests is `impl<'a, T: 'a>`.

</details>

### Pitfalls

- Reading `'b: 'a` backwards. The longer-lived one is on the left.
- Assuming `T: 'a` means "T contains a reference". It is a ceiling on what T may borrow; owned types meet every such bound.
- Adding `T: 'a` to struct definitions out of habit. It has been redundant since 2018.
- Expecting implied bounds from a `where` clause or an associated type. Only signature, impl header and field types imply bounds; elsewhere, write them.

<a id="s4"></a>

## `'static`: the bound versus the reference

`'static` shows up in two places that mean different things:

- `&'static T` is a reference that is valid until the program ends: string literals, `static` items, and leaked allocations.
- `T: 'static` says `T` contains no borrow shorter than `'static`. Every owned type qualifies. It says nothing about how long a particular value lives; you can still drop it a line later.

**Quiz:** Does this compile?

```rust
fn needs_static<T: 'static + std::fmt::Debug>(t: T) -> String {
    format!("{t:?}")
}

fn main() {
    let s = String::from("owned");
    let out = needs_static(s);
    let v = vec![1, 2, 3];
    drop(v); // Vec<i32>: 'static, yet it dies right here
    println!("{out}");
}
```

- **A.** No: `s` is a local, so it is not `'static`.
- **B.** Yes, it prints `"owned"` (with the quotes, from `Debug`).

<details>
<summary>Answer</summary>

**B.** Yes, it prints `"owned"` (with the quotes, from `Debug`).

Right. `String` holds no borrows, so `String: 'static`. Being a local is about where a value lives, not about what its type borrows.

</details>

### Threads: `F: 'static`

`std::thread::spawn` is declared as `spawn<F, T>(f: F) -> JoinHandle<T> where F: FnOnce() -> T + Send + 'static, T: Send + 'static`. The spawned thread may outlive the caller, so the closure may not borrow anything from the caller's stack.

**Quiz:** What happens here?

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(|| {
        println!("{v:?}");
    });
    h.join().unwrap();
}
```

- **A.** Error E0373: the closure may outlive the current function, but it borrows `v`.
- **B.** It compiles, because `join` waits for the thread before `v` is dropped.

<details>
<summary>Answer</summary>

**A.** Error E0373: the closure may outlive the current function, but it borrows `v`.

Right. The full message is `` closure may outlive the current function, but it borrows `v`, which is owned by the current function ``, with a note that the function requires the argument type to outlive `'static`. The suggested fix is `move`.

</details>

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let total = thread::scope(|s| {
        let h = s.spawn(|| v.iter().sum::<i32>()); // borrows v: fine here
        h.join().unwrap()
    });
    println!("{v:?} {total}");
}
```

With a generic payload the requirement lands on the type parameter, and the error code changes to E0310:

```rust
use std::thread;

fn run_in_background<T: Send + std::fmt::Debug>(t: T) {
    thread::spawn(move || println!("{t:?}"));
}

fn main() {
    run_in_background(1);
}
```

```text
error[E0310]: the parameter type `T` may not live long enough
```

### `Box<dyn Trait>` is `'static` by default

A trait object always carries a lifetime bound, and in `Box<dyn Trait>` the default is `'static` (section 7 has the full rules). So boxing a borrowed value into a plain `Box<dyn Display>` fails:

```rust
use std::fmt::Display;

fn boxed(s: &str) -> Box<dyn Display> {
    Box::new(s) // error: needs '1 to outlive 'static
}

fn main() {
    println!("{}", boxed("x"));
}
```

rustc reports `lifetime may not live long enough` and suggests `Box<dyn Display + '_>`, which ties the object to the input.

### Making a real `&'static`

`Box::leak` and `String::leak` give up ownership and hand you a reference that lives forever. The memory is never freed, which is fine for configuration read once at startup.

```rust
fn config_name(from_env: String) -> &'static str {
    Box::leak(from_env.into_boxed_str())
}

fn main() {
    let name: &'static str = config_name(String::from("prod"));
    let via_string: &'static mut str = String::from("leaked").leak();
    std::thread::spawn(move || println!("{name}")).join().unwrap();
    println!("{via_string}");
}
```

### Pitfalls

- Adding `'static` to make an error go away. It pushes the requirement onto every caller, and borrowed data can never meet it.
- Taking `&'static str` parameters for names or keys. That rejects every `String`-backed value; take `&str`, `String` or `impl Into<String>`.
- A field of type `Box<dyn Error>` is `Box<dyn Error + 'static>` and cannot hold an error that borrows.
- Leaking inside a loop or per request leaks memory without bound. Leak once.

<a id="s5"></a>

## Variance

Rust's only subtyping is between lifetimes: if `'long: 'short` then `&'long T` is a subtype of `&'short T`, written `&'long T <: &'short T`. Variance says how that relation passes through a type constructor:

- **Covariant** in `X`: if `A <: B` then `F<A> <: F<B>`. You may shorten.
- **Contravariant**: the relation flips. You may lengthen.
- **Invariant**: no conversion at all; the parameter must match exactly.

A struct's variance in each parameter is inferred from how its fields use that parameter. The table in the cheat sheet lists the standard building blocks; every row was checked.

```rust
fn shorten<'a>(x: &'static str) -> &'a str {
    x // covariant in 'a: &'static str <: &'a str
}

fn shorten_inner<'a, 'b>(x: &'a &'static str) -> &'a &'b str {
    x // covariant in T as well
}

fn main() {
    let local = String::from("x");
    let s: &str = shorten("lit");
    let v: Vec<&str> = vec![s, &local]; // Vec<T> is covariant too
    println!("{v:?} {}", shorten_inner(&"y"));
}
```

### Why `&mut T` must be invariant in `T`

If `&mut T` were covariant in `T`, you could view a `&mut Vec<&'static str>` as a `&mut Vec<&'a str>`, push a short-lived string, and the owner would later read it as `'static` after it was freed. The compiler rejects exactly that conversion:

```rust
fn evil<'a>(v: &mut Vec<&'static str>, s: &'a str) {
    let v2: &mut Vec<&'a str> = v; // error
    v2.push(s);
}

fn main() {
    let mut v = vec!["ok"];
    evil(&mut v, "also ok");
}
```

```text
error: lifetime may not live long enough
  = note: requirement occurs because of a mutable reference to `Vec<&str>`
  = note: mutable references are invariant over their type parameter
```

**Quiz:** `assign` writes through `&mut &'a str`. What happens?

```rust
fn assign<'a>(slot: &mut &'a str, value: &'a str) {
    *slot = value;
}

fn main() {
    let mut r: &'static str = "static";
    {
        let s = String::from("short");
        assign(&mut r, &s);
    }
    println!("{r}");
}
```

- **A.** It compiles and prints `short`.
- **B.** It compiles; `'a` is inferred as the inner block, so `r` is shortened.
- **C.** Error E0597: `` `s` does not live long enough ``.

<details>
<summary>Answer</summary>

**C.** Error E0597: `` `s` does not live long enough ``.

Right. `&mut &'a str` is invariant in `&'a str`, so `'a` must be exactly `'static` (from `r`'s annotation), and then `&s` must be `'static`. rustc even points at the annotation: "type annotation requires that `s` is borrowed for `'static`".

</details>

Interior mutability has the same problem, so `Cell<T>`, `RefCell<T>`, `UnsafeCell<T>` and `Mutex<T>` are all invariant in `T`. For `Cell` the compiler says `` the struct `Cell<T>` is invariant over the parameter `T` ``.

### Contravariance: function arguments

`fn(T)` is contravariant in `T`. A function that accepts any `&'a str` can stand in where a function accepting only `&'static str` is expected, because every caller of the latter passes something that is also a `&'a str`.

```rust
fn widen<'a>(f: fn(&'a str)) -> fn(&'static str) {
    f // fn(&'a str) <: fn(&'static str)
}

fn print_it(s: &str) {
    println!("{s}");
}

fn main() {
    let g: fn(&'static str) = widen(print_it);
    g("called through a widened fn pointer");
}
```

**Quiz:** And the reverse direction?

```rust
fn narrow<'a>(f: fn(&'static str)) -> fn(&'a str) {
    f
}

fn main() {
    fn takes_static(_: &'static str) {}
    let _g = narrow(takes_static);
}
```

- **A.** Compiles: `'static` outlives `'a`, so any conversion toward `'a` is allowed.
- **B.** Error: `lifetime may not live long enough`, requiring `'a` to outlive `'static`.

<details>
<summary>Answer</summary>

**B.** Error: `lifetime may not live long enough`, requiring `'a` to outlive `'static`.

Right. A `fn(&'a str)` may be called with short borrows, but `f` was written for `'static` data only. Contravariance means only lengthening the argument type is allowed, so rustc reports "returning this value requires that `'a` must outlive `'static`".

</details>

### `PhantomData`: declaring a borrow you don't store

A struct built on raw pointers has no reference field, so a lifetime parameter would be unused:

```rust
struct RawSlice<'a, T> {
    ptr: *const T,
    len: usize,
}
```

```text
error[E0392]: lifetime parameter `'a` is never used
```

`PhantomData<&'a T>` is a zero-sized field that tells the compiler "act as if I hold a `&'a T`". That gives the borrow checker a borrow to track and makes the struct covariant in `'a` and `T`, like a real shared reference. (`PhantomData<&'a mut T>` would make it invariant in `T`.)

```rust
use std::marker::PhantomData;

struct RawSlice<'a, T> {
    ptr: *const T,
    len: usize,
    _borrow: PhantomData<&'a T>,
}

impl<'a, T> RawSlice<'a, T> {
    fn new(s: &'a [T]) -> Self {
        RawSlice { ptr: s.as_ptr(), len: s.len(), _borrow: PhantomData }
    }

    fn get(&self, i: usize) -> Option<&'a T> {
        if i < self.len {
            // SAFETY: i is in bounds, and 'a ties us to the source slice.
            Some(unsafe { &*self.ptr.add(i) })
        } else {
            None
        }
    }
}

fn main() {
    let v = vec![10, 20, 30];
    let raw = RawSlice::new(&v);
    assert_eq!(raw.get(1), Some(&20));
    println!("{:?}", raw.get(2));
}
```

**Quiz:** Using the `RawSlice` above, what does this `main` do?

```rust
use std::marker::PhantomData;

struct RawSlice<'a, T> {
    ptr: *const T,
    len: usize,
    _borrow: PhantomData<&'a T>,
}

impl<'a, T> RawSlice<'a, T> {
    fn new(s: &'a [T]) -> Self {
        RawSlice { ptr: s.as_ptr(), len: s.len(), _borrow: PhantomData }
    }
    fn first(&self) -> Option<&'a T> {
        if self.len > 0 { Some(unsafe { &*self.ptr }) } else { None }
    }
}

fn main() {
    let v = vec![1, 2, 3];
    let raw = RawSlice::new(&v);
    drop(v);
    println!("{:?}", raw.first());
}
```

- **A.** Error E0505: `` cannot move out of `v` because it is borrowed ``.
- **B.** It compiles (raw pointers are not tracked) and reads freed memory at run time.

<details>
<summary>Answer</summary>

**A.** Error E0505: `` cannot move out of `v` because it is borrowed ``.

Right. `new` takes `&'a [T]` and returns `RawSlice<'a, T>`, so the struct carries the loan on `v`. Moving `v` into `drop` while `raw` is still used is E0505. That is the whole point of the marker.

</details>

### Pitfalls

- `&'a mut Vec<&'a str>`: reusing the data lifetime for the outer `&mut`. Invariance pins the mutable borrow to the full data lifetime and locks the vector. Exercise 3 is this bug.
- An explicit `&'static` annotation on a variable you later write through `&mut`: invariance forces everything written to be `'static`.
- `Cell`, `RefCell` and `Mutex` are invariant. A `Mutex<&'static str>` cannot be passed where a `Mutex<&'a str>` is expected.
- Raw-pointer views without `PhantomData`: either E0392, or no lifetime at all and nothing stops the view from dangling.

<a id="s6"></a>

## Higher-ranked trait bounds

A bound `for<'a> F: Fn(&'a str) -> &'a str` (usually written `F: for<'a> Fn(...)`) says: for *every* lifetime `'a`, `F` implements this. The callee, not the caller, picks `'a` at each call, which is what you need when the closure will be called with borrows of the callee's own locals.

Elision inside the `Fn(...)` sugar already produces a higher-ranked bound. These two functions have identical bounds:

```rust
fn apply_elided<F: Fn(&str) -> &str>(f: F) -> String {
    let local = String::from("  padded  ");
    f(&local).to_string() // f is called with a borrow of a local
}

fn apply_explicit<F>(f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local = String::from("  padded  ");
    f(&local).to_string()
}

fn main() {
    assert_eq!(apply_elided(str::trim), "padded");
    assert_eq!(apply_explicit(|s| s), "  padded  ");
    println!("ok");
}
```

**Quiz:** What if the lifetime is a parameter of the function instead?

```rust
fn apply<'a, F: Fn(&'a str) -> &'a str>(f: F) -> String {
    let local = String::from("  padded  ");
    f(&local).to_string()
}

fn main() {
    println!("{}", apply(str::trim));
}
```

- **A.** Same as before: it prints `padded`.
- **B.** Error E0597: `` `local` does not live long enough ``.

<details>
<summary>Answer</summary>

**B.** Error E0597: `` `local` does not live long enough ``.

Right. A lifetime parameter on `apply` is chosen by the caller and outlives the whole call, so `&local` would have to live longer than `apply` itself. rustc says "argument requires that `local` is borrowed for `'a`".

</details>

### When you must write `for<'a>`

Elision only works inside the `Fn`, `FnMut` and `FnOnce` sugar. Any other trait bound that has to hold for borrows the function creates internally needs an explicit binder. The classic case is "iterable by reference": you own a collection `C` and want to loop over `&c`.

```rust
use std::collections::BTreeSet;
use std::fmt::Debug;

fn show_twice<C, T>(c: C) -> String
where
    for<'a> &'a C: IntoIterator<Item = &'a T>,
    T: Debug,
{
    let mut out = String::new();
    for x in &c {
        out += &format!("{x:?} ");
    }
    for x in &c {
        out += &format!("{x:?} ");
    }
    out
}

fn main() {
    assert_eq!(show_twice(vec![1, 2]), "1 2 1 2 ");
    assert_eq!(show_twice(BTreeSet::from(["b", "a"])), "\"a\" \"b\" \"a\" \"b\" ");
    println!("{}", show_twice([7u8]));
}
```

Replace the binder with a function parameter `'a` (and add `C: 'a, T: 'a` so only the real problem remains) and you get the same failure as the quiz: `` error[E0597]: `c` does not live long enough ``, labelled "requires that `c` is borrowed for `'a`". The caller's `'a` cannot describe a borrow of a value that lives inside the function.

> Why `Item = &'a T` rather than `for<'a> <&'a C as IntoIterator>::Item: Debug`? The projection form is accepted at the definition, but with rustc 1.97 calling it with a `Vec` fails with E0277 and a note that "this is a known limitation of the trait solver that will be lifted in the future". Naming the item type sidesteps it.

### Closures that return references

A closure gets a higher-ranked signature only when its expected type comes from a bound. Annotating the types yourself does not do it: in `|s: &str| -> &str` the two elided lifetimes are separate, unrelated regions.

```rust
fn main() {
    let first_word = |s: &str| -> &str { s.split(' ').next().unwrap_or("") };
    println!("{}", first_word("hello world"));
}
```

```text
error: lifetime may not live long enough
   returning this value requires that `'1` must outlive `'2`
```

On stable, the fix is to pass the closure through a function whose bound supplies the signature:

```rust
fn hrtb<F: for<'a> Fn(&'a str) -> &'a str>(f: F) -> F {
    f
}

fn main() {
    let first_word = hrtb(|s| s.split(' ').next().unwrap_or(""));
    let owned = String::from("hello world");
    assert_eq!(first_word(&owned), "hello");
    println!("{}", first_word("a b"));
}
```

### Pitfalls

- Putting the lifetime on the function (`fn f<'a, F: Fn(&'a T)>`) when `F` is called with borrows of locals. Use the elided form or `for<'a>`.
- Writing `for<'a>` on `Fn` bounds that elision already covers. Harmless, but noise.
- Annotating closure parameters and return types to "help" inference when references are returned. Let a bound provide the type instead.
- Bounding `<&'a C as IntoIterator>::Item` directly under `for<'a>`. Bind `Item = &'a T` to avoid the trait-solver limitation.

<a id="s7"></a>

## Trait object lifetimes and `impl Trait` capture

### Default object lifetime bounds

Every trait object type has a lifetime bound: `dyn Trait + 'x` may hold borrows that live at least `'x`. When you omit it, the default depends on the containing type:

- `Box<dyn Trait>` means `Box<dyn Trait + 'static>`. The default does not change inside other containers, so `Vec<Box<dyn Trait>>` holds `'static` objects too.
- `&'a dyn Trait` and `&'a mut dyn Trait` mean `dyn Trait + 'a`.

```rust
use std::fmt::Display;

struct Holder<'a> {
    items: Vec<Box<dyn Display + 'a>>, // without + 'a this would be 'static
}

fn describe(d: &dyn Display) -> String {
    d.to_string() // &'r dyn Display is &'r (dyn Display + 'r)
}

fn main() {
    let name = String::from("borrowed");
    let mut h = Holder { items: Vec::new() };
    h.items.push(Box::new(42));
    h.items.push(Box::new(&name)); // &String: Display, but not 'static
    let joined: Vec<String> = h.items.iter().map(|d| describe(d.as_ref())).collect();
    println!("{joined:?}");
}
```

Drop the `+ 'a` (and the struct's lifetime) and pushing `Box::new(&name)` fails with E0597. rustc spells the rule out in a note: `` due to object lifetime defaults, `Box<dyn std::fmt::Display>` actually means `Box<(dyn std::fmt::Display + 'static)>` ``.

### `impl Trait` in return position: what gets captured

A return-position `impl Trait` is an opaque type. Which generic parameters it *captures* decides what the caller must keep borrowed while holding the value. In edition 2024, it captures every generic parameter in scope, lifetimes included, even elided ones. In edition 2021 it captured type parameters but only the lifetimes named in its bounds, which is why this compiles on 2024 and fails on 2021 with E0700 (`` hidden type for `impl Iterator<Item = i32>` captures lifetime that does not appear in bounds ``):

```rust
fn evens(v: &[i32]) -> impl Iterator<Item = i32> {
    v.iter().copied().filter(|x| x % 2 == 0)
}

fn main() {
    let v = vec![1, 2, 3, 4];
    let e: Vec<i32> = evens(&v).collect();
    println!("{e:?}");
}
```

The flip side is over-capturing: the opaque type is assumed to borrow `v` even when the hidden type does not.

**Quiz:** `0..v.len()` borrows nothing. Edition 2024: what happens?

```rust
fn indices(v: &[i32]) -> impl Iterator<Item = usize> {
    0..v.len()
}

fn main() {
    let mut v = vec![1, 2, 3];
    let it = indices(&v);
    v.push(4);
    for i in it {
        println!("{i}");
    }
}
```

- **A.** Error E0502: cannot borrow `v` as mutable because it is also borrowed as immutable.
- **B.** It prints 0, 1, 2: the hidden type is `Range<usize>`, which holds no borrow.

<details>
<summary>Answer</summary>

**A.** Error E0502: cannot borrow `v` as mutable because it is also borrowed as immutable.

Right. Callers only see the opaque type, and in 2024 it captures the elided lifetime of `v`. rustc adds a note that "this call may capture more lifetimes than intended, because Rust 2024 has adjusted the `impl Trait` lifetime capture rules" and suggests `+ use<>`.

</details>

### Precise capturing with `use<..>`

Stable since Rust 1.82, a `use<..>` bound lists exactly which generic parameters the opaque type captures. `use<>` captures none.

**Quiz:** Add `+ use<>` and keep the same `main`. Now?

```rust
fn indices(v: &[i32]) -> impl Iterator<Item = usize> + use<> {
    0..v.len()
}

fn main() {
    let mut v = vec![1, 2, 3];
    let it = indices(&v);
    v.push(4);
    let got: Vec<usize> = it.collect();
    println!("{got:?} {v:?}");
}
```

- **A.** Still E0502: `use<>` only affects type parameters.
- **B.** It compiles and prints `[0, 1, 2] [1, 2, 3, 4]`.

<details>
<summary>Answer</summary>

**B.** It compiles and prints `[0, 1, 2] [1, 2, 3, 4]`.

Right. The opaque type no longer captures the input lifetime, so the borrow of `v` ends when `indices` returns. The range was computed from the old length, hence `[0, 1, 2]`.

</details>

You can also capture some lifetimes and not others:

```rust
fn tail<'a, 'b>(data: &'a str, _sep: &'b str) -> impl Iterator<Item = char> + use<'a> {
    data.chars().skip(1)
}

fn main() {
    let data = String::from("xyz");
    let it;
    {
        let sep = String::from(",");
        it = tail(&data, &sep);
    } // sep is gone; the iterator only captured 'a
    let s: String = it.collect();
    println!("{s}");
}
```

Without `use<'a>`, 2024 captures `'b` as well and this fails with E0597 `` `sep` does not live long enough ``. Two rules keep `use<..>` honest:

- It is checked. If the hidden type does borrow a parameter you left out, you get E0700 (`hidden type ... captures lifetime that does not appear in bounds`).
- It must list every type parameter in scope. Omitting one is an error: `` `impl Trait` must mention all type parameters in scope in `use<...>` ``, with the note "currently, all type parameters are required to be mentioned".

```rust
fn count<T>(items: Vec<T>) -> impl Fn() -> usize + use<> { // error: T missing
    let n = items.len();
    move || n
}

fn main() {
    println!("{}", count(vec![1, 2])());
}
```

### Pitfalls

- `Box<dyn Trait>` in a field or return type when the object borrows. Add `+ 'a` or `+ '_`.
- Moving a crate to edition 2024 can break callers through over-capturing. The allow-by-default `impl_trait_overcaptures` lint (in the `rust_2024_compatibility` group) flags affected signatures before you switch.
- `use<>` is not a way to lie: the hidden type is checked against it.
- Forgetting a type parameter in `use<..>`. Lifetimes are optional there; type parameters are not.

<a id="s8"></a>

## Where the borrow checker says no

NLL accepts far more than the old lexical checker, but one pattern it still rejects is famous enough to have a name: *NLL problem case #3*, a function that conditionally returns a borrow.

**Quiz:** If the key is present, return it; otherwise insert and return. What does rustc say?

```rust
use std::collections::HashMap;

fn get_or_insert(map: &mut HashMap<u32, String>, k: u32) -> &String {
    if let Some(v) = map.get(&k) {
        return v;
    }
    map.insert(k, String::from("new"));
    map.get(&k).unwrap()
}

fn main() {
    let mut m = HashMap::new();
    println!("{}", get_or_insert(&mut m, 1));
}
```

- **A.** Nothing: on the insert path the `get` borrow is clearly dead.
- **B.** Error E0499, two mutable borrows of `*map`.
- **C.** Error E0502: `` cannot borrow `*map` as mutable because it is also borrowed as immutable ``.

<details>
<summary>Answer</summary>

**C.** Error E0502: `` cannot borrow `*map` as mutable because it is also borrowed as immutable ``.

Right. The label explains it: "returning this value requires that `*map` is borrowed for `'1`". The `get_mut` version of the same function gives E0499 twice (for `insert` and the final `get_mut`).

</details>

### Why NLL rejects it

Returning `v` requires its region to outlive `'1`, the anonymous lifetime of the returned reference. `'1` is a universal region: it contains every point in the function body, plus the caller's continuation. So the region of the `get` loan must also contain every point in the body, including the `insert` on the other branch. NLL's regions are sets of points, not "points on the path where the loan flowed", so it cannot see that the loan only escapes on the early-return path.

The same logic inside one function, where nothing is returned, is fine, because the loan's region is then just the points where `v` is live:

```rust
use std::collections::HashMap;

fn main() {
    let mut map: HashMap<u32, String> = HashMap::new();
    let k = 1;
    if let Some(v) = map.get(&k) {
        println!("found {v}");
    } else {
        map.insert(k, String::from("new"));
    }
    assert_eq!(map[&k], "new");
}
```

Polonius, the next-generation borrow checker being developed for rustc, reasons about which loans flow where and is designed to accept case #3. Until it ships on stable, use one of these:

```rust
use std::collections::HashMap;

// 1. Look up twice: the first lookup's borrow does not flow into the return value.
fn get_or_insert_twice(map: &mut HashMap<u32, String>, k: u32) -> &String {
    if !map.contains_key(&k) {
        map.insert(k, String::from("new"));
    }
    map.get(&k).unwrap()
}

// 2. Entry API: one lookup, one borrow.
fn get_or_insert_entry(map: &mut HashMap<u32, String>, k: u32) -> &mut String {
    map.entry(k).or_insert_with(|| String::from("new"))
}

// 3. Return an index instead of a reference.
fn find_or_push(v: &mut Vec<String>, s: &str) -> usize {
    if let Some(i) = v.iter().position(|x| x == s) {
        return i;
    }
    v.push(s.to_string());
    v.len() - 1
}

fn main() {
    let mut m = HashMap::new();
    m.insert(1, String::from("old"));
    assert_eq!(get_or_insert_twice(&mut m, 1), "old");
    get_or_insert_entry(&mut m, 3).push('!');
    assert_eq!(m[&3], "new!");
    let mut v = vec![String::from("a")];
    let i = find_or_push(&mut v, "b");
    assert_eq!(v[i], "b");
    println!("ok");
}
```

The index version matters because the reference-returning `find_or_push<'a>(v: &'a mut Vec<String>, s: &str) -> &'a String` hits the same E0502.

### Pitfalls

- Reaching for `unsafe` to silence case #3. The safe workarounds cost at most one extra lookup.
- `entry` takes the key by value. With `String` keys that means building an owned key even on a hit; `contains_key` plus `get` can take `&str`.
- Indices avoid borrow coupling but go stale if the vector is reordered or shrunk.
- Assuming the checker is path-sensitive across a `return`. Inside a body it effectively is (NLL tracks liveness); across the function boundary it is not.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Try each in the Playground before opening the solution.

### 1. One lifetime or two? [Level 1]

This fails with E0597 `` `value_src` does not live long enough ``. Change only the struct and impl (not `main`) so it compiles, and explain why one lifetime was the wrong choice.

```rust
struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

impl<'a> Pair<'a> {
    fn key(&self) -> &'a str {
        self.key
    }
}

fn main() {
    let key_src = String::from("host");
    let k;
    {
        let value_src = String::from("localhost");
        let p = Pair { key: &key_src, value: &value_src };
        assert_eq!(p.value, "localhost");
        k = p.key();
    }
    assert_eq!(k, "host");
}
```

<details>
<summary>Hint</summary>

With one lifetime, `'a` is inferred as the intersection of both borrows, so anything returned as `&'a str` dies with `value_src`.

</details>

<details>
<summary>Show solution</summary>

```rust
struct Pair<'k, 'v> {
    key: &'k str,
    value: &'v str,
}

impl<'k, 'v> Pair<'k, 'v> {
    fn key(&self) -> &'k str {
        self.key
    }
}

fn main() {
    let key_src = String::from("host");
    let k;
    {
        let value_src = String::from("localhost");
        let p = Pair { key: &key_src, value: &value_src };
        assert_eq!(p.value, "localhost");
        k = p.key();
    }
    assert_eq!(k, "host");
    println!("{k}");
}
```

Separate lifetimes let `key()` promise only what it needs: a borrow of the key's source. One lifetime is fine (and simpler) when both fields always come from the same buffer; use two when they come from independent sources and callers need to keep one longer than the other.

</details>

### 2. A tokenizer whose tokens outlive it [Level 2]

Write `struct Tokens<'a>` and `fn tokens(input: &str) -> Tokens<'_>` implementing `Iterator` over whitespace-separated tokens, such that tokens remain usable after the iterator is dropped and while you keep calling `next`. Do not use `split_whitespace`.

<details>
<summary>Hint</summary>

Store the unconsumed remainder as `rest: &'a str`, set `type Item = &'a str`, and use `split_at` so both halves keep lifetime `'a`.

</details>

<details>
<summary>Show solution</summary>

```rust
struct Tokens<'a> {
    rest: &'a str,
}

fn tokens(input: &str) -> Tokens<'_> {
    Tokens { rest: input }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            self.rest = trimmed;
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (tok, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(tok)
    }
}

fn main() {
    let src = String::from("  let x =  42 ;");
    let first;
    let all: Vec<&str>;
    {
        let mut it = tokens(&src);
        first = it.next().unwrap();
        let second = it.next().unwrap(); // first is still usable
        assert_eq!((first, second), ("let", "x"));
        all = tokens(&src).collect();
    } // both iterators are gone
    assert_eq!(first, "let");
    assert_eq!(all, ["let", "x", "=", "42", ";"]);
    assert_eq!(tokens("   ").next(), None);
    println!("{all:?}");
}
```

`Iterator::next` takes `&mut self`, but the item type names `'a`, the input's lifetime, so items never borrow the iterator. That is also why `Iterator` can't express items borrowing from the iterator itself (the "lending iterator" problem).

</details>

### 3. Fix the invariance trap [Level 3]

This fails with E0499 on the second `add` and E0502 on `names.len()`. Fix the signature of `add` only, and explain the role of variance.

```rust
fn add<'a>(names: &'a mut Vec<&'a str>, name: &'a str) {
    names.push(name);
}

fn main() {
    let alice = String::from("alice");
    let bob = String::from("bob");
    let mut names = Vec::new();
    add(&mut names, &alice);
    add(&mut names, &bob);
    println!("{}", names.len());
}
```

<details>
<summary>Hint</summary>

The outer `&mut` and the strings inside the vector have nothing to do with each other. Why can't the compiler shrink the inner `'a` to make room?

</details>

<details>
<summary>Show solution</summary>

```rust
fn add<'a>(names: &mut Vec<&'a str>, name: &'a str) {
    names.push(name);
}

fn main() {
    let alice = String::from("alice");
    let bob = String::from("bob");
    let mut names = Vec::new();
    add(&mut names, &alice);
    add(&mut names, &bob);
    assert_eq!(names, ["alice", "bob"]);
    println!("{}", names.len());
}
```

`&'a mut Vec<&'a str>` is invariant in `Vec<&'a str>`, so `'a` must equal the vector's element lifetime exactly, and that lifetime spans every later use of `names`. The first mutable borrow therefore lasts until the end, which blocks the second call and the read. Giving the outer reference its own elided lifetime lets each call borrow briefly.

</details>

### 4. Iterate a generic collection by reference [Level 4]

This fails with E0597 `` `c` does not live long enough ``. Make `count_and_len` accept any owned collection of `String` that can be iterated by reference (`Vec`, arrays, `VecDeque`), without cloning and without changing the body.

```rust
fn count_and_len<'a, C: 'a>(c: C) -> (usize, usize)
where
    &'a C: IntoIterator<Item = &'a String>,
{
    let count = (&c).into_iter().count();
    let mut len = 0;
    for s in &c {
        len += s.len();
    }
    (count, len)
}

fn main() {
    println!("{:?}", count_and_len(vec![String::from("ab")]));
}
```

<details>
<summary>Hint</summary>

Who picks `'a`? The borrows of `c` are created inside the function, after the caller has made its choice.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::VecDeque;

fn count_and_len<C>(c: C) -> (usize, usize)
where
    for<'a> &'a C: IntoIterator<Item = &'a String>,
{
    let count = (&c).into_iter().count();
    let mut len = 0;
    for s in &c {
        len += s.len();
    }
    (count, len)
}

fn main() {
    assert_eq!(count_and_len(vec![String::from("ab"), String::from("cde")]), (2, 5));
    assert_eq!(count_and_len([String::from("x"), String::new()]), (2, 1));
    assert_eq!(count_and_len(VecDeque::from([String::from("four")])), (1, 4));
    assert_eq!(count_and_len(Vec::<String>::new()), (0, 0));
    println!("ok");
}
```

The higher-ranked bound says `&C` is iterable for every lifetime, so each internal borrow of `c` picks its own short lifetime. With a function parameter `'a`, the caller's choice outlives the whole call and no borrow of a local can satisfy it.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Regions:** lifetimes are sets of program points; the checker solves outlives and liveness constraints, then checks loans.
- **Contract:** callers check against signatures, bodies check against signatures. Neither sees the other.
- **View structs:** return `&'a T` (input lifetime) rather than elided `&T` (tied to `self`) when the data comes from the input.
- **Bounds:** `'b: 'a` and `T: 'a`; implied by types in signatures, impl headers and fields, never by associated type values.
- **`'static`:** `T: 'static` means "borrows nothing short-lived", not "lives forever".
- **Variance:** shared references shorten freely; anything you can write through is invariant.
- **HRTB:** if the callee creates the borrow, the lifetime belongs inside `for<'a>`, not on the function.
- **2024 RPIT:** captures everything in scope; trim with `use<..>`.

| Type | Variance | Typical error when you get it wrong |
|---|---|---|
| `&'a T` | covariant in `'a` and `T` | E0597 / E0515 when the borrow is too short |
| `&'a mut T` | covariant in `'a`, invariant in `T` | "mutable references are invariant over their type parameter" |
| `Box<T>`, `Vec<T>`, `*const T`, `PhantomData<T>` | covariant in `T` | rarely a problem |
| `*mut T`, `Cell<T>`, `RefCell<T>`, `UnsafeCell<T>`, `Mutex<T>` | invariant in `T` | "lifetime may not live long enough", note "invariant over the parameter" |
| `fn(T) -> U` | contravariant in `T`, covariant in `U` | "lifetime may not live long enough" when narrowing an argument |
| `Box<dyn Trait>` | means `+ 'static` | E0597 "coercion requires ... borrowed for 'static" |
| `&'a dyn Trait` | means `+ 'a` | "lifetime may not live long enough" if widened to 'static |
| generic `T` needs a bound | `T: 'a` / `T: 'static` | E0309 / E0310 "the parameter type `T` may not live long enough" |

**Quiz:** Last one. `&mut Vec<&'a str>` is invariant in the element type. Does this compile?

```rust
fn add_default<'a>(v: &mut Vec<&'a str>, fallback: &'static str) {
    v.push(fallback);
}

fn main() {
    let local = String::from("local");
    let mut v = vec![local.as_str()];
    add_default(&mut v, "default");
    println!("{v:?}");
}
```

- **A.** Yes, it prints `["local", "default"]`.
- **B.** No: invariance forbids putting a `&'static str` into a `Vec<&'a str>`.

<details>
<summary>Answer</summary>

**A.** Yes, it prints `["local", "default"]`.

Right. Invariance constrains the *container's* type parameter: you can't reinterpret `&mut Vec<&'static str>` as `&mut Vec<&'a str>`. The value being pushed is a plain `&'static str`, which is covariant and shortens to `&'a str`.

</details>

---

Further reading: [The Book: validating references with lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) · [Reference: lifetime elision and default object lifetimes](https://doc.rust-lang.org/reference/lifetime-elision.html) · [Reference: subtyping and variance](https://doc.rust-lang.org/reference/subtyping.html) · [Reference: trait and lifetime bounds](https://doc.rust-lang.org/reference/trait-bounds.html) · [Nomicon: subtyping and variance](https://doc.rust-lang.org/nomicon/subtyping.html) · [Nomicon: higher-rank trait bounds](https://doc.rust-lang.org/nomicon/hrtb.html) · [Edition guide: RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html) · [std: PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) · [Error index: E0597](https://doc.rust-lang.org/error_codes/E0597.html)

[Back to the Advanced Rust overview](../README.md)

[Next: Traits and generics](../02-traits-generics/README.md)
