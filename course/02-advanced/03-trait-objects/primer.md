# Primer: Trait objects and dynamic dispatch

*This primer gives you the idea behind `dyn Trait`, a picture to hold in your head, and the library pieces the exercises lean on without explaining. The lesson follows it and goes deep on layout, dyn compatibility, lifetimes and `Any`.*

## The big picture

Every program eventually needs to treat different things the same way: a list of shapes to draw, plugins to run, handlers to call. There are two broad ways to do that.

- **Closed set:** you know every variant up front. An `enum` with a `match` is the natural tool. Adding a new operation is easy (write another `match`); adding a new variant means touching every `match`.
- **Open set:** new kinds of things can appear later, possibly written by someone else. You describe the behaviour once (a trait) and let any type join by implementing it. Adding a variant is easy; adding an operation to the trait touches every implementor.

Generics handle the open set at compile time: the compiler copies the code for each concrete type. Trait objects handle it at run time: one copy of the code works on any implementor, and the concrete type is decided while the program runs. The lesson's first section, "Static and dynamic dispatch", lays out the costs. The thing to take away here is when you *need* run time: when one container, field or return value must hold values of different types at once.

## Mental model

Picture a trait object as a pair of pointers: one to the data, one to a table that answers "how do I do each trait method for this particular type?"

```text
  Box<dyn Plugin>  (two words on the stack or in a Vec)
  +-----------+-----------+
  | data ptr  | vtable ptr|
  +-----+-----+-----+-----+
        |           |
        v           v
   +---------+   vtable for (Counter, Plugin), one static table
   | Counter |   +-------------------------------+
   | calls: 2|   | drop, size, align             |
   +---------+   | <Counter as Plugin>::name     |
   (heap)        | <Counter as Plugin>::apply    |
                 +-------------------------------+
```

Two things follow from the picture.

1. The *type* has been forgotten, but the *behaviour* has not. Everything the trait promises is still callable, and nothing else is. You cannot reach `calls` through a `Box<dyn Plugin>`, because `calls` is not part of the trait.
2. The pointer, not the value, carries the table. The `Counter` on the heap is an ordinary `Counter` with no hidden header. The same value can be viewed through `&dyn Plugin` today and `&dyn Debug` tomorrow, with a different table each time.

The lesson's "Inside the vtable" section shows the real table layout. When you get to exercise 4, keep a second picture in mind: `Box<dyn Fn(&dyn Any)>` is two layers of the same idea. The outer box hides which closure it is; the `&dyn Any` argument hides which event type it got.

## Why Rust does it this way

Most object-oriented languages put the table pointer inside the object. In C++ a class with `virtual` functions gets a hidden vptr field in every instance, and in Java every object has a header pointing at its class. Both approaches have a cost you pay whether or not you use dynamic dispatch, and both require the type to declare its interfaces when it is defined.

Rust, like Go's interface values, keeps the table pointer in the *pointer*. Values that are never used dynamically pay nothing, and you can make an existing type, even one from std, usable as a trait object by implementing your trait for it later:

```rust
use std::mem::size_of;

trait Describe {
    fn describe(&self) -> String;
}

// Implemented after the fact, for types this crate did not write
impl Describe for i32 {
    fn describe(&self) -> String {
        format!("the number {self}")
    }
}
impl Describe for Vec<u8> {
    fn describe(&self) -> String {
        format!("{} bytes", self.len())
    }
}

fn main() {
    let items: [&dyn Describe; 2] = [&7, &vec![1u8, 2, 3]];
    for it in items {
        println!("{}", it.describe()); // the number 7, then 3 bytes
    }
    // The value carries no vtable pointer; only the pointer to it does
    println!("{} {}", size_of::<i32>(), size_of::<&dyn Describe>()); // 4 16
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example p01_any_type_as_dyn`

