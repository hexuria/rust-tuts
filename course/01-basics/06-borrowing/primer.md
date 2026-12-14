# Primer: Borrowing and references

*This primer gives you the mental model behind `&` and `&mut`, the reasons Rust checks borrows at compile time, and the handful of APIs and idioms the exercises use without the lesson teaching them. The lesson itself follows.*

## The big picture

Lesson 5 gave every value exactly one owner. That is safe, but on its own it is clumsy: if the only way to let a function look at a `String` is to give it the `String`, every helper has to hand the value back when it is done. Borrowing fixes that. A reference lets code *use* a value without *owning* it, and the owner gets full control back when the borrow is over.

The hard part is not the syntax, it is the promise. A reference in Rust is a pointer that the compiler has proved is valid every time it is used: it points at a live value, and nobody is changing that value behind its back unless the reference itself is the one doing the changing. The part of the compiler that checks this is the **borrow checker**, and most of this lesson is about learning to predict what it will say.

Borrowing sits between ownership (lesson 5) and the type system features that build on it: structs that hold references, iterators that borrow a collection (lesson 9), and trait methods that take `&self` (lesson 10).

## Mental model

Think of a borrow as a lock that the compiler holds on a value, checked entirely at compile time:

- `&T` is a **read lock**. Any number can be held at once.
- `&mut T` is a **write lock**. While one is held, no other lock of either kind may exist.
- A lock is held from the line that creates the reference to the **last line that uses it**, not to the end of the block.

Draw the lifetimes of the borrows as bars down the side of the code, and an error is two bars that overlap when they are not allowed to:

```text
let mut scores = vec![10, 20];
let top = &scores[0];      ─┐ read lock on scores
scores.push(30);            │ ─┐ write lock on scores   <- overlap: E0502
println!("{top}");         ─┘  │
                               ┘ (push's lock ends when push returns)
```

Move the `println!` above the push and the bars no longer overlap, so the code compiles. Copy the `i32` out (`let top = scores[0];`) and there is no read lock at all. Lesson section "Non-lexical lifetimes: a borrow ends at its last use" is this picture in prose.

The second half of the model is where a reference may point. A reference can never outlive its owner, so you can picture each borrow as a bar that has to fit inside the bar of the value it points to. Lifetime annotations like `'a` do not stretch any bar: they only tell the compiler which bars must fit inside which.

## Why Rust does it this way

Every systems language has to answer two questions: who frees memory, and who may change data that someone else can see.

- **C and C++** answer neither at compile time. You can keep a pointer into a `std::vector`, push to it, and read through the pointer after the buffer moved. That is undefined behaviour: it may work in tests and corrupt memory in production.
- **Java, Go, Python and JavaScript** answer the first with a garbage collector, so a reference can never dangle. They do not answer the second. Mutating a Java `ArrayList` while iterating it throws `ConcurrentModificationException` at run time, on a best-effort basis. Python carries on and skips elements, or never stops if you keep appending. In Go, two slices may or may not share a buffer after `append`, depending on capacity.
- **Rust** answers both before the program runs. Ownership decides who frees memory, and "many readers or one writer" decides who may change shared data. The same rule that stops iterator invalidation also stops data races between threads, and it lets the optimiser assume a `&mut` points to memory nothing else can touch.

The cost is that the checker is conservative. It reasons about types and signatures, not about what your program happens to do at run time, so it rejects some programs that would have been fine. The usual answers are to reorder uses, copy small values out, work with indices, or (rarely) move the check to run time with `Cell` and `RefCell`, which the lesson introduces in "Interior mutability, briefly".

## Before the exercises

The exercises use a few things the lesson only touches in passing. Here they are in the order you meet them.

**`todo!()` and the `let _ = ...` line.** Each stub body is `todo!("exercise N")`, a macro that compiles to a panic. The line above it, such as `let _ = (&mut scores, extra);`, uses every parameter once so the stub compiles without "unused variable" warnings. Delete both when you write your answer.

**`mut` on a parameter.** `first_then_push(mut scores: Vec<i32>, ...)` takes the vector by value, so the function owns it. `mut` here is part of the parameter's pattern, exactly like `let mut scores = ...`. It is invisible to callers: they pass any `Vec<i32>`, mutable binding or not.

**`?` on an `Option`.** The hint for exercise 2 starts with `xs.first()?`. `xs.first()` returns `Option<&i32>`. Inside a function that itself returns `Option`, `?` unwraps a `Some` and, on `None`, returns `None` from the whole function at once. Lesson 8 covers `?` properly; this is all you need now.

```rust
fn first_doubled(xs: &[i32]) -> Option<i32> {
    let first = xs.first()?; // on None, return None from the whole function
    Some(*first * 2)
}

fn main() {
    println!("{:?}", first_doubled(&[21, 5])); // Some(42)
    println!("{:?}", first_doubled(&[]));      // None
}
```

▶ Run: `cargo run -p basics-06-borrowing --example p01_question_mark_on_option`

**Iterating a slice gives references.** `for x in xs` with `xs: &[i32]` yields `&i32`, not `i32`. That is what you want in exercise 2: you can keep the reference and return it.

**Comparing references compares values.** `==`, `<` and `>` on two `&i32` compare the integers they point to, because the comparison traits are implemented for references by forwarding to the target. That is why `x > best` works with both sides being `&i32`, and why the tests can write `assert_eq!(largest(&[3, 9, 2]), Some(&9))`. To ask "is this the *same element*?" the tests use `std::ptr::eq`, which compares addresses. Exercises 2 and 4 are checked this way, so returning a reference to a copy fails even if the value is right. For `&str`, the tests compare `a.as_ptr()`, the address of the first byte. The tests also compare a `Vec` with an array literal (`assert_eq!(v, [1, 2, 3, 4, 2, 4])`), which the standard library allows directly.

