# Primer: Typestate

*This primer explains the idea behind typestate, how to picture it, why Rust in particular makes it work, and the language features and std APIs the exercises use without the lesson teaching them. The lesson follows.*

## The big picture

Many objects follow a protocol. A file is opened before it is read, a transaction is begun before it is committed, an HTTP response sends its status line before its headers. The usual way to enforce a protocol is a state field checked at run time: call `commit` on a transaction that was never begun and you get an error or a panic, but only when that line actually runs.

Typestate moves the check to compile time. Instead of one type with a state field, you give each state its own type, and you put each operation only on the types where it is legal. A transition is a method that takes the old value by value and returns a value of the new type. Calling an operation in the wrong state is then not a run-time error but a missing method, reported by the compiler.

Like the newtype and builder patterns before it, typestate uses the type system to rule out mistakes that other languages catch at run time. It is the strongest of the three and the most demanding, which is why the lesson ends with when *not* to use it.

## Mental model

Draw the protocol as a state graph, then read every node as a type and every arrow as a method that consumes one type and returns another:

```text
                 open()                   lock()
  Door<Open>  <----------  Door<Closed>  ---------->  Door<Locked>
              ---------->                <----------
                 close()                  unlock()

  impl Door<Closed> { open, lock }      impl Door<Open> { close }
  impl Door<Locked> { unlock }          impl<S> Door<S> { log }   (every state)
```

