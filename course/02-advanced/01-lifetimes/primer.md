# Primer: Lifetimes in depth

*This primer steps back from the rules to the picture: what problem lifetimes solve, how to see them, and the everyday borrowing mechanics (subslices, coercions, reborrows, iterating by reference) that the exercises rely on. The lesson then goes deep into regions, variance, higher-ranked bounds and capture rules.*

## The big picture

Every language that has references must answer one question: what happens when the thing a reference points to goes away?

- **C** leaves it to you. A pointer into a freed buffer, or into a stack frame that has returned, still looks valid. Using it is undefined behaviour, and the bug may surface far from its cause.
- **C++** adds references, iterators and `std::string_view`, which make the same mistake easier to write: a `string_view` into a temporary `std::string` dangles the moment the statement ends.
- **Java, Go, Python and JavaScript** use a garbage collector. A reference keeps its target alive, so nothing dangles, at the price of a runtime, unpredictable pauses or overhead, and no say over when a value is destroyed.

Rust takes a fourth path. The compiler proves, before the program runs, that no reference outlives the value it points to and that no value is mutated or moved while it is borrowed. A **lifetime** is the name for the part of the program where a borrow must stay valid. Lifetimes exist only during type checking; they are erased before code generation, so they cost nothing at run time and cannot change what your program does. They can only make the compiler accept or reject it.

Most of the time you never write one. Inside a function body the compiler infers everything; in signatures the elision rules fill in the common cases. You write lifetimes when a signature has to say something elision cannot guess, such as "this result borrows from the second argument" or "this struct holds two independent borrows". The lesson is about those cases.

## Mental model

### Owners, loans and the points they cover

Picture a function as a sequence of program points. An owner is valid from its creation to its drop. A loan (a borrow) covers the points from where it is created to its last use. The borrow checker's job is to show that every loan fits inside its owner's range, and that no conflicting access happens to the owner while a loan is live:

```text
points:            1    2    3    4    5    6    7
key_src (owner)    |=================================|   dropped at 7
value_src (owner)       |==========|                     dropped at 4
loan &key_src           |----------------------|         last use at 6
loan &value_src         |-----|                          last use at 3
```

A lifetime parameter such as `'k` is a *name* for "some set of points that the caller chooses". When a function returns `&'k str`, it tells the caller: the result needs the loan you passed as `'k` to stay live wherever you use the result, and nothing else. That is exercise 1 in one sentence: give the key and the value separate names, and the key no longer has to die at point 4 with `value_src`.

### The lifetime is part of the reference's type

A reference type carries its lifetime: `&'a str` is a different type from `&'b str`. Shared references are `Copy`, so when a method copies `self.rest` or `self.key` out of `&self` or `&mut self`, the copy keeps its type, including `'a`. How briefly `self` was borrowed does not matter. Only elision connects the output to `self`; a named lifetime from the struct breaks that connection. The lesson's section "Lifetimes in structs and impls" shows this with a `Parser`, and exercise 2's tokenizer depends on it.

### Signatures are walls

```text
caller side              signature                 body side
-----------              ---------                 ---------
checks its loans    -->  fn f<'a>(x: &'a T)   <--  must be correct for
against this line        -> &'a U                  every 'a a caller
only                                               could pick
```

Neither side sees the other. Changing a function's body can never break its callers, and a caller's code can never make a body wrong. This is why a lifetime error is usually fixed by changing a signature, not the call site.

## Why Rust does it this way

**Static checking instead of a collector.** Rust's goal is C-level control over memory with no runtime, plus guaranteed memory safety in safe code. A garbage collector would give safety but not control; manual management gives control but not safety. Lifetimes give both, at the cost of having to state borrowing contracts in signatures.

**Local, modular checking.** Rust could, in principle, infer lifetimes across whole programs. It deliberately does not: each function is checked against signatures alone. That keeps compile errors local, keeps compile times reasonable, and makes a function's signature a complete, stable promise to its callers. Library authors can change bodies freely without breaking anyone.

**Prior art.** The idea of tracking memory regions in types came from programming-language research, and the Rust Reference lists the Cyclone language's region-based memory management among Rust's influences. Rust's contribution was to combine regions with ownership and the "many readers or one writer" rule, so one mechanism prevents both dangling pointers and data races.

**Precision improved over time.** The 2018 switch to non-lexical lifetimes (NLL) made a loan end at its last use instead of at the closing brace, and later work keeps removing false rejections. The lesson's last section, "Where the borrow checker says no", shows a case NLL still rejects; the borrow checker is conservative, never unsound, by design.

