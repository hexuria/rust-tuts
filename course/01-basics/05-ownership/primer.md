# Primer: Ownership, properly

*This primer explains the problem ownership solves, gives you a picture of it as a tree of owners, and covers the method, coercion and test-harness details the exercises take for granted. The lesson follows.*

## The big picture

Every program that uses memory, files, sockets or locks has to answer one question: **who cleans this up, and when?** Get it wrong in one direction and you leak. Get it wrong in the other and you free something twice, or use it after it was freed, which in C and C++ is undefined behaviour and a classic source of security holes.

Languages have answered that question in three main ways:

- **Manual** (C): you call `free` or `close` yourself. Fast and simple, and every mistake is yours to find.
- **Garbage collection** (Java, Go, Python, JavaScript): a runtime finds memory nobody can reach and frees it later. Safe for memory, but it costs run-time work, frees at unpredictable moments, and does not help with files or locks, which still need `try`/`finally`, `defer` or `with`.
- **Ownership** (Rust): the compiler tracks, for every value, which single variable or structure is responsible for it, and inserts the cleanup where that owner goes away. No runtime, no manual calls, and it works the same for memory, files and locks.

The lesson states the three rules (one owner, one at a time, dropped at end of scope) and works through moves, `Copy`, `Drop`, partial moves, loops, closures, `Vec` and the three big error codes. This primer gives you the picture behind them and fills in the pieces the exercises use without teaching.

## Mental model

**Ownership is a tree.** Every value hangs from exactly one owner. A local variable owns its value; a struct owns its fields; a `Vec` owns its elements; a `String` owns its heap bytes. Follow the edges up from any value and you reach a root: a local variable, a temporary, or a `static`.

```text
inbox (local variable, the root)
 +-- messages: Vec<String>          header on the stack, buffer on the heap
      +-- [0] String "hi"           header in the Vec's buffer
      |    +-- bytes h i            owned heap allocation
      +-- [1] String "lunch?"
           +-- bytes l u n c h ?
```

Three operations change the tree, and everything in the lesson is one of them:

1. **Drop** removes a root, and with it everything below. That is how one `}` frees a whole structure, exactly once.
2. **Move** cuts a subtree off one owner and hangs it on another (assignment, passing by value, returning, `push`). The old owner is no longer allowed to touch it, which the compiler enforces with E0382.
3. **Borrow** lays a temporary pointer *alongside* the tree without changing any edge. The borrow checker makes sure the pointer is gone before the edge it depends on is cut or changed.

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Folder {
    name: Noisy,
    items: Vec<Noisy>,
}

fn main() {
    let f = Folder {
        name: Noisy("folder"),
        items: vec![Noisy("a"), Noisy("b")],
    };
    println!("{} holds {}", f.name.0, f.items.len());   // folder holds 2
}   // dropping the root f drops everything it owns: drop folder, drop a, drop b
```

▶ Run: `cargo run -p basics-05-ownership --example p01_ownership_tree`

Exercises 3 and 4 add a fourth, subtler operation: **swap**. With exclusive access (`&mut`) to an edge, you may replace the subtree hanging there with another one and walk away with the old one. `std::mem::take` swaps in an empty default; `std::mem::replace` swaps in a value you choose. The tree is never left with a hole, so nothing can be dropped twice or read after being moved. The lesson's E0507 section shows these tools in action.

## Why Rust does it this way

**Compared with C**, ownership is the discipline good C programmers already follow ("this function frees what it allocates, that one only borrows"), except the compiler checks it.

**Compared with C++**, the closest relative: C++ also runs destructors at scope end (RAII). The differences are in the defaults. Assigning a C++ `std::string` *copies* the whole buffer unless you write `std::move`, and a moved-from object is still around in a "valid but unspecified" state that you may accidentally use. In Rust, assignment of a non-`Copy` type moves by default, a move is just a shallow copy of the header, and using the moved-from variable is a compile error, not a latent bug. Deep copies happen only when you write `.clone()`.

**Compared with garbage-collected languages**, you give up the freedom to share anything with anyone, and in return get deterministic cleanup (a file closes at the `}`, not "eventually"), no collector pauses, and a compiler that rules out data races, because "one owner, or many readers, or one writer" is exactly the condition that makes sharing between threads safe.

The cost is real: you have to think about who owns what, and some designs (graphs, doubly linked lists) need extra tools like reference counting. Those come later in the course.

## Before the exercises

**Deref coercion: `&String` to `&str`.** Exercise 1's `len_message` takes `&str`, and `both_messages` calls it with `&s` where `s` is a `String`. That compiles because the compiler automatically converts `&String` into `&str` when a function expects one (`String` implements `Deref<Target = str>`). This is why the advice is to take `&str` parameters: they accept string literals and borrowed `String`s alike, and the caller keeps ownership.

```rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("crab");
    println!("{}", shout(&owned));   // CRAB: &String coerces to &str
    println!("{}", shout("lit"));    // LIT
    println!("{owned}");             // crab: owned was only borrowed
}
```

▶ Run: `cargo run -p basics-05-ownership --example p02_deref_coercion`

**Methods and their receivers.** `impl Inbox { ... }` attaches methods to the `Inbox` type. The first parameter says what the method needs from the value, in ownership terms: `&self` borrows it to read (`latest`), `&mut self` borrows it exclusively to change it (`drain_all`), and plain `self` would consume it. `inbox.latest()` is shorthand for `Inbox::latest(&inbox)`; the compiler inserts the borrow for you. Structs and `impl` blocks get their own lesson.

**Returning a borrow from `&self`.** `latest` returns `Option<&String>`: maybe a reference to one of the messages. The signature does not name a lifetime, but the elision rules fill one in: when a method takes `&self`, a returned reference is assumed to borrow from `self`. So as long as you hold the result, the whole inbox stays borrowed, and changing it is refused:

```rust
struct Inbox {
    messages: Vec<String>,
}