```rust
let v = vec![4, 9, 1, 9];
let a = &v[1];
let b = &v[3];
println!("{}", a == b);                 // true: == compares the values
println!("{}", a > &1);                 // true: so do < and >
println!("{}", std::ptr::eq(a, b));     // false: two different addresses
println!("{}", std::ptr::eq(a, &v[1])); // true: the same element
println!("{}", v == [4, 9, 1, 9]);      // true: a Vec compares with an array
```

▶ Run: `cargo run -p basics-06-borrowing --example p02_values_vs_addresses`

The example also shows why exercise 2 needs care with ties: `xs.iter().max()` returns the *last* of several equal maxima, and the test `ex2_first_of_equal_maxima` wants the first.

**Indexing panics, and `#[should_panic]`.** `scores[0]` on an empty vector panics with "index out of bounds: the len is 0 but the index is 0". The test `ex1_empty_panics` is marked `#[should_panic(expected = "index out of bounds")]`: it passes only if the function panics with a message that *contains* that text. So plain indexing is the intended behaviour; do not add your own check with a different message.

**`str::find` and range slices.** Exercise 4 needs three things. `s.find(' ')` returns `Option<usize>`: the **byte** offset of the first match, or `None`. `&s[..i]` is the slice from the start up to (not including) byte `i`, and `&s[i + 1..]` runs from byte `i + 1` to the end. A space is one byte in UTF-8, so `i + 1` always lands on a character boundary, even in `"héllo wörld"`. To branch on the `Option`, a `match` with `Some(i) => ...` and `None => ...` arms works; lesson 7 explains `match` in full.

```rust
let s = "héllo wörld";
let i = s.find(' ').unwrap();  // a byte offset, not a char count
println!("{i}");               // 6
println!("{:?}", &s[..i]);     // "héllo"
println!("{:?}", &s[i + 1..]); // "wörld"
println!("{:?}", s.find('z')); // None
```

▶ Run: `cargo run -p basics-06-borrowing --example p03_find_and_ranges`

**A literal can stand in for a borrow.** `""` has type `&'static str`: it lives for the whole program. A reference that lives longer than required is always acceptable where a shorter one is expected, so returning `""` from a function whose output borrows from `s` compiles. The reverse, returning a reference to something that dies sooner, is what E0515 and E0597 are about.

## Words to know

- **borrow**: creating a reference to a value; the value stays owned by someone else.
- **shared reference** (`&T`): read-only access; any number may exist at once; it is `Copy`.
- **exclusive reference** (`&mut T`): read and write access; while it is live, nothing else may use the value; it is not `Copy`.
- **live**: a borrow is live from where it is created to its last use (or to its drop, for a guard type).
- **NLL** (non-lexical lifetimes): the checker's rule that a borrow ends at its last use, not at the closing brace.
- **place**: an expression that names a memory location, like `x`, `*r`, `v[0]` or `s.field`.
- **reborrow**: a new, shorter borrow taken through an existing reference, written `&mut *r` or `&*r`.
- **lifetime**: the compiler's name for the region of code where a borrow must stay valid, written `'a` in signatures.
- **elision**: the rules that fill in lifetimes you leave out of a function signature.
- **slice**: a borrowed view into contiguous data, `&[T]` or `&str`, stored as a pointer and a length.
- **deref coercion**: the automatic conversion of `&String` to `&str`, `&Vec<T>` to `&[T]` and similar.

## Common misconceptions

- **"A reference is a C pointer with extra steps."** A Rust reference is never null, never dangling, and has no pointer arithmetic. "Maybe absent" is `Option<&T>`, which costs no extra space.
- **"`let x = v[0];` always copies."** It copies only when the element type is `Copy`. For a `String` it would move the element out of the vector, which is not allowed through an index:

  ```rust
  fn main() {
      let names = vec![String::from("Ann"), String::from("Bo")];
      let first = names[0]; // error[E0507]: cannot move out of index of `Vec<String>`
      println!("{first} {names:?}");
  }
  ```

  ▶ Must fail with E0507: [snippets/p04_move_out_of_index.rs](snippets/p04_move_out_of_index.rs)

  Borrow it (`&names[0]`), clone it, or use `mem::take` through a `&mut`.
- **"`==` on references compares addresses."** That is Java's `==` on objects. In Rust it compares values; use `std::ptr::eq` for identity.
- **"Borrows last until the end of the block."** They last until their last use. Only values with a `Drop` impl, like a `RefCell` guard, are used again at the end of the scope.
- **"Writing `'a` makes a value live longer."** Annotations never change when anything is dropped. They describe relationships so the checker can verify them, and if the data is created inside the function, the fix is to return it owned.
- **"`&` means the data can never change."** It means *you* cannot change it through this reference, and that no `&mut` exists meanwhile. Types like `Cell` and `RefCell` allow controlled mutation through `&`.
- **"If the borrow checker complains, the code was a bug."** Often, but not always. It works from signatures, so `v.last()` borrows the whole vector even though you only wanted one element. Copying the value out or reordering is not cheating; it is how you tell the checker what you meant.

## Where to go next

- [The Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [The Book: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [The Reference: Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)
- [std: the reference primitive type](https://doc.rust-lang.org/std/primitive.reference.html)
- [std: `std::ptr::eq`](https://doc.rust-lang.org/std/ptr/fn.eq.html)