## Before the exercises

The lesson assumes you know how ordinary borrows move through code. These are the mechanics the stubs, solutions and tests use without explaining.

**Subslices borrow the original buffer.** `trim`, `trim_start`, `split_once` and `split_at` return slices that point into the same string, so by elision their results carry the input's lifetime. No copy is made, which the tests check with `as_ptr`:

```rust
let line = String::from("  key = value ");
// trim, split_once and split_at return slices of the same buffer, so their
// results borrow `line`, not some temporary.
let (key, value) = line.split_once('=').unwrap();
let (key, value) = (key.trim(), value.trim());
let base = line.as_ptr() as usize;
println!("{key:?} at byte {}", key.as_ptr() as usize - base); // "key" at byte 2
println!("{value:?} at byte {}", value.as_ptr() as usize - base); // "value" at byte 8
```

▶ Run: `cargo run -p advanced-01-lifetimes --example p01_subslices_share_the_buffer`

`ex2_tokens_point_into_the_input` uses the same trick to make sure your tokenizer returns slices of the input rather than new `String`s. In `key_of`, `split_once('=').unwrap_or((line, ""))` gives a pair of slices of `line` whether or not a `=` exists.

**Owned results cannot be returned by reference.** `to_lowercase` builds a new `String`, owned by the current function. A slice of it dies with it:

```rust
fn lowered_key(line: &str) -> &str {
    let lower = line.trim().to_lowercase(); // a new String, owned by this function
    &lower // error[E0515]: cannot return reference to local variable `lower`
}

fn main() {
    println!("{}", lowered_key(" Host "));
}
```

▶ Must fail with E0515: [snippets/p02_return_slice_of_local.rs](snippets/p02_return_slice_of_local.rs)

That is the point of `key_of`: the normalised *value* is a local `String`, and the function may still return the *key*, but only because `Pair::key` promises `&'k str`, a borrow of `line`, and not a borrow that includes the local.

**Byte offsets and `split_at`.** `str::find` takes a pattern, which may be a `char`, a `&str` or a function such as `char::is_whitespace`, and returns the *byte* offset of the first match. Because that offset is always on a character boundary, `split_at(end)` cannot panic, even with multi-byte input. Remember that `str::len` counts bytes too: `ex4_empty_and_multibyte` expects `"é"` to have length 2.

**A fused iterator.** `ex2_fused_after_end` calls `next` again after it returned `None` and expects `None` again. The `Iterator` trait does not require that; an iterator that guarantees it may implement the marker trait `std::iter::FusedIterator`, and any iterator can be made fused with `.fuse()`. Your tokenizer gets it for free if an exhausted `rest` stays empty.

**Coercions and reborrows at call sites.** Two conversions happen silently when you pass references to a function whose parameter type is known:

```rust
fn push_name<'a>(names: &mut Vec<&'a str>, name: &'a str) {
    names.push(name);
}

fn main() {
    let owned = String::from("ada");
    let more = ["grace", "linus"];
    let mut names = Vec::new();
    let v = &mut names; // a &mut Vec, which is not Copy

    push_name(v, &owned); // &String coerces to &str
    for name in &more {
        push_name(v, name); // `name` is a &&str; it coerces to &str
        // `v` is not moved: the compiler passes a reborrow, &mut *v
    }
    push_name(&mut *v, "ken"); // the same reborrow, written out
    println!("{names:?}"); // ["ada", "grace", "linus", "ken"]
}
```

▶ Run: `cargo run -p advanced-01-lifetimes --example p03_coercion_and_reborrow`

**Deref coercion** turns `&String` into `&str` and `&&str` into `&str`; the tests rely on it when they call `Pair::new(&key_src, &value_src)`. A **reborrow** creates a new, shorter `&mut` from an existing one, so a `&mut` that is not `Copy` can still be passed again and again. `add_all` calls `add(names, name)` in a loop and depends on both. Exercise 3 is about the lifetime the reborrow gets: with `&'a mut Vec<&'a str>`, each reborrow must last as long as `'a`, so the second one overlaps the first.

Reborrowing happens only when the compiler already knows the parameter is a `&mut`. A generic parameter receives the reference itself, by move:

```rust
fn take<T>(_: T) {}

fn main() {
    let mut x = 1;
    let r = &mut x;
    take(r); // T is inferred as &mut i32: `r` is moved, not reborrowed
    take(r); // error[E0382]: use of moved value: `r`
}
```

