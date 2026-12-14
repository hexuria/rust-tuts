*Rust Basics · Deep dive 5 of 8*

# Ownership, properly

Ownership is how Rust frees memory and other resources deterministically without a garbage collector. This page covers the rules, what a move really does at runtime, `Copy` vs `Clone`, `Drop`, partial moves, closures, and the three borrow-checker errors you will meet most. Every snippet was checked against Rust 2021; paste any of them into the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · Rules & memory](#s1) · [2 · Moves](#s2) · [3 · Copy vs Clone](#s3) · [4 · Drop & RAII](#s4) · [5 · Partial moves](#s5) · [6 · Loops & closures](#s6) · [7 · Vec ownership](#s7) · [8 · E0382 / E0505 / E0507](#s8) · [Exercises](#ex) · [Cheat-sheet](#recap)

<a id="s1"></a>

## The three rules, and where values live

The whole system rests on three rules from [the Book](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html):

1. Each value in Rust has an **owner** (a variable, a field, a collection slot, a temporary).
2. There can be only **one owner at a time**.
3. When the owner goes **out of scope**, the value is dropped.

Those rules matter most for values that own a resource, such as heap memory. An `i32` is four bytes that live wherever the variable lives (on the stack for a local). A `String` is a small fixed-size header (pointer, length, capacity: three `usize`s, 24 bytes on a 64-bit target) that lives on the stack, plus a heap buffer holding the bytes. The header *owns* the buffer: someone has to free it exactly once.

#### Stack (main's frame)

**n**

: i32 = 42

4 bytes, inline

**s**

: String

ptr →

len = 5

cap = 5

#### Heap

allocation owned by

**s**

h

e

l

l

o

Freed when `s` is dropped. If two variables both thought they owned it, it would be freed twice.

```rust
use std::mem::size_of;

fn main() {
    let n: i32 = 42;
    let s = String::from("hello");
    println!("{} {}", size_of::<i32>(), size_of::<String>()); // 4 24 (64-bit)
    println!("{} {}", s.len(), s.capacity());               // 5 5
}   // s dropped here: heap buffer freed. n needs no cleanup.
```

That is the real reason `String` and `i32` behave differently on assignment: copying the four bytes of an `i32` gives you a fully independent value, but copying the 24-byte header of a `String` would give you two headers pointing at one buffer. Rust resolves that by *moving* instead (Section 2).

> "Stack vs heap" is a useful intuition, not the definition. The rule is about types that own something and need cleanup. A `String` stored in a `Box` has its header on the heap too; what matters is that exactly one owner frees it.

**Quiz:** After `let s = String::from("hello");` inside a function, which is accurate?

- **A.** All of it (header and bytes) is on the stack, because `s` is a local
- **B.** A 24-byte header (ptr, len, cap) is on the stack; the 5 bytes are in a heap allocation the header owns
- **C.** The whole `String` is on the heap and `s` is a garbage-collected reference to it

<details>
<summary>Answer</summary>

**B.** A 24-byte header (ptr, len, cap) is on the stack; the 5 bytes are in a heap allocation the header owns

Right. The header has a size known at compile time, so it lives in the frame. The text can grow, so it lives in a heap buffer, and the header is responsible for freeing it.

</details>

### Pitfalls

- Thinking ownership is about memory only. Files, sockets, mutex guards and locks follow the same rules.
- Assuming `&str` owns its text. It is a borrowed view (pointer + length) into memory someone else owns.

<a id="s2"></a>

## Move semantics: assignment, calls, returns

For a type that is not `Copy`, every by-value use transfers ownership. Three places it happens:

```rust
fn takes(s: String) -> usize { s.len() }           // s dropped at the end of takes
fn gives() -> String { String::from("fresh") }       // ownership moves out to the caller
fn takes_and_gives(mut s: String) -> String {
    s.push('!');
    s                                                   // handed back
}

fn main() {
    let s1 = String::from("hi");
    let s2 = s1;                 // 1. assignment: s1 moved into s2
    let n = takes(s2);           // 2. call: s2 moved into the parameter
    let g = gives();              // 3. return: the caller becomes the owner
    let g = takes_and_gives(g);  // move in, move back out (rebinding with shadowing)
    println!("{n} {g}");         // 2 fresh!
    // println!("{s1}");  // error[E0382]: borrow of moved value: `s1`
}
```

Notice `mut` on the parameter: mutability belongs to the *binding*, not the value. Once you own something you can rebind it as mutable.

### What a move costs at runtime

A move is a shallow bitwise copy of the value itself (for `String`, the 24-byte header), after which the compiler treats the source as uninitialised. The heap buffer is not touched, and no destructor runs for the source. The check is entirely static: there is no runtime "moved" flag on the value. (When a move happens only on some paths, the compiler inserts a hidden drop flag on the stack so it knows whether to drop at scope end.) The optimizer often removes the copy entirely.

Returning ownership through tuples (`fn f(s: String) -> (String, usize)`) works but is clumsy; it's the pattern that motivates borrowing, covered in the next deep dive.

**Quiz:** Predict the result:

```rust
fn pass(s: String) -> String { s }

let a = String::from("x");
let b = pass(a);
let a = b.clone() + "y";
println!("{a} {b}");
```

- **A.** error[E0382]: `a` was moved into `pass`
- **B.** Prints `xy x`
- **C.** Prints `xy xy`

<details>
<summary>Answer</summary>

**B.** Prints `xy x`

Right. The original `a` was moved, but the second `let a` is a brand-new binding (shadowing), so nothing touches the moved one. `b.clone() + "y"` consumes the clone, so `b` is still `"x"`.

</details>

**Quiz:** What happens at runtime on `let t = s;` when `s: String`?

- **A.** The heap bytes are copied into a new allocation for `t`
- **B.** `s`'s pointer is set to null so its destructor does nothing
- **C.** At most the 24-byte header is copied; `s` is statically invalid from then on and is never dropped

<details>
<summary>Answer</summary>

**C.** At most the 24-byte header is copied; `s` is statically invalid from then on and is never dropped

Right. Moves are shallow and the bookkeeping is done by the compiler. Only `t` will be dropped, so the buffer is freed exactly once.

</details>

### Pitfalls

- Passing a `String` to a function that only reads it. Take `&str` instead and the caller keeps ownership.
- Expecting a moved-from variable to be "empty". It isn't empty; it's unusable until you assign it a new value (`s = String::new();` on a `let mut s` makes it usable again).

<a id="s3"></a>

## Copy vs Clone

`Clone` is an explicit, possibly expensive duplicate: you call `.clone()` and the type decides what it means (for `String`, a new heap allocation). `Copy` is a marker trait meaning "a bitwise copy is a complete, independent duplicate". For `Copy` types, assignment and passing copy instead of move, implicitly. `Copy` requires `Clone` (it is `trait Copy: Clone`).

**Copy types in std:** all integers and floats, `bool`, `char`, `()`, shared references `&T` (for any `T`), raw pointers, function pointers and non-capturing closures (and closures whose captures are all `Copy`), plus tuples and arrays whose elements are all `Copy`. **Never Copy:** `String`, `Vec<T>`, `Box<T>`, `&mut T` (copying it would create two live mutable references), and any type with a `Drop` impl.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point { x: i32, y: i32 }   // all fields Copy, so the derive is allowed

let p = Point { x: 1, y: 2 };
let q = p;                      // copied, not moved
println!("{:?} {:?}", p, q);    // both usable

let t = (1, 'c', true);          // (i32, char, bool) is Copy
let t2 = t;

let g = String::from("own");
let r: &String = &g;
let r2 = r;                     // &T is Copy: r and r2 both usable
let g2 = g.clone();             // explicit deep copy: new heap buffer
```

Opting in is a design decision: once a public type is `Copy`, removing it is a breaking change, and adding a non-`Copy` field later becomes impossible. Derive it for small plain-data types (coordinates, IDs, flags).

**Quiz:** Does this compile?

```rust
#[derive(Clone, Copy)]
struct Person { name: String }
```

- **A.** Yes; copies of `Person` will share the name
- **B.** No: error[E0204], the trait `Copy` cannot be implemented for this type
- **C.** Yes, but `Copy` silently falls back to `Clone` for the `String`

<details>
<summary>Answer</summary>

**B.** No: error[E0204], the trait `Copy` cannot be implemented for this type

Right. A type can be `Copy` only if every field is `Copy`. `String` isn't, so the compiler rejects the derive and points at the field.

</details>

**Quiz:** Which of these types is `Copy`?

- **A.** `&mut i32`
- **B.** `(u8, &str, [f64; 3])`
- **C.** `[String; 2]`

<details>
<summary>Answer</summary>

**B.** `(u8, &str, [f64; 3])`

Right. `u8`, `&str` (a shared reference) and an array of `f64` are all `Copy`, so the tuple is too.

</details>

### Pitfalls

- `Copy` and `Drop` are mutually exclusive: implementing both is error E0184.
- Sprinkling `.clone()` to silence the borrow checker. It's correct, but each clone of a `String` or `Vec` is an allocation; reach for a borrow first.
- Large `Copy` arrays (`[u8; 4096]`) are copied in full on every by-value use. That's legal but can be slow.

<a id="s4"></a>

## Drop and scope-based cleanup (RAII)

When an owner goes out of scope, Rust calls the value's destructor: first `Drop::drop` if the type implements it, then the drops of its fields. This is RAII: acquiring a resource is tied to creating a value, and releasing it is tied to that value's end of life. `Vec` frees its buffer, `File` closes its descriptor, `MutexGuard` unlocks, all without a `finally`.

The order is fixed and worth memorising:

- Local variables drop in **reverse** order of declaration.
- Struct fields drop in **declaration** order (after the struct's own `drop`, if any).
- `Vec` and array elements drop in **index** order.
- `let _ = expr;` does not bind, so a temporary created there is dropped at the end of that statement. `let _x = expr;` does bind, and lives to the end of scope.

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
struct Pair { first: Noisy, second: Noisy }

fn main() {
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        {
            let _c = Noisy("c");
            println!("inner scope ends");
        }                               // drop c
        let _ = Noisy("temp");          // drop temp, immediately
        let d = Noisy("d");
        drop(d);                        // drop d, now (moved into std::mem::drop)
        println!("outer scope ends");
    }                                   // drop b, then drop a (reverse order)
    {
        let _pair = Pair { first: Noisy("first"), second: Noisy("second") };
        let _v = vec![Noisy("v0"), Noisy("v1")];
        println!("--");
    }   // _v first (declared last): v0, v1; then _pair's fields: first, second
}
```

Output:

```text
inner scope ends
drop c
drop temp
drop d
outer scope ends
drop b
drop a
--
drop v0
drop v1
drop first
drop second
```

> You can't call `x.drop()` yourself (error E0040, explicit destructor calls not allowed), because the compiler would then drop it a second time at scope end. Use `drop(x)`, which takes ownership.

**Quiz:** How is `std::mem::drop` implemented?

- **A.** `pub fn drop<T>(_x: T) {}`, an empty function
- **B.** It calls a compiler intrinsic that frees the value's memory
- **C.** It calls `Drop::drop(&mut x)` and then marks `x` as freed

<details>
<summary>Answer</summary>

**A.** `pub fn drop<T>(_x: T) {}`, an empty function

Right. It takes its argument by value, so ownership moves into the function, and the parameter goes out of scope at the closing brace. Ordinary scope rules do the work. For a `Copy` type it does nothing useful, because it receives a copy.

</details>

**Quiz:** In the demo, why is "drop temp" printed before "drop d" and before "outer scope ends"?

- **A.** Because `_`-prefixed names are dropped early
- **B.** Because `let _ =` doesn't bind, so the temporary has no owner beyond that statement
- **C.** Because the optimizer reorders drops of unused values

<details>
<summary>Answer</summary>

**B.** Because `let _ =` doesn't bind, so the temporary has no owner beyond that statement

Right. `_` is a wildcard pattern, not a variable. The temporary is dropped at the end of the statement. Writing `let _guard = lock.lock();` keeps a guard alive; `let _ = lock.lock();` unlocks immediately, a classic bug.

</details>

### Pitfalls

- Relying on destructors for correctness in the presence of `std::mem::forget` or reference cycles with `Rc`: leaking is safe in Rust, so `drop` is not guaranteed to run.
- Panicking inside `drop` while already unwinding aborts the process.

<a id="s5"></a>

## Partial moves out of structs

Ownership is tracked per field. You can move one field out of a struct you own; the struct as a whole becomes unusable, but the fields you didn't move are still yours.

```rust
#[derive(Debug)]
struct Person { name: String, age: u32 }

let p = Person { name: String::from("Ana"), age: 30 };
let name = p.name;            // moves just the name field
println!("{name} {}", p.age);  // fine: age was never moved (and it's Copy anyway)
// println!("{:?}", p);        // error[E0382]: borrow of partially moved value: `p`

// Destructure but borrow some fields with `ref`, so nothing is moved:
let p2 = Person { name: String::from("Bo"), age: 4 };
let Person { ref name, age } = p2;   // name: &String, age: u32 (copied)
println!("{name} {age} {:?}", p2);    // p2 still whole
```

The same happens with `match` and `if let`: binding a non-`Copy` payload by value moves it out of the scrutinee.

```rust
let opt = Some(String::from("o"));
if let Some(s) = &opt { println!("{s}"); }   // match on a reference: s is &String
println!("{:?}", opt);                      // still usable
// With `if let Some(s) = opt`, the line above would be
// error[E0382]: borrow of partially moved value: `opt`
```

**Quiz:** After `let name = p.name;`, which line compiles?

- **A.** `let q = p;`
- **B.** `let a = p.age;`
- **C.** `println!("{:?}", p);`

<details>
<summary>Answer</summary>

**B.** `let a = p.age;`

Right. Only the `name` field is gone; `p.age` is intact. Using `p` as a whole would need all fields.

</details>

### Pitfalls

- You cannot move a field out of a type that implements `Drop`: error E0509, "cannot move out of type `Guard`, which implements the `Drop` trait". Its `drop` needs every field. Use `std::mem::take` / `Option::take` on a `&mut` instead.
- You cannot partially move out of something behind a reference (`&self`, `&Person`): that's E0507, see Section 8.

<a id="s6"></a>

## Moving in loops and into closures

### Loops

A loop body runs many times, but a value can be moved only once. The compiler's message says so explicitly.

```rust
fn consume(s: String) { println!("{s}"); }

let s = String::from("hi");
for _ in 0..3 {
    consume(s);   // error[E0382]: use of moved value: `s`
}                  //   value moved here, in previous iteration of loop
// Fixes: consume(s.clone()), or change consume to take &str and pass &s.
```

`for x in v` calls `IntoIterator::into_iter(v)`, which consumes a `Vec`. Iterate `&v` (yields `&T`) or `&mut v` (yields `&mut T`) to keep it.

```rust
let v = vec![String::from("a"), String::from("b")];
for x in &v { println!("{x}"); }   // borrows; v still usable
for x in v { consume(x); }         // each element moved out; v consumed
// v.len()  // error[E0382]: borrow of moved value: `v`
```

### Closures and `move`

A closure captures each variable in the least demanding way its body needs: by shared reference, by mutable reference, or by value. The `move` keyword forces *all* captures to be by value. For `Copy` captures, "by value" means a copy. You need `move` whenever the closure may outlive the current frame, most commonly with `std::thread::spawn`, which requires `'static`.

```rust
let data = vec![1, 2, 3];
let h = std::thread::spawn(move || data.iter().sum::<i32>());
println!("{}", h.join().unwrap());   // 6
// Without `move`: error[E0373]: closure may outlive the current function,
// but it borrows `data`, which is owned by the current function

let msg = String::from("bye");
let f = move || msg.len();     // msg moved into the closure, only read inside
println!("{} {}", f(), f());   // 3 3: still Fn, callable many times
// println!("{msg}");  // error[E0382]: borrow of moved value: `msg`

let s = String::from("x");
let c = move || s;               // body moves s OUT: closure is only FnOnce
let a = c();
// let b = c();  // error[E0382]: use of moved value: `c`
//   closure cannot be invoked more than once because it moves the variable `s`
```

> `move` decides how variables get *into* the closure. `Fn` / `FnMut` / `FnOnce` are decided by what the body does with them. A `move` closure that only reads its captures is still `Fn`.

**Quiz:** Predict the result:

```rust
let k = 5;
let c = move || k + 1;
println!("{} {k}", c());
```

- **A.** error[E0382]: `k` was moved into the closure
- **B.** Prints `6 5`
- **C.** Prints `6 6`

<details>
<summary>Answer</summary>

**B.** Prints `6 5`

Right. `i32` is `Copy`, so `move` copies `k` into the closure and the original stays usable and unchanged.

</details>

**Quiz:** Why does `thread::spawn(|| data.len())` fail without `move`, even though the closure only reads `data`?

- **A.** Closures can never borrow variables
- **B.** `Vec` isn't thread-safe
- **C.** It would capture `&data`, but `spawn` needs a `'static` closure; the thread could outlive `data`

<details>
<summary>Answer</summary>

**C.** It would capture `&data`, but `spawn` needs a `'static` closure; the thread could outlive `data`

Right. Read-only use means capture by reference, and that reference is tied to the current frame. `move` transfers ownership of `data` to the thread (E0373 otherwise). `std::thread::scope` is the alternative when you want to borrow.

</details>

### Pitfalls

- Needing to move a clone into a closure while keeping the original: clone first, then move the clone (`let d = data.clone(); spawn(move || use(d));`).
- A `move` closure moves *every* captured variable, including ones you meant to keep. Capture a reference explicitly (`let r = &x;` then use `r`) if you want to mix.

<a id="s7"></a>

## Vec owns its elements

A `Vec<T>` owns its heap buffer and every element in it. `push` moves the value in; dropping the `Vec` drops every element (in index order) and then frees the buffer. Because the `Vec` must always hold valid elements, you can't just move one out by index and leave a hole.

```rust
let v = vec![String::from("a")];
let first = v[0];    // error[E0507]: cannot move out of index of `Vec<String>`
```

Pick the fix by what you actually need:

```rust
let mut names = vec![String::from("x"), String::from("y"), String::from("z")];

let r0 = &names[0];                        // just read it: borrow
let c0 = names[0].clone();                 // need an owned copy: clone
let t1 = std::mem::take(&mut names[1]);  // take it, leave String::default() ("")
let r = names.remove(0);                  // take it out, shift the rest: O(n)
// names.swap_remove(i)   take it out, move the last into the gap: O(1)
// names.pop()            take the last: Option<String>
// for s in names { .. }  consume the whole Vec
println!("{c0} {t1} {r} {:?}", names);     // x y x ["", "z"]
```

For `Vec<i32>`, `let first = v[0];` compiles: indexing produces a place, and reading a `Copy` value from a place copies it.

**Quiz:** Which line compiles, given `let v: Vec<String> = ...;` (not `mut`)?

- **A.** `let s: String = v[0];`
- **B.** `let s: String = v.into_iter().next().unwrap();`
- **C.** `let s: String = std::mem::take(&mut v[0]);`

<details>
<summary>Answer</summary>

**B.** `let s: String = v.into_iter().next().unwrap();`

Right. `into_iter()` consumes the `Vec`, so you own the elements and can keep the first (the rest are dropped with the iterator).

</details>

### Pitfalls

- `remove(0)` in a loop is O(n²). Use `drain(..)`, `into_iter()` or a `VecDeque`.
- Holding `&v[0]` and then calling `v.push(..)`: the push may reallocate, so the borrow checker refuses it (E0502). That's ownership protecting you from a dangling pointer.

<a id="s8"></a>

## E0382, E0505, E0507: what they mean and how to fix them

### E0382: use of (or borrow of) moved value

You used a variable after its value moved. The wording is "use of moved value" when the later use is by value and "borrow of moved value" when it's by reference (for example inside `println!`).

```rust
let s1 = String::from("hi");
let s2 = s1;
println!("{s1}, {s2}");   // error[E0382]: borrow of moved value: `s1`
```

**Fixes:** borrow instead of moving (`let s2 = &s1;`, or make the function take `&str`); `clone()` if you really need two owners' worth of data; restructure so the last use is the move; or have the function return ownership.

### E0505: cannot move out of `x` because it is borrowed

A borrow is still alive (it's used later) when you try to move the value it points to. The move would leave the reference dangling.

```rust
let s = String::from("hi");
let r = &s;
let t = s;          // error[E0505]: cannot move out of `s` because it is borrowed
println!("{r}");    //   - borrow later used here
```

**Fixes:** finish using the borrow before the move (borrows end at their last use, thanks to non-lexical lifetimes); clone the value for one side; or don't move at all and keep borrowing.

```rust
let s = String::from("hi");
let r = &s;
println!("{r}");    // last use of r: borrow ends here
let t = s;          // fine now
```

### E0507: cannot move out of ... which is behind a shared reference

You tried to take ownership of something you only have a reference to (`&self`, `&T`, an index into a collection, a `*r`). The real owner still expects to have it.

```rust
struct User { name: String, email: Option<String> }

impl User {
    // fn name(&self) -> String { self.name }
    // error[E0507]: cannot move out of `self.name` which is behind a shared reference

    fn name(&self) -> &str { &self.name }                 // 1. return a borrow
    fn name_owned(&self) -> String { self.name.clone() }  // 2. clone
    fn into_name(self) -> String { self.name }            // 3. take self by value
    fn take_name(&mut self) -> String {                  // 4. swap in a default
        std::mem::take(&mut self.name)                   //    leaves ""
    }
    fn take_email(&mut self) -> Option<String> {
        self.email.take()                               //    leaves None
    }
}
```

`std::mem::take(&mut x)` needs `T: Default` and replaces `x` with the default. `std::mem::replace(&mut x, new)` works for any type and returns the old value. `Option::take` is `mem::take` specialised for `Option`. All three need a `&mut`, which is the point: you're allowed to swap the owner's value because you hold exclusive access, and the owner is never left holding nothing.

**Quiz:** For the E0505 example (`let r = &s; let t = s; println!("{r}");`), which change makes it compile *without cloning*?

- **A.** Declare `let mut s`
- **B.** Write `let t = *r;` instead of `let t = s;`
- **C.** Move `println!("{r}")` above `let t = s;`

<details>
<summary>Answer</summary>

**C.** Move `println!("{r}")` above `let t = s;`

Right. A borrow lasts until its last use, so once `r` is printed, it's dead and moving `s` is fine.

</details>

**Quiz:** A getter `fn title(&self) -> String { self.title }` gives E0507. Callers only display the title. Best fix?

- **A.** Return `&str`: `fn title(&self) -> &str { &self.title }`
- **B.** Use `std::mem::take(&mut self.title)`
- **C.** Change it to `fn title(self) -> String`

<details>
<summary>Answer</summary>

**A.** Return `&str`: `fn title(&self) -> &str { &self.title }`

Right. Read-only callers need a view, not ownership, so lending is free and keeps the struct intact.

</details>

### Pitfalls

- Reading only the first line of the error. The labels ("value moved here", "borrow later used here") tell you exactly which two lines conflict.
- Using `mem::take` on a type whose default is expensive or meaningless. Wrap the field in `Option` and use `.take()`, or use `mem::replace` with an explicit value.

<a id="ex"></a>

## Graded exercises

### 1. Stop moving [Easy]

This fails with E0382 on the second call. Fix it without `clone()`.

```rust
fn print_len(s: String) { println!("{} has {} bytes", s, s.len()); }

fn main() {
    let s = String::from("ferris");
    print_len(s);
    print_len(s);
}
```

<details>
<summary>Hint</summary>

Does `print_len` need to own the string, or just look at it?

</details>

<details>
<summary>Show solution</summary>

```rust
fn print_len(s: &str) { println!("{} has {} bytes", s, s.len()); }

fn main() {
    let s = String::from("ferris");
    print_len(&s);   // &String coerces to &str
    print_len(&s);   // ferris has 6 bytes (twice)
}
```

</details>

### 2. Predict the drops [Medium]

Using the `Noisy` type from Section 4, write down the exact output before running it.

```rust
fn eat(n: Noisy) { println!("eating {}", n.0); }

fn main() {
    let x = Noisy("x");
    let y = Noisy("y");
    eat(x);
    let _z = Noisy("z");
    let _ = y;
    println!("end");
}
```

<details>
<summary>Hint</summary>

Where does `x`'s owner end up? And is `let _ = y;` a move? (Compare with `let _ = Noisy("temp");`, where the right side is a temporary, not a place.)

</details>

<details>
<summary>Show solution</summary>

```text
eating x
drop x
end
drop z
drop y
```

`x` moves into `eat` and is dropped at the end of that function. `let _ = y;` binds nothing, and since `y` is a place expression nothing is moved: `y` stays owned by `main`. At the end of `main`, locals drop in reverse order: `_z` then `y`.

</details>

### 3. Drain an inbox [Medium]

Implement both methods. `drain_all` must hand back every message without cloning and leave the inbox empty but usable.

```rust
struct Inbox { messages: Vec<String> }

impl Inbox {
    fn latest(&self) -> Option<&String> { todo!() }
    fn drain_all(&mut self) -> Vec<String> { todo!() }
}
```

<details>
<summary>Hint</summary>

`self.messages` by value is E0507 behind `&mut self`. Which function swaps in an empty `Vec` and gives you the old one?

</details>

<details>
<summary>Show solution</summary>

```rust
impl Inbox {
    fn latest(&self) -> Option<&String> { self.messages.last() }
    fn drain_all(&mut self) -> Vec<String> {
        std::mem::take(&mut self.messages)   // Vec::new() doesn't allocate
    }
}
```

`self.messages.drain(..).collect()` also works but builds a new `Vec`; `mem::take` just swaps three words.

</details>

### 4. Replace and return the old value [Hard]

Write `fn rename(u: &mut User, new_name: String) -> String` that installs the new name and returns the old one, with no clone and no `Default` requirement on the field type.

```rust
struct User { name: String }

let mut u = User { name: "old".into() };
let old = rename(&mut u, "new".into());
println!("{old} -> {}", u.name);   // old -> new
```

<details>
<summary>Hint</summary>

You can't move `u.name` out through `&mut` and assign afterwards, because for a moment the struct would have no name. You need a single operation that swaps.

</details>

<details>
<summary>Show solution</summary>

```rust
fn rename(u: &mut User, new_name: String) -> String {
    std::mem::replace(&mut u.name, new_name)
}
```

`mem::replace` works for any `T`: it writes the new value and returns the old one, so the place is never left uninitialised. `mem::take` is just `replace(dest, T::default())`.

</details>

<a id="recap"></a>

## Ownership cheat-sheet

| Situation | What happens / what to do |
|---|---|
| The rules | One owner per value; owner leaves scope → value dropped. |
| `let b = a;`, `f(a)`, `return a` | Move for non-`Copy` types (shallow copy + source invalidated); copy for `Copy` types. |
| Copy types | Integers, floats, `bool`, `char`, `&T`, fn pointers, tuples/arrays of Copy. Not `String`, `Vec`, `Box`, `&mut T`, or anything with `Drop`. |
| Need a second owned copy | `.clone()` (explicit, may allocate). |
| Drop order | Locals reverse of declaration; fields in declaration order; Vec elements by index; `let _ = temp` drops now. |
| Drop early | `drop(x)`, never `x.drop()` (E0040). |
| Partial move | Unmoved fields still usable; whole struct isn't. Not allowed out of `Drop` types (E0509). |
| Loops | Moving in a loop body is E0382; iterate `&v` to keep `v`. |
| Closures | `move` forces by-value capture; needed for `thread::spawn` (E0373). Body moving a capture out → `FnOnce`. |
| `v[i]` of non-Copy | E0507. Use `&v[i]`, `.clone()`, `remove`, `swap_remove`, `pop`, `mem::take`, or `into_iter()`. |
| E0382 | Used after move → borrow, clone, reorder, or return ownership. |
| E0505 | Moved while borrowed → end the borrow first, or clone. |
| E0507 | Moved out from behind a reference → return a borrow, clone, take `self`, or `mem::take` / `mem::replace` / `Option::take`. |

Further reading: [The Book, chapter 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [std::mem](https://doc.rust-lang.org/std/mem/index.html), [the Reference on destructors](https://doc.rust-lang.org/reference/destructors.html), and [the error-code index](https://doc.rust-lang.org/error_codes/error-index.html).

---

[← Back to the Rust Basics overview](../README.md) · [Next: Borrowing and references →](../06-borrowing/README.md)