impl Inbox {
    fn latest(&self) -> Option<&String> {      // the result borrows from self
        self.messages.last()
    }
}

fn main() {
    let mut inbox = Inbox { messages: vec!["hi".to_string()] };
    let last = inbox.latest();
    inbox.messages.push("more".to_string());   // error[E0502]: cannot borrow `inbox.messages` as mutable
    println!("{last:?}");
}
```

▶ Must fail with E0502: [snippets/p03_borrow_from_self.rs](snippets/p03_borrow_from_self.rs)

`Vec::last` already has the right shape: it returns `Option<&T>`, `None` for an empty vector. Note that it returns a reference, not the element; moving the last message out would need `pop` and `&mut self`.

**`Default`, which `mem::take` relies on.** `Default` is the standard trait for "an empty or zero value of this type": `String::default()` is `""`, `Vec::default()` is an empty vector (which allocates nothing), numbers default to `0`. `mem::take(&mut x)` requires `T: Default`, because it needs something to leave behind. Exercise 4 asks for no `Default` requirement, which points you at `mem::replace`, where you supply the replacement yourself.

**`.into()` and comparing owned with borrowed.** The tests build values with `"hi".into()`. `Into` is the other side of `From`: since `String` implements `From<&str>`, every `&str` has `.into()` to a `String`, and the target type is inferred from where the value goes (here, a `Vec<String>` field). The tests then compare owned and borrowed text freely, because `String` implements `PartialEq<&str>` and `Vec<T>` compares element by element. `Option` does not bridge that gap, so the tests convert `Option<&String>` to `Option<&str>` with `.map(String::as_str)` first:

```rust
let taken: Vec<String> = vec!["a".into(), "b".into()];   // .into(): &str -> String
println!("{}", taken == vec!["a", "b"]);                 // true: String == &str per element

let latest: Option<&String> = taken.last();
// latest == Some("b")                                    // error[E0308]: expected `&String`, found `&str`
println!("{:?}", latest.map(String::as_str));            // Some("b")
println!("{}", latest.map(String::as_str) == Some("b")); // true
```

▶ Run: `cargo run -p basics-05-ownership --example p04_comparing_owned_and_borrowed`

`Vec::<String>::new()` in the last test is a turbofish: it names the element type of an empty vector so the comparison knows what to compare.

**How the drop test checks your prediction.** Exercise 2 asks you to predict output, so the test needs to capture what the program prints. It replaces `println!` with a `log` function that appends to a `Vec<String>` stored in a `thread_local!` static wrapped in a `RefCell`. You do not need either tool yet. In short: tests run on several threads at once, so each thread gets its own log (`thread_local!`), and `RefCell` allows pushing to that log through a shared reference, checking the borrow rules at run time instead of compile time. The program and `Noisy` are otherwise exactly the lesson's code, so the drop rules from the lesson's `Drop` section are all you need for the prediction.

**`Vec<&'static str>` and `vec!`.** `predicted_drop_output` returns string literals, which live for the whole program (`'static`), so it can return them without owning anything. `vec![...]` builds a `Vec` from a list of elements.

## Words to know

- **owner**: the variable, field, collection slot or temporary responsible for dropping a value.
- **move**: transferring ownership; the bits are copied shallowly and the source becomes unusable.
- **`Copy`**: a marker for types whose bitwise copy is a full, independent value, so assignment copies instead of moving.
- **clone**: an explicit, possibly deep, copy made by calling `.clone()`.
- **drop**: running a value's cleanup (its `Drop` impl, then its fields') when its owner goes away.
- **RAII**: "resource acquisition is initialization", tying a resource's lifetime to an owning value's scope.
- **borrow**: a reference (`&T` or `&mut T`) that uses a value without owning it.
- **place expression**: an expression naming a memory location (a variable, a field, `v[i]`); moving out of one is what E0507 is about.
- **deref coercion**: the automatic conversion of `&String` to `&str` (and similar) where the expected type requires it.
- **`Default`**: the trait providing a type's empty or zero value, used by `mem::take`.

## Common misconceptions

- **"A move copies the data."** It copies only the fixed-size part (for a `String`, 24 bytes of header). The heap buffer stays where it is and changes owner.
- **"Ownership is about the stack and the heap."** It is about responsibility for cleanup. A `String` inside a `Box` or a `Vec` has its header on the heap and the same rules apply.
- **"`let _ = y;` drops `y`."** It binds nothing and, because `y` is a place, moves nothing. `y` is dropped at the end of its scope as usual.
- **"`clone()` is the fix for ownership errors."** It works, at the cost of a copy. Borrowing, restructuring, or `mem::take` and `mem::replace` are often the better fix.
- **"Taking `&String` is the same as taking `&str`."** `&str` accepts more callers (literals, slices of other strings) and costs nothing extra; prefer it.
- **"Once I return a reference from a method, the object is free again."** The returned reference keeps `self` borrowed until its last use.

## Where to go next

- [The Book, 4.1: What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [The Book, 4.2: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [std::mem](https://doc.rust-lang.org/std/mem/index.html)
- [The Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html)
- [The Rustonomicon: Ownership and Lifetimes](https://doc.rust-lang.org/nomicon/ownership.html)