▶ Must fail with E0382: [snippets/p04_generic_param_moves_mut_ref.rs](snippets/p04_generic_param_moves_mut_ref.rs)

rustc's help line suggests the fix, `take(&mut *r)`.

**Iterating by reference.** `for s in &c` calls `IntoIterator::into_iter(&c)`. The standard collections implement `IntoIterator` for a shared reference with `Item = &T`: `&Vec<T>`, `&[T; N]`, `&VecDeque<T>`, `&BTreeSet<T>`, `&HashMap<K, V>` (with `(&K, &V)` items) and more. Calling a consuming adapter such as `count()` uses up the *iterator*, not the collection, so you can iterate `&c` as often as you like:

```rust
use std::collections::BTreeSet;

fn main() {
    let v = vec![String::from("ab"), String::from("cde")];
    // `for s in &v` calls IntoIterator::into_iter(&v); the items are &String.
    let count = (&v).into_iter().count(); // count() consumes the iterator, not `v`
    let mut len = 0;
    for s in &v {
        len += s.len();
    }
    println!("{count} {len}"); // 2 5

    // Other collections implement IntoIterator for a reference too.
    let set = BTreeSet::from([String::from("a"), String::from("bb")]);
    let lens: usize = (&set).into_iter().map(|s| s.len()).sum();
    println!("{} {lens}", (&set).into_iter().count()); // 2 3
    println!("still here: {v:?}"); // still here: ["ab", "cde"]
}
```

▶ Run: `cargo run -p advanced-01-lifetimes --example p05_for_loop_by_reference`

Exercise 4 writes this as a bound on a generic `C`. The parentheses in `(&c).into_iter()` make the by-reference impl explicit; on a concrete `Vec`, `v.into_iter()` would pick the by-value impl and consume the vector. The lifetime of `&c` is chosen inside the function, which is why the bound needs `for<'a>`; the lesson's section "Higher-ranked trait bounds" explains it.

## Words to know

- **lifetime**: the set of program points where a reference must be valid; part of the reference's type.
- **region**: the compiler's word for a lifetime, a set of points in the function's control-flow graph.
- **loan**: one borrow of a place (`&x`, `&mut v[0]`), checked against conflicting accesses while it is live.
- **outlives**: `'a: 'b` means `'a` covers every point of `'b`; `T: 'a` means every reference inside `T` lives at least as long as `'a`.
- **elision**: the rules that fill in lifetimes you leave out of a signature.
- **NLL**: non-lexical lifetimes, the borrow checker since 2018, where a loan ends at its last use.
- **deref coercion**: the automatic conversion of `&U` to `&T` when `U: Deref<Target = T>`, such as `&String` to `&str`.
- **reborrow**: `&mut *r` or `&*r`, a new reference derived from an existing one, usually inserted implicitly.
- **variance**: whether a longer or shorter lifetime may be substituted inside a type; covered in the lesson.
- **higher-ranked bound**: `for<'a> ...`, a bound that must hold for every lifetime, picked by the callee.

## Common misconceptions

- **"A lifetime is how long a value lives."** It describes how long a *borrow* must be valid. Values live until they are moved or dropped, whatever the annotations say.
- **"Lifetimes are scopes, `{` to `}`."** Since NLL a loan covers the points up to its last use, which need not be a block and need not even be contiguous in code with loops and branches.
- **"Lifetimes affect the generated code."** They are erased before code generation. Two functions that differ only in lifetimes compile to the same machine code.
- **"Passing a `&mut` to a function gives it away."** When the parameter type is a `&mut`, the compiler passes a reborrow, and you get your reference back after the call. Only generic parameters receive it by move.
- **"One lifetime for everything is the safe default."** Tying unrelated inputs to one `'a` forces each caller's borrows to match the shortest, and under invariance (as in exercise 3) to match exactly. Give unrelated borrows separate names.
- **"`.to_string()` or `.clone()` is the fix for lifetime errors."** It often hides a signature that promises the wrong thing. Fix the contract first; copy only when ownership is really what you want.

## Where to go next

- The Book: [Validating references with lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- The Reference: [Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html) and [Subtyping and variance](https://doc.rust-lang.org/reference/subtyping.html)
- The Rustonomicon: [Lifetimes](https://doc.rust-lang.org/nomicon/lifetimes.html) and [Higher-rank trait bounds](https://doc.rust-lang.org/nomicon/hrtb.html)
- std docs: [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html) and [`FusedIterator`](https://doc.rust-lang.org/std/iter/trait.FusedIterator.html)