The trade-off is that the pointer is two words instead of one, and Rust has to be strict about which traits can be turned into a table at all (the lesson's "Dyn compatibility" section). Rust also makes dynamic dispatch visible: you write `dyn` in the type, so a reader always knows which calls are indirect. Since the 2021 edition a bare trait name in type position is a hard error, so `Box<Plugin>` no longer means `Box<dyn Plugin>`.

## Before the exercises

The stubs, solutions and tests use these pieces without teaching them.

**Chaining with `&mut Self`.** `Pipeline::add` returns `&mut Self`, so calls can be chained: `pipe.add(Upper).add(Suffix("!"))`. Each call reborrows the same value. `iter_mut()` hands out `&mut` to each element in turn, which is how `run` gets mutable access to every plugin. In exercise 1 the element type is `Box<dyn Plugin>`, so `p` is a `&mut Box<dyn Plugin>`, and the method call `p.apply(s)` auto-dereferences through the `&mut` and the `Box` to reach the trait object. `input + self.0` uses `impl Add<&str> for String`: the left `String` is moved in and the right side is appended to its buffer.

```rust
struct Tally(Vec<u32>);

impl Tally {
    // &mut Self in, &mut Self out: each call reborrows the same value
    fn add(&mut self, n: u32) -> &mut Self {
        self.0.push(n);
        self
    }
}

fn main() {
    let mut t = Tally(Vec::new());
    t.add(1).add(2).add(3);
    for n in t.0.iter_mut() {
        *n *= 10; // iter_mut yields &mut u32
    }
    println!("{:?}", t.0); // [10, 20, 30]

    let s = String::from("hi");
    let s = s + "!" + "?"; // String + &str moves s in and appends
    println!("{s}"); // hi!?
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example p02_chaining_and_iter_mut`

That is why the tests write `let mut pipe = Pipeline::new();` on its own line first. Chaining straight off the constructor and keeping the result borrows a temporary that dies at the end of the statement:

```rust
struct Tally(Vec<u32>);

impl Tally {
    fn new() -> Self {
        Tally(Vec::new())
    }
    fn add(&mut self, n: u32) -> &mut Self {
        self.0.push(n);
        self
    }
}

fn main() {
    // The Tally is a temporary, freed at the end of this statement
    let t = Tally::new().add(1).add(2);
    println!("{}", t.0.len());
}
```

▶ Must fail with E0716: [snippets/p03_chain_on_temporary.rs](snippets/p03_chain_on_temporary.rs)

**Option plumbing.** Exercise 2 is one line of logic per method, built from small `Option` tools. `?` on an `Option` returns `None` from the enclosing function early (the function must return `Option` too). `str::parse` is generic over `T: FromStr`, and the return type usually picks `T`, so no turbofish is needed. `.ok()` turns a `Result` into an `Option`, dropping the error. `HashMap::get` returns `Option<&V>`; `.cloned()` turns that into `Option<V>` when `V: Clone`. In exercise 4, `entry(key).or_default()` returns a `&mut V`, inserting `V::default()` first if the key is missing. In the tests, `as_deref()` turns `Option<String>` into `Option<&str>` so it can be compared with `Some("svc")`.

```rust
use std::collections::HashMap;

fn first_number(words: &[&str]) -> Option<u32> {
    let first = words.first()?; // None if the slice is empty
    first.parse().ok() // parse::<u32>, picked by the return type
}

fn main() {
    println!("{:?}", first_number(&["42", "x"])); // Some(42)
    println!("{:?}", first_number(&["x"])); // None
    println!("{:?}", first_number(&[])); // None

    let mut groups: HashMap<&str, Vec<u32>> = HashMap::new();
    groups.entry("a").or_default().push(1); // inserts an empty Vec first
    groups.entry("a").or_default().push(2);
    let owned: Option<Vec<u32>> = groups.get("a").cloned(); // Option<&V> to Option<V>
    println!("{owned:?}"); // Some([1, 2])

    let name: Option<String> = Some("svc".to_string());
    println!("{}", name.as_deref() == Some("svc")); // true
    println!("{}", name.is_some_and(|n| n.len() == 3)); // true
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example p04_option_plumbing`

`is_some_and` takes the `Option` by value. That is free on an `Option<&T>` (references are `Copy`), as in exercise 3, but it moves an `Option<String>`.

**Implementing a std trait for `dyn YourTrait`.** Exercise 3 writes `impl PartialEq for dyn Shape`. That is allowed because `dyn Shape` counts as a local type when `Shape` is defined in your crate. The orphan rule forbids it for a foreign trait object: `impl PartialEq for dyn Debug` fails with E0117 "only traits defined in the current crate can be implemented for arbitrary types". The same locality rule governs the inherent `impl dyn Store + '_` block in exercise 2: you can only write it in the crate that defines `Store` (E0116 otherwise).

**Containers forward `==` and `{:?}`.** std has `impl<T: ?Sized + PartialEq> PartialEq for Box<T>`, and `Vec<T>` compares element by element. `assert_eq!` also needs `Debug` on both sides to print them on failure, which is why `Shape` has `Debug` as a supertrait: `Box<dyn Shape>` is `Debug` only if `dyn Shape` is.

```rust
// Box and Vec forward == and {:?} to what they hold, and what they
// hold may be unsized: str here, dyn Shape in exercise 3
let a: Vec<Box<str>> = vec!["x".into(), "y".into()];
let b: Vec<Box<str>> = vec!["x".into(), "y".into()];
assert_eq!(a, b);
println!("{}", *a[0] == *b[0]); // true
println!("{a:?}"); // ["x", "y"]
```

▶ Run: `cargo run -p advanced-03-trait-objects --example p05_forwarding_eq`

**Blanket impls that close a loop.** In exercise 3, `Shape: DynEq` and `impl<T: Shape + PartialEq> DynEq for T` refer to each other. That is fine: to implement `Shape` for `Circle`, the compiler needs `Circle: DynEq`, which the blanket impl supplies as long as `Circle: PartialEq`. Forget `#[derive(PartialEq)]` and the `impl Shape` line itself fails with E0277, with the help "consider annotating ... with `#[derive(PartialEq)]`". The blanket impl's `T` is implicitly `Sized`, so `dyn Shape` does not get `DynEq` from it; calls on a `dyn Shape` reach the concrete type's `dyn_eq` through the vtable. Inside `dyn_eq`, `self == o` compares two `&T`, which std forwards to `T == T`. `DynEq: Any` also makes every shape `'static`.

**Closures as handlers.** `f: impl Fn(&E) + 'static` accepts any closure that takes a reference to an event. Elided lifetimes in `Fn` sugar become higher-ranked: it means `for<'a> Fn(&'a E)`, a closure that works for a borrow of any length, which is what lets `publish` pass a short-lived `&E`. The closure types in the tests are fixed by their annotations (`|e: &UserCreated|`), and that is how the compiler infers `E` for `subscribe`. The next lesson covers closures in depth.

**`Rc<RefCell<..>>` in the tests.** The handlers are `Fn` closures, and an `Fn` closure may not mutate what it captures. Try `let bump = || count += 1;` where `impl Fn()` is required and rustc 1.97 reports E0525 "expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`". The tests work around it: `Rc::clone` gives each closure its own owning handle (so it can be `'static`), and `RefCell::borrow_mut` allows mutation through a shared reference, checked at run time. Lesson 5, Smart pointers, explains both.

**`TypeId` as a key.** `TypeId` is `Copy`, `Eq` and `Hash`, so it works as a `HashMap` key. `TypeId::of::<E>()` needs `E: 'static`, the same reason `Any` does (section 7 of the lesson).

## Words to know

- **Dynamic dispatch**: choosing which function to call at run time, by looking it up in a table.
- **Trait object**: a value of type `dyn Trait`, always used behind a pointer such as `&dyn Trait` or `Box<dyn Trait>`.
- **Vtable**: the static table of drop glue, size, alignment and method pointers for one (type, trait) pair.
- **Fat (wide) pointer**: a pointer plus metadata; for a trait object, the metadata is the vtable pointer.
- **Type erasure**: forgetting a concrete type while keeping the behaviour a trait describes.
- **Unsizing coercion**: the implicit conversion from `&T` or `Box<T>` to `&dyn Trait` or `Box<dyn Trait>`.
- **Dyn compatible**: a trait the compiler can build a vtable for (formerly "object safe").
- **Blanket impl**: `impl<T: Bound> Trait for T`, implementing a trait for every type that meets a bound.
- **Orphan rule**: you may implement a trait for a type only if the trait or the type is local to your crate.
- **Downcast**: recovering a concrete type from a trait object, checked at run time with `Any`.

## Common misconceptions

- **"A trait object is like a base class."** There is no inheritance of data. A trait object exposes the trait's methods and nothing else; fields of the concrete type are unreachable without a downcast.
- **"`dyn` is slow."** The extra cost is an indirect call that usually cannot be inlined, plus (often) a heap allocation. In code that is not a tight loop, that rarely matters. Pick `dyn` for flexibility and measure before worrying.
- **"Boxing is what makes it dynamic."** `Box` is only one owner. `&dyn Trait`, `&mut dyn Trait`, `Rc<dyn Trait>` and `Arc<dyn Trait>` are trait objects too, and `Box<T>` without `dyn` is plain static dispatch.
- **"Any trait can be made into a `dyn`."** Only dyn compatible ones; a single generic method or a `Clone` supertrait is enough to block it.
- **"`impl Trait` in argument position is a trait object."** It is an anonymous generic parameter, compiled once per type.
- **"`Any` is reflection."** It answers one question, "is this exactly type `T`?", and only for `'static` types. It cannot list fields or call methods by name.

## Where to go next

- [The Book: Using trait objects that allow for values of different types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Reference: Trait object types](https://doc.rust-lang.org/reference/types/trait-object.html)
- [Reference: Traits, including dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html)
- [std::any](https://doc.rust-lang.org/std/any/index.html)
- [Reference: Implementations and the orphan rules](https://doc.rust-lang.org/reference/items/implementations.html)