A method exists on a node only if an `impl` block for that type defines it. There is no `open` arrow out of `Door<Locked>`, so `locked.open()` does not type-check (E0599, as in the lesson's section "The error in the wrong state").

The second half of the picture is ownership. Each arrow *moves* the value, so after `let d2 = d.open();` the old `d` is gone. You cannot keep a stale handle to the closed door and use it after opening; the borrow checker treats the old name as moved. The lesson's section "Why moves matter" covers this, and "The Copy hole" shows how deriving `Copy` would break it.

The last piece of the picture is the boundary. Inside code where the compiler can follow every step, you use the typed API. Where the state depends on input (a command read from a socket, a value in a `Vec`), you wrap the typed states in an enum and `match`:

```text
   input  -->  enum AnyUpload { Pending(Upload<Pending>), Sending(Upload<Sending>) }
                         |  match on the variant
                         v
              typed API inside each arm: start(), chunk(), commit()
```

## Why Rust does it this way

Typestate is possible in many languages but practical in few. Rust happens to have every ingredient:

- **Moves make the old state unusable.** In C++, a moved-from object still exists and can still be called; using it compiles. In Java, Go or Python, a transition can return a new object, but the old reference stays valid and callable. Rust's move semantics turn "the old state is gone" into a compile-time fact.
- **Markers are free.** An empty struct like `struct Open;` is a zero-sized type, and `PhantomData<S>` is zero-sized too. `Door<Locked>` has exactly the layout of its `Vec`, as the exercise 1 test checks with `size_of`. Transitions usually optimize to nothing.
- **Impl blocks can target one instantiation.** `impl Door<Closed> { ... }` adds methods to that one type only, which is what gives each state its own method set.
- **Privacy controls who can forge a state.** Because `Door`'s fields are private, code outside the module cannot write `Door { log, _s: PhantomData }` to conjure a `Door<Open>`. The only way to get one is to call `open`. Typestate is only as sound as this encapsulation.

The price is ergonomics: more types, more impl blocks, noisier documentation, and values that are awkward to store in a field or a collection. The lesson's section "Costs and limits" weighs that.

## Before the exercises

**How the compile-time half is tested.** A normal test can only check code that compiles, so the "a locked door has no `open`" guarantees are tested as `compile_fail` doctests in the doc comments of `src/solutions.rs`, like this one:

```text
/// ```compile_fail,E0599
/// use patterns_03_typestate::exercises::door::Door;
/// let d = Door::new().lock();
/// let _ = d.open();
/// ```
```

`cargo test` hands every doc-comment code block to rustdoc, which compiles it as a small separate program against the crate; `compile_fail` inverts the verdict, so the test passes when compilation fails. Two caveats. These doctests live in `solutions.rs`, so they only run with `--features solutions`. And on the stable toolchain this course pins, rustdoc does not check the error code after `compile_fail`: a block that fails for an unrelated reason (a typo, a missing import) still passes. When you write your own, compile the block by hand once to see the error you expect.

**A generic method whose type comes from the return type.** The hint for Exercise 1 suggests a private helper `fn go<T>(mut self, step: &'static str) -> Door<T>`. `T` appears only in the return type, so the compiler infers it from context: inside `fn open(self) -> Door<Open>`, the expression `self.go("open")` must be a `Door<Open>`, so `T = Open`. Where nothing pins it down, you name it with the turbofish (`go::<Closed>`) or get E0282 ("type annotations needed"). Inference also works in the other direction: `Door::new()` with no type given picks `Door<Closed>`, because only that impl block has a `new`. If two impl blocks both defined `new`, the call would be ambiguous (E0034).

```rust
use std::marker::PhantomData;

struct Closed;
struct Open;

struct Door<S> {
    log: Vec<&'static str>,
    _s: PhantomData<S>,
}

impl<S> Door<S> {
    fn go<T>(mut self, step: &'static str) -> Door<T> {
        self.log.push(step);
        Door { log: self.log, _s: PhantomData }
    }
    fn log(&self) -> &[&'static str] {
        &self.log // &Vec<&str> coerces to &[&str]
    }
}

impl Door<Closed> {
    fn new() -> Self {
        Door { log: Vec::new(), _s: PhantomData }
    }
    fn open(self) -> Door<Open> {
        self.go("open") // T = Open, read from the return type
    }
}

fn main() {
    let d = Door::new().open(); // S = Closed: only Door<Closed> has `new`
    let d = d.go::<Closed>("close"); // nothing to infer T from, so name it
    assert_eq!(d.log(), ["open", "close"]);
    println!("{:?}", d.log()); // ["open", "close"]
}
```

▶ Run: `cargo run -p patterns-03-typestate --example p01_return_type_inference`

Notice that `main` could call `go` and jump straight to any state. That works here only because `main` is in the same module. In the exercise, `go` must stay private, or it becomes a public way around the state graph.

Also note that `log()` returns `&self.log`, a `&Vec<&'static str>`, where a `&[&'static str]` is expected; deref coercion turns one into the other.

**Struct update syntax cannot change the type.** In Exercise 3 every setter returns a builder with a *different* type parameter, so it is tempting to write `Builder { host: Set(..), ..self }`. The `..base` expression must have the same type as the struct being built, and here it does not:

```rust
struct Missing;
struct Set<T>(T);

struct Builder<H, P> {
    host: H,
    port: P,
    workers: usize,
}

impl<P> Builder<Missing, P> {
    fn host(self, h: &str) -> Builder<Set<String>, P> {
        Builder { host: Set(h.to_string()), ..self }
    }
}

fn main() {
    let b = Builder { host: Missing, port: Missing, workers: 4 }.host("localhost");
    println!("{}", b.workers);
}
```

▶ Must fail with E0308: [snippets/p02_struct_update_keeps_type.rs](snippets/p02_struct_update_keeps_type.rs)

A type-changing form of struct update exists only as an unstable feature, so on stable you list every field: `host: Set(..), port: self.port, workers: self.workers`. The generic parameter you are not changing (`P` here) is carried through by naming it in the impl header and in the return type.

**Reading an associated const through a type parameter.** In Exercise 2, `Job<S>` stores no state value at all, yet `state()` returns `"running"`. Inside `impl<S: State> Job<S>`, the expression `S::NAME` reads the constant from whichever type `S` is, resolved per instantiation at compile time. The same trick drives the hand-written `Debug` impl. A derived `Debug` would add an `S: Debug` bound (see the derive-bounds quiz in "Sealed state traits"), and the markers do not implement `Debug`; writing `write!(f, "Job#{}<{}>", self.id, S::NAME)` by hand avoids it.

**An impl block per capability.** `impl<S: Cancellable> Job<S> { fn cancel(..) }` adds `cancel` to every state that implements the `Cancellable` trait and to no other. `Cancellable: State` declares `State` as a supertrait, so anything cancellable is also a state and `S::NAME` remains available.

**A shared, mutable log: `Rc<RefCell<Vec<String>>>`.** Exercise 4 needs every upload to write into one log that the test reads afterwards. `Rc` gives shared ownership on one thread: `Rc::clone(&log)` copies a pointer and bumps a count, it does not copy the vector. `RefCell` allows mutation through a shared reference by checking borrows at run time: `log.borrow_mut().push(..)` writes, `log.borrow()` reads, and overlapping a mutable borrow with any other borrow panics. The tests compare `*log.borrow()` (a `Vec<String>`) with an array of `&str` literals. The type alias `pub type Log = ...` only gives the long type a short name.

**A drop flag on an inner struct.** "Aborted if dropped before commit" is a `Drop` impl, and the lesson's section on the "must call finish" problem explains why it goes on an inner struct (a `Drop` impl on `Upload<S>` itself would forbid moving fields out in transitions, E0509). The other half is a `done: bool` field: `commit` sets it, and when the inner value is dropped a moment later, `drop` sees it and records nothing.

```rust
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Inner {
    name: String,
    done: bool,
    log: Log,
}

impl Drop for Inner {
    fn drop(&mut self) {
        if !self.done {
            self.log.borrow_mut().push(format!("aborted {}", self.name));
        }
    }
}

fn commit(mut inner: Inner) {
    inner.done = true;
    inner.log.borrow_mut().push(format!("committed {}", inner.name));
} // inner is dropped here, sees done == true and records nothing

fn main() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    {
        let _a = Inner { name: "a".into(), done: false, log: Rc::clone(&log) };
        let b = Inner { name: "b".into(), done: false, log: Rc::clone(&log) };
        println!("{}", Rc::strong_count(&log)); // 3
        commit(b);
    } // _a is dropped here without a commit
    assert_eq!(*log.borrow(), ["committed b", "aborted a"]);
    println!("{:?}", log.borrow()); // ["committed b", "aborted a"]
}
```

▶ Run: `cargo run -p patterns-03-typestate --example p03_shared_log_drop_flag`

The test binds `let _pending = Upload::new(..)` inside a block. A name starting with `_` silences the unused-variable lint but still keeps the value alive until the end of the block. `let _ = Upload::new(..)` would drop it at once. The next lesson, RAII, is all about such details.

**Driving a state machine from text: move, match, reassign.** `run` keeps the current state in a `mut` variable, *moves* it into a tuple together with the parsed command, matches on the tuple, and assigns the arm's result back. Every arm must either produce the next state or leave the function with `return` (or `?`). When it leaves, the moved state inside the tuple is dropped on the way out, which is what records "aborted" in Exercise 4. The same loop with a plain enum:

```rust
enum Light {
    Off,
    On(u32),
}

fn run(cmds: &[&str]) -> Result<u32, String> {
    let mut state = Light::Off;
    for cmd in cmds {
        let mut words = cmd.split_whitespace();
        let (verb, arg) = (words.next(), words.next());
        state = match (state, verb, arg) {
            (Light::Off, Some("on"), None) => Light::On(0),
            (Light::On(_), Some("dim"), Some(n)) => {
                let n: u32 = n.parse().map_err(|_| format!("bad level {n}"))?;
                Light::On(n)
            }
            (Light::On(n), Some("report"), None) => return Ok(n),
            _ => return Err(format!("invalid command {cmd:?}")),
        };
    }
    Err("input ended".into())
}

fn main() {
    println!("{:?}", run(&["on", "dim 40", "report"])); // Ok(40)
    println!("{:?}", run(&["dim 40"])); // Err("invalid command \"dim 40\"")
    println!("{:?}", run(&["on", "dim x"])); // Err("bad level x")
    println!("{:?}", run(&["on"])); // Err("input ended")
}
```

▶ Run: `cargo run -p patterns-03-typestate --example p04_move_and_reassign_loop`

Points to notice: `split_whitespace` returns an iterator, and calling `next()` a fixed number of times gives `Option<&str>` values you can match on (`None` means "no such word", which is how extra or missing arguments are rejected). `str::parse` needs to know its target type, here from the `let n: u32` annotation. `map_err` turns the parse error into the `String` error type so `?` can return it. And `{cmd:?}` formats a string with `Debug`, which adds the double quotes (and escapes) that the tests expect in `invalid command "chunk 1"`.

## Words to know

- **typestate**: encoding an object's protocol state in its type, so that operations are only available in the states where they are legal.
- **marker type**: a type with no data, used only as a type argument, such as `struct Open;`.
- **zero-sized type (ZST)**: a type whose values occupy no memory, such as a unit struct or `PhantomData<T>`.
- **`PhantomData<T>`**: a zero-sized field that tells the compiler a struct logically uses `T`, required because a struct may not have an unused type parameter.
- **transition**: a method that takes `self` by value and returns the value in a new state type.
- **sealed trait**: a public trait that downstream crates cannot implement, because it has a supertrait in a private module.
- **supertrait**: a trait required by another (`trait Cancellable: State`).
- **associated const**: a constant declared in a trait and defined per implementing type, read as `S::NAME`.
- **runtime boundary**: the place where a state known only at run time is wrapped in an enum over the typed states.
- **turbofish**: the `::<T>` syntax for naming a generic argument explicitly.

## Common misconceptions

- **"Typestate costs memory or time at run time."** Markers and `PhantomData` are zero-sized and transitions usually compile to nothing. The cost is compile time and API complexity.
- **"A `compile_fail,E0599` doctest proves the right error happens."** On stable it only proves that *some* compile error happens.
- **"`..self` copies the remaining fields into the next state."** Only when the type is identical. For a type change, list the fields (E0308 otherwise).
- **"`#[must_use]` forces the caller to finish the protocol."** It is a warning about discarding a value, nothing more. A dropped upload is handled by `Drop`, which is why Exercise 4 needs both.
- **"Typestate removes all runtime checks."** It removes protocol-order checks where the compiler can follow the flow. Input still has to be parsed and validated, and data-dependent state still needs an enum.
- **"Public marker types let anyone forge a state."** Markers can be public; what must stay private are the fields of the generic struct and any helper like `go` that changes state freely.

## Where to go next

- [The Book: Implementing an Object-Oriented Design Pattern](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html), which builds a blog-post workflow first with state objects and then with types per state.
- [std::marker::PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html), including its notes on variance and drop checking.
- [The Reference: Associated Items](https://doc.rust-lang.org/reference/items/associated-items.html), for associated consts and per-type impl blocks.
- [The Cargo book: cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html), for how unit, integration and doc tests are run.
