*Rust Basics · Deep dive 9 of 12*

# Collections: Vec, String and HashMap

Almost every real program keeps a variable number of things: lines of a file, users by id, a queue of jobs. The standard library's collections live on the heap, own their contents and grow as needed. This deep dive covers the three you will use every day (`Vec<T>`, `String` and `HashMap<K, V>`), the ones you reach for less often (`HashSet`, `BTreeMap`, `BTreeSet`, `VecDeque`), and a first look at the iterator adapters that move data between them. Every code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition; you can also try them in the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · Vec capacity](#vec) · [2 · Editing a Vec](#edit) · [3 · Sorting & searching](#sort) · [4 · Slices, chunks, windows](#slices) · [5 · String & UTF-8](#utf8) · [6 · Building & parsing strings](#strops) · [7 · HashMap & entry](#hashmap) · [8 · Sets, BTrees, VecDeque](#more) · [9 · Adapters & choosing](#choose) · [Exercises](#exercises) · [Cheat sheet](#recap)

## How to use this lesson

- Every runnable code block is an example in [`examples/`](examples/). The line under each block gives the command, for example `cargo run -p basics-09-collections --example s02_vec_edit`. Examples that panic on purpose say so.
- Every block that is meant to fail to compile is a file in [`snippets/`](snippets/) whose header names the error it must produce. To see the full compiler message, run `rustc --edition 2024 snippets/<name>.rs`.
- Quiz answers link to the file that proves them, so open the answer first.
- The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-09-collections` until it passes. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p basics-09-collections --features solutions`).
- `cargo xtask check course/01-basics/09-collections` checks every example, snippet and test of this lesson.

All collections in this lesson are in `std::collections` except `Vec` and `String`, which are in the prelude. You need a `use std::collections::HashMap;` (and so on) before the others.

<a id="vec"></a>

## Vec: length, capacity and growth

A `Vec<T>` is three words on the stack: a pointer to a heap buffer, the **capacity** of that buffer (how many `T` fit) and the **length** (how many are actually stored). The elements live in one contiguous block, so indexing is a pointer offset and iteration is cache friendly.

```text
stack                      heap
+-----------+             +----+----+----+----+
| ptr       | ----------> | 10 | 20 | 30 | ?? |
| cap = 4   |             +----+----+----+----+
| len = 3   |               used           spare
+-----------+
```

When you `push` and `len == cap`, the Vec allocates a bigger buffer (roughly double), moves the elements over and frees the old one. Doubling means each element is moved only a constant number of times on average, so `push` is *amortized* O(1).

```rust
fn main() {
    let a: Vec<i32> = Vec::new();          // empty, no heap allocation yet
    let b = vec![10, 20, 30];              // the vec! macro
    let c = vec![0u8; 4];                  // four zeros
    let d: Vec<char> = "abc".chars().collect();
    println!("{a:?} {b:?} {c:?} {d:?}");   // [] [10, 20, 30] [0, 0, 0, 0] ['a', 'b', 'c']

    println!("len {} cap {}", a.len(), a.capacity());  // len 0 cap 0
    println!("{} bytes", std::mem::size_of::<Vec<i32>>()); // 24 bytes on 64-bit

    let mut v: Vec<i32> = Vec::new();
    let mut caps = vec![v.capacity()];
    for i in 0..20 {
        v.push(i);
        if v.capacity() != *caps.last().unwrap() {
            caps.push(v.capacity());       // record each time it grew
        }
    }
    println!("{caps:?}");                  // [0, 4, 8, 16, 32]

    let mut w: Vec<i32> = Vec::with_capacity(100);
    println!("len {} cap>=100 {}", w.len(), w.capacity() >= 100); // len 0 cap>=100 true
    w.extend([1, 2, 3]);
    w.shrink_to_fit();                     // give back the unused space
    println!("len {} cap {}", w.len(), w.capacity());  // len 3 cap 3
}
```

▶ Run: `cargo run -p basics-09-collections --example s01_vec_create`

What to take from it:

- `Vec::new()` does not allocate. The first `push` does.
- The growth sequence `0, 4, 8, 16, 32` and the 24-byte size are what the current standard library does on a 64-bit target. The docs only promise amortized O(1) `push`, so do not rely on the exact numbers.
- `Vec::with_capacity(n)` allocates room for *at least* `n` elements up front. Use it when you know the final size: it avoids the intermediate reallocations. `reserve(n)` makes room for `n` more elements in an existing Vec.
- `shrink_to_fit()` asks to drop the spare capacity. The docs allow it to keep a little; in practice it gives back everything here.
- Capacity is about memory, length is about contents. `with_capacity(100)` still has length 0.

**Quiz:** What happens here?

```rust
let v: Vec<i32> = Vec::with_capacity(5);
let x = v[0];
println!("{x}");
```

- **A.** `x` is `0`, because the buffer was allocated
- **B.** It panics: index out of bounds
- **C.** Compile error: `v` is empty

<details>
<summary>Answer</summary>

**B.** It panics: `index out of bounds: the len is 0 but the index is 0`

Right. Capacity is spare room, not elements. Indexing checks against `len`, which is 0. The compiler does not track lengths, so this is a run-time panic, not a compile error. To fill a Vec with values up front, write `vec![0; 5]`.

▶ Run: `cargo run -p basics-09-collections --example quiz_s01_index_with_capacity` (panics on purpose, exit status 101)

</details>

### Pitfalls

- Pre-sizing with `with_capacity` and then indexing (`v[i] = x`) panics. Push, or start from `vec![default; n]`.
- A Vec that was once large keeps its buffer after `clear()` or `truncate()`. If you keep it around, `shrink_to_fit()` gives the memory back; dropping the Vec frees it.

<a id="edit"></a>

## Adding, removing and reading elements

The editing methods differ mainly in *where* they work, which decides their cost. The end of the Vec is cheap; the front and the middle mean shifting every element after the gap.

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);                          // [1, 2, 3, 4]
    let last = v.pop();                 // Some(4), v = [1, 2, 3]
    v.insert(0, 0);                     // [0, 1, 2, 3]   shifts everything right
    let removed = v.remove(1);          // 1, v = [0, 2, 3]   shifts left
    println!("{last:?} {removed} {v:?}");  // Some(4) 1 [0, 2, 3]

    let mut w = vec!['a', 'b', 'c', 'd', 'e'];
    let gone = w.swap_remove(1);        // 'b'; the last element 'e' fills the hole
    println!("{gone} {w:?}");           // b ['a', 'e', 'c', 'd']

    let mut n = vec![5, 1, 8, 2, 9, 4];
    n.retain(|&x| x % 2 == 0);          // keep the even ones, in order
    println!("{n:?}");                  // [8, 2, 4]
    n.extend([4, 4, 7]);                // append from any iterable
    n.dedup();                          // drop *consecutive* duplicates only
    println!("{n:?}");                  // [8, 2, 4, 7]
    n.truncate(2);                      // keep the first 2
    println!("{n:?} {}", n.is_empty()); // [8, 2] false
    n.clear();
    println!("{n:?} {}", n.is_empty()); // [] true
}
```

▶ Run: `cargo run -p basics-09-collections --example s02_vec_edit`

| Method | Does | Cost |
|---|---|---|
| `push(x)` / `pop()` | add / remove at the end (`pop` returns `Option<T>`) | O(1) amortized |
| `insert(i, x)` / `remove(i)` | add / remove at index `i`, shifting the rest | O(n) |
| `swap_remove(i)` | remove at `i`, move the last element into the hole | O(1), order not kept |
| `retain(f)` | keep elements where `f(&x)` is true | O(n) |
| `dedup()` | remove *consecutive* equal elements | O(n) |
| `truncate(n)` / `clear()` | drop everything after `n` / everything | O(dropped) |
| `extend(iter)` | append everything an iterator yields | O(added) |

`insert` and `remove` panic when the index is out of range. `swap_remove` is the tool when order does not matter, for example a list of active particles in a game.

### Reading: indexing versus get

`v[i]` gives the element or panics. `v.get(i)` returns `Option<&T>` and never panics. Use indexing when an out-of-range index would be a bug in your program; use `get` when the index comes from outside (user input, a file, a computation that might be off).

```rust
let v = vec![10, 20, 30];
println!("{}", v[1]);                 // 20
println!("{:?}", v.get(1));           // Some(20)
println!("{:?}", v.get(10));          // None
println!("{:?} {:?}", v.first(), v.last()); // Some(10) Some(30)

let mut m = vec![1, 2, 3];
if let Some(x) = m.get_mut(0) {
    *x = 100;
}
m[2] += 5;
println!("{m:?}");                    // [100, 2, 8]
```

▶ Run: `cargo run -p basics-09-collections --example s02_index_vs_get`

```rust
let v = vec![10, 20, 30];
let x = v[10];
println!("{x}");
```

▶ Run: `cargo run -p basics-09-collections --example s02_index_out_of_bounds` (panics on purpose: `index out of bounds: the len is 3 but the index is 10`)

### Pushing while you hold a reference

[Borrowing](../06-borrowing/README.md) explained the rule; Vec is where it bites most. `push` may reallocate and move every element, so any `&T` into the old buffer would dangle. The borrow checker refuses the push while such a reference is still used later:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);
println!("{first}");
```

▶ Must fail with E0502: [snippets/s02_push_while_borrowed.rs](snippets/s02_push_while_borrowed.rs)

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> snippets/s02_push_while_borrowed.rs:7:5
  |
6 |     let first = &v[0];
  |                  - immutable borrow occurs here
7 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
8 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Two fixes: copy (or clone) the value out instead of borrowing it, or finish using the reference before the push.

```rust
let mut v = vec![1, 2, 3];
let first = v[0];          // copy the i32 out: no borrow is kept
v.push(4);
println!("{first} {v:?}"); // 1 [1, 2, 3, 4]

let mut names = vec![String::from("ana")];
let len = names[0].len();  // use the borrow, then let it end
names.push(String::from("bo"));
println!("{len} {names:?}"); // 3 ["ana", "bo"]
```

▶ Run: `cargo run -p basics-09-collections --example s02_push_after_copy`

**Quiz:** Predict the output:

```rust
let mut a = vec![1, 2, 3, 4, 5];
let mut b = a.clone();
a.remove(0);
b.swap_remove(0);
println!("{a:?} {b:?}");
```

- **A.** `[2, 3, 4, 5] [2, 3, 4, 5]`
- **B.** `[2, 3, 4, 5] [5, 2, 3, 4]`
- **C.** `[2, 3, 4, 5] [5, 3, 4, 2]`

<details>
<summary>Answer</summary>

**B.** `[2, 3, 4, 5] [5, 2, 3, 4]`

Right. `remove(0)` shifts every later element one place left. `swap_remove(0)` takes the *last* element (5) and puts it where the removed one was; nothing else moves.

▶ Run: `cargo run -p basics-09-collections --example quiz_s02_swap_remove`

</details>

### Pitfalls

- `dedup` only removes neighbours: `[1, 2, 1]` stays as it is. Sort first, or use a `HashSet` (Exercise 1).
- `remove` in a loop over the front is O(n²) in total. Use `retain`, or a `VecDeque` if you really consume from the front.
- `v[v.len() - 1]` on an empty Vec underflows the subtraction and panics. `v.last()` returns `None` instead.

<a id="sort"></a>

## Sorting and searching

Sorting is a method on slices, so it works on Vecs, arrays and sub-ranges alike. It sorts in place and needs `&mut`.

```rust
fn main() {
    let mut v = vec![5, 3, 9, 1, 3];
    v.sort();                                   // ascending, stable
    println!("{v:?}");                          // [1, 3, 3, 5, 9]
    v.sort_by(|a, b| b.cmp(a));                 // descending
    println!("{v:?}");                          // [9, 5, 3, 3, 1]
    v.reverse();                                // or just reverse a sorted Vec
    println!("{v:?}");                          // [1, 3, 3, 5, 9]

    let mut words = vec!["pear", "fig", "banana", "kiwi"];
    words.sort_by_key(|w| w.len());             // by a derived key
    println!("{words:?}");                      // ["fig", "pear", "kiwi", "banana"]
    words.sort_unstable();                      // faster, may reorder equal items
    println!("{words:?}");                      // ["banana", "fig", "kiwi", "pear"]

    // Several keys: longest first, then alphabetical
    let mut w2 = vec!["bb", "a", "ccc", "aa", "c"];
    w2.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    println!("{w2:?}");                         // ["ccc", "aa", "bb", "a", "c"]

    // Searching
    println!("{}", v.contains(&5));             // true, linear scan
    println!("{:?}", v.binary_search(&5));      // Ok(3), needs a sorted slice
    println!("{:?}", v.binary_search(&4));      // Err(3): where 4 would go
    let pos = v.iter().position(|&x| x > 3);
    println!("{pos:?}");                        // Some(3)

    // Floats are not Ord: sort with total_cmp
    let mut f: Vec<f64> = vec![2.5, -1.0, 3.0];
    f.sort_by(|a, b| a.total_cmp(b));
    println!("{f:?}");                          // [-1.0, 2.5, 3.0]
}
```

▶ Run: `cargo run -p basics-09-collections --example s03_sort`

- `sort()` is **stable**: equal elements keep their original order. `sort_unstable()` may reorder equal elements, uses no extra memory and is usually faster. For plain numbers you cannot tell the difference, so prefer `sort_unstable` there.
- `sort_by(|a, b| ...)` takes a comparison that returns `std::cmp::Ordering`. Swap `a` and `b` to sort descending. Chain keys with `.then(...)` or `.then_with(|| ...)`.
- `sort_by_key(|x| key)` sorts by a derived key. The closure may run more than once per element; if the key is expensive to compute, `sort_by_cached_key` computes it once each.
- `contains(&x)` and `position(...)` are linear scans. `binary_search(&x)` is O(log n) but only correct on a sorted slice. It returns `Ok(index)` when found and `Err(index)` with the insertion point when not. On an unsorted slice it does not panic; the answer is just meaningless.

`sort()` requires `Ord`, a total order. Floats are only `PartialOrd`, because `NaN` is not less than, equal to or greater than anything (see [Types](../02-types/README.md)):

```rust
let mut v: Vec<f64> = vec![2.5, -1.0, 3.0];
v.sort();
println!("{v:?}");
```

▶ Must fail with E0277: [snippets/s03_sort_floats.rs](snippets/s03_sort_floats.rs) (rustc: the trait bound `f64: Ord` is not satisfied)

The fix is in the example above: `sort_by(|a, b| a.total_cmp(b))`, which orders every float including `NaN` and the two zeros.

`binary_search` plus `insert` keeps a Vec sorted as you add to it:

```rust
let mut sorted = vec![10, 20, 30];
for x in [25, 5, 20] {
    let i = match sorted.binary_search(&x) {
        Ok(i) => i,      // already there: insert next to it
        Err(i) => i,     // not there: i is where it belongs
    };
    sorted.insert(i, x);
}
println!("{sorted:?}"); // [5, 10, 20, 20, 25, 30]
```

▶ Run: `cargo run -p basics-09-collections --example s03_binary_search_insert`

Each insert is still O(n) because of the shift. For many inserts into a large sorted collection, a `BTreeSet` or `BTreeMap` (Section 8) is the better tool.

**Quiz:** Predict the output:

```rust
let mut people = vec![("cy", 30), ("al", 25), ("bo", 30), ("di", 25)];
people.sort_by_key(|&(_, age)| age);
let names: Vec<&str> = people.iter().map(|&(n, _)| n).collect();
println!("{names:?}");
```

- **A.** `["al", "di", "cy", "bo"]`
- **B.** `["al", "di", "bo", "cy"]`
- **C.** It depends on the run

<details>
<summary>Answer</summary>

**A.** `["al", "di", "cy", "bo"]`

Right. `sort_by_key` is stable, so the two 25-year-olds stay in input order (`al` before `di`) and so do the two 30-year-olds (`cy` before `bo`). The names are not compared at all. B would need a second key: `sort_by_key(|&(n, age)| (age, n))`.

▶ Run: `cargo run -p basics-09-collections --example quiz_s03_stable_sort`

</details>

### Pitfalls

- `binary_search` on data you forgot to sort gives a wrong answer without any error.
- `sort_by(|a, b| a.partial_cmp(b).unwrap())` for floats panics on `NaN`. Use `total_cmp`.
- `v.sort().reverse()` does not compile (E0599, no method `reverse` on `()`): `sort` returns `()`. Call them as two statements, or sort descending with `sort_by(|a, b| b.cmp(a))`. ▶ [snippets/s03_sort_returns_unit.rs](snippets/s03_sort_returns_unit.rs)

<a id="slices"></a>

## Slices, chunks and windows

A `&[T]` is a borrowed view of a contiguous run of elements: a pointer and a length (see [Types](../02-types/README.md) for the layout). `&v[a..b]` borrows elements `a` up to, not including, `b`. A `&Vec<T>` coerces to `&[T]` automatically, so write functions that take slices and they accept Vecs, arrays and sub-ranges.

```rust
fn total(xs: &[i32]) -> i32 {               // accepts any slice of i32
    let mut sum = 0;
    for x in xs {
        sum += x;
    }
    sum
}

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6, 7];
    let mid: &[i32] = &v[2..5];             // elements 2, 3, 4 (end excluded)
    println!("{mid:?} {:?} {:?}", &v[..2], &v[5..]); // [3, 4, 5] [1, 2] [6, 7]
    println!("{} {}", total(&v), total(mid)); // 28 12

    let (left, right) = v.split_at(3);
    println!("{left:?} {right:?}");         // [1, 2, 3] [4, 5, 6, 7]

    for c in v.chunks(3) {
        print!("{c:?} ");                   // [1, 2, 3] [4, 5, 6] [7]
    }
    println!();
    for w in v.windows(3) {
        print!("{} ", w.iter().sum::<i32>()); // 6 9 12 15 18
    }
    println!();

    let mut m = vec![1, 2, 3, 4];
    for x in &mut m[1..3] {                 // mutate only part of it
        *x *= 10;
    }
    m[..2].reverse();                       // slice methods work on a sub-range
    println!("{m:?}");                      // [20, 1, 30, 4]
}
```

▶ Run: `cargo run -p basics-09-collections --example s04_slices`

- `split_at(i)` gives two non-overlapping slices; `split_at_mut` gives two `&mut` halves that you can change at the same time.
- `chunks(n)` yields pieces of `n` elements; the last one may be shorter. `chunks_exact(n)` skips the short tail (you can get it with `.remainder()`).
- `windows(n)` yields every run of `n` neighbours, overlapping. Use it for moving averages or comparing each element with the next.
- Every slice method (`sort`, `reverse`, `contains`, `iter`...) works on a sub-range too: `m[..2].reverse()`.

How a `for` loop over `v`, `&v` and `&mut v` differs (by value, by `&T`, by `&mut T`) is covered in [Control flow](../04-control-flow/README.md).

A range past the end panics, just like an index. `get` with a range returns `Option<&[T]>`:

```rust
let v = vec![1, 2, 3];
println!("{:?}", v.get(1..9));   // None
let s = &v[1..9];
println!("{s:?}");
```

▶ Run: `cargo run -p basics-09-collections --example s04_range_panics` (prints `None`, then panics on purpose: `range end index 9 out of range for slice of length 3`)

**Quiz:** What does this print?

```rust
let v = [1, 2, 3, 4, 5];
println!("{} {}", v.chunks(2).count(), v.windows(2).count());
```

- **A.** `2 4`
- **B.** `3 4`
- **C.** `3 5`

<details>
<summary>Answer</summary>

**B.** `3 4`

Right. `chunks(2)` gives `[1, 2]`, `[3, 4]`, `[5]`: three pieces, the last one short. `windows(2)` gives `[1, 2]`, `[2, 3]`, `[3, 4]`, `[4, 5]`: a slice of length `n` has `n - k + 1` windows of size `k`.

▶ Run: `cargo run -p basics-09-collections --example quiz_s04_chunks_windows`

</details>

### Pitfalls

- `windows(k)` on a slice shorter than `k` yields nothing, not an error. Check for that if your logic needs at least one window.
- A slice borrows the Vec. While `let s = &v[1..3];` is in use, you cannot push to `v` (same E0502 as Section 2).

<a id="utf8"></a>

## String, &str and UTF-8

A `String` is a `Vec<u8>` with one promise: the bytes are always valid UTF-8. A `&str` is a borrowed slice of such bytes. [Types](../02-types/README.md) introduced the pair; this section is about what UTF-8 means for your code.

UTF-8 stores each `char` (a Unicode scalar value) in 1 to 4 bytes. ASCII letters take 1 byte, `é` takes 2, most CJK characters 3, most emoji 4. So **the length in bytes and the number of chars differ**, and the n-th char is not at byte n.

```rust
fn main() {
    let s = String::from("héllo");
    println!("{} bytes, {} chars", s.len(), s.chars().count()); // 6 bytes, 5 chars
    println!("{:?}", s.as_bytes());          // [104, 195, 169, 108, 108, 111]

    let chars: Vec<char> = s.chars().collect();
    println!("{chars:?}");                    // ['h', 'é', 'l', 'l', 'o']
    println!("{:?}", s.chars().nth(1));       // Some('é')

    for (i, c) in s.char_indices() {
        print!("{i}:{c} ");                   // 0:h 1:é 3:l 4:l 5:o
    }
    println!();

    let reversed: String = s.chars().rev().collect();
    println!("{reversed}");                   // olléh

    // Slicing takes byte ranges, and they must land on char boundaries
    println!("{}", &s[0..1]);                 // h
    println!("{}", &s[1..3]);                 // é (2 bytes)
    println!("{:?} {:?}", s.get(0..2), s.get(0..3)); // None Some("hé")
    println!("{}", s.is_char_boundary(2));    // false
}
```

▶ Run: `cargo run -p basics-09-collections --example s05_utf8`

- `len()` is the length in **bytes**. `chars().count()` counts chars and is O(n).
- `chars()` yields `char`s, `bytes()` yields `u8`s, `char_indices()` yields `(byte_index, char)` pairs. The byte indices from `char_indices` are always safe to slice at.
- `chars().rev().collect::<String>()` reverses by char. (A "character" as a reader sees it, like a flag emoji or `e` plus a combining accent, can be several chars; handling that needs the `unicode-segmentation` crate.)
- `get(a..b)` returns `None` instead of panicking when a bound is not on a char boundary.

### Why s[0] does not compile

Indexing a string by an integer would have to pick between "the byte at 0" (often half a character) and "the char at 0" (an O(n) scan hidden behind `[]`). Rust refuses to choose:

```rust
let s = String::from("hello");
let c = s[0];
println!("{c}");
```

▶ Must fail with E0277: [snippets/s05_index_string.rs](snippets/s05_index_string.rs)

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> snippets/s05_index_string.rs:6:15
  |
6 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
  |
  = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
  = note: you can use `.chars().nth()` or `.bytes().nth()`
```

(The full message goes on to list the types that `usize` *can* index.) Ranges do work, `&s[0..1]`, but they are byte ranges, and a range that ends inside a character panics at run time:

```rust
let s = String::from("héllo");
let t = &s[0..2];
println!("{t}");
```

▶ Run: `cargo run -p basics-09-collections --example s05_slice_not_char_boundary` (panics on purpose: `end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)`)

**Quiz:** What does this print?

```rust
let s = "día";
println!("{} {}", s.len(), s.chars().count());
```

- **A.** `3 3`
- **B.** `4 3`
- **C.** `6 3`

<details>
<summary>Answer</summary>

**B.** `4 3`

Right. `d` and `a` take one byte each and `í` takes two, so `len()` is 4. There are three chars.

▶ Run: `cargo run -p basics-09-collections --example quiz_s05_len`

</details>

### Pitfalls

- Truncating user text with `&s[..10]` works on ASCII test data and panics on the first name with an accent. Use `s.chars().take(10).collect::<String>()`, or find a boundary with `char_indices`.
- Using `len()` as "number of characters" in a UI is wrong for any non-ASCII text.
- `to_uppercase()` can change the length: `"ß".to_uppercase()` is `"SS"`.

```rust
let name = "Zoë Ångström";
let short: String = name.chars().take(5).collect();   // safe at any length
println!("{short}");                                   // Zoë Å
println!("{:?}", name.get(..6));                      // None: byte 6 is inside 'Å'
println!("{} -> {}", "ß", "ß".to_uppercase());        // ß -> SS
```

▶ Run: `cargo run -p basics-09-collections --example s05_pitfalls`

<a id="strops"></a>

## Building and parsing strings

To build a string, push onto a `String`, or format one in a single go.

```rust
let mut s = String::new();
s.push('R');                       // one char
s.push_str("ust");                 // a &str
s += " 2024";                      // += takes a &str too
println!("{s}");                   // Rust 2024

let a = String::from("tic");
let b = String::from("tac");
let c = String::from("toe");
let joined = format!("{a}-{b}-{c}");   // borrows all three
println!("{joined} {a}");          // tic-tac-toe tic

let plus = a + "-" + &b + "-" + &c;    // a is moved into the result
println!("{plus}");                // tic-tac-toe
// println!("{a}");                // error[E0382]: borrow of moved value: `a`

let parts = ["x", "y", "z"];
println!("{}", parts.join(", "));  // x, y, z
println!("{}", "ab".repeat(3));    // ababab
println!("{}", "Hello".to_uppercase()); // HELLO
println!("{}", "a-b-c".replace('-', "+")); // a+b+c
```

▶ Run: `cargo run -p basics-09-collections --example s06_build_strings`

- `push(char)` and `push_str(&str)` append in place. `s += "x"` is the same as `s.push_str("x")`.
- `format!` borrows its arguments and builds a new `String`. It is the clearest way to combine more than two pieces, and it can mix in numbers and other `Display` types.
- `a + &b` is `String + &str`. The `Add` impl takes the left `String` **by value**, appends to its buffer and returns it, so no new allocation is needed, but `a` is moved. The right side must be a `&str`; `&b` (a `&String`) coerces to one.
- `join` on a slice of strings and `repeat` cover the other common cases.

```rust
let a = String::from("tic");
let b = String::from("tac");
let plus = a + "-" + &b;
println!("{plus}");
println!("{a}");
```

▶ Must fail with E0382: [snippets/s06_plus_moves_left.rs](snippets/s06_plus_moves_left.rs)

```text
error[E0382]: borrow of moved value: `a`
 --> snippets/s06_plus_moves_left.rs:9:16
  |
5 |     let a = String::from("tic");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
6 |     let b = String::from("tac");
7 |     let plus = a + "-" + &b;
  |                ------- `a` moved due to usage in operator
8 |     println!("{plus}");
9 |     println!("{a}");
  |                ^ value borrowed here after move
```

### Taking strings apart

Most text processing is split, trim, parse. These methods all return `&str` slices into the original string, so they do not allocate until you collect or convert.

```rust
let csv = "ana,31,lisbon";
let fields: Vec<&str> = csv.split(',').collect();
println!("{fields:?}");                        // ["ana", "31", "lisbon"]

let age: u32 = fields[1].parse().unwrap();
println!("{}", age + 1);                       // 32

let messy = "  lots   of\tspace  ";
println!("{:?}", messy.trim());                // "lots   of\tspace"
let words: Vec<&str> = messy.split_whitespace().collect();
println!("{words:?}");                         // ["lots", "of", "space"]

println!("{:?}", "key=value=x".split_once('=')); // Some(("key", "value=x"))
println!("{:?}", "user@host".strip_prefix("user@")); // Some("host")
println!("{}", "report.txt".ends_with(".txt")); // true
println!("{:?}", "banana".find("an"));         // Some(1)

let text = "3\n4\n\n5\n";
let mut sum = 0;
for line in text.lines() {                     // no trailing "\n" in each line
    if let Ok(n) = line.trim().parse::<i32>() {
        sum += n;
    }
}
println!("{sum}");                             // 12
```

▶ Run: `cargo run -p basics-09-collections --example s06_split_parse`

- `split(pat)` splits on a `char`, a `&str` or a closure `|c: char| ...`. `split_whitespace()` splits on any run of whitespace and drops empty pieces.
- `trim()`, `trim_start()`, `trim_end()` strip whitespace. `strip_prefix` and `strip_suffix` remove a fixed piece and return `Option`, so you know whether it was there.
- `split_once` splits at the first match only and returns `Option<(&str, &str)>`.
- `lines()` splits on `\n` and also removes a `\r` before it, so Windows line endings are handled.
- `parse::<T>()` returns a `Result`. Handle it as [Error handling](../08-errors/README.md) shows; the `unwrap` here is for brevity.

**Quiz:** What does this print?

```rust
let n = "a,,b,".split(',').count();
let m = "a,,b,".split(',').filter(|p| !p.is_empty()).count();
println!("{n} {m}");
```

- **A.** `2 2`
- **B.** `3 2`
- **C.** `4 2`

<details>
<summary>Answer</summary>

**C.** `4 2`

Right. `split` yields a piece between every pair of separators, including the empty ones: `"a"`, `""`, `"b"` and the empty piece after the trailing comma. Filtering out empty strings leaves 2. `split_whitespace` does that filtering for you, but `split(' ')` does not.

▶ Run: `cargo run -p basics-09-collections --example quiz_s06_split_empty`

</details>

### Pitfalls

- `s1 + s2` with two `String`s does not compile (E0308, "expected `&str`, found `String`"). Write `s1 + &s2`. ▶ [snippets/s06_add_two_strings.rs](snippets/s06_add_two_strings.rs)
- Building a string in a loop with `s = s + ...` or `format!("{s}{x}")` copies it each time. Push onto one `String` instead.
- `" 42".parse::<i32>()` is `Err(ParseIntError { kind: InvalidDigit })`: parse does not trim. Call `trim()` first. ▶ `cargo run -p basics-09-collections --example s06_parse_does_not_trim`

<a id="hashmap"></a>

## HashMap and the entry API

A `HashMap<K, V>` maps keys to values with O(1) average insert, lookup and remove. It hashes each key to find a bucket, which is why keys must implement `Hash` and `Eq`.

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    println!("{:?}", stock.insert("apple".to_string(), 3));  // None: new key
    println!("{:?}", stock.insert("apple".to_string(), 5));  // Some(3): old value back
    stock.insert("pear".to_string(), 2);

    println!("{:?}", stock.get("apple"));        // Some(5)   (look up with a &str)
    println!("{:?}", stock.get("plum"));         // None
    println!("{}", stock.contains_key("pear"));  // true
    println!("{}", stock["pear"]);               // 2 (panics if the key is missing)

    if let Some(n) = stock.get_mut("pear") {
        *n += 10;
    }
    println!("{:?}", stock.remove("pear"));      // Some(12)
    println!("{:?}", stock.remove("pear"));      // None
    println!("{}", stock.len());                 // 1

    let from_pairs: HashMap<&str, i32> = HashMap::from([("a", 1), ("b", 2)]);
    println!("{}", from_pairs["b"]);             // 2
}
```

▶ Run: `cargo run -p basics-09-collections --example s07_hashmap_basics`

- `insert` returns the **old** value as `Option<V>`: `None` for a new key, `Some(old)` when it replaced one.
- `get` returns `Option<&V>`, `get_mut` returns `Option<&mut V>`, `remove` returns the removed `Option<V>`.
- A `HashMap<String, _>` can be looked up with a plain `&str`: `get` accepts any borrowed form of the key. You do not need to build a `String` just to search.
- `map[&key]` (or `map["key"]` for string keys) panics if the key is missing. Prefer `get` unless absence is a bug.
- `insert` takes ownership of the key and the value. Inserting a `String` moves it into the map.

### The entry API

"Look up a key, and insert a value if it is missing, then change it" is so common that it has its own API. `entry(key)` does the lookup once and returns an `Entry` you can act on:

```rust
use std::collections::HashMap;

fn main() {
    let text = "the cat saw the dog and the dog saw the cat";

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;   // insert 0 if new, then add 1
    }

    // HashMap iteration order is unspecified: sort before printing
    let mut pairs: Vec<(&str, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));  // count desc, word asc
    for (word, n) in &pairs {
        println!("{word}: {n}");
    }

    // or_default: the type's Default (0 for numbers, empty Vec, ...)
    let mut by_len: HashMap<usize, Vec<&str>> = HashMap::new();
    for word in ["ox", "cat", "be", "dog"] {
        by_len.entry(word.len()).or_default().push(word);
    }
    println!("{:?} {:?}", by_len[&2], by_len[&3]); // ["ox", "be"] ["cat", "dog"]

    // and_modify + or_insert: different code for "exists" and "new"
    let mut seen: HashMap<char, String> = HashMap::new();
    for c in "abca".chars() {
        seen.entry(c)
            .and_modify(|s| s.push_str(" again"))
            .or_insert_with(|| String::from("first"));
    }
    println!("{} | {}", seen[&'a'], seen[&'b']);   // first again | first
}
```

▶ Run: `cargo run -p basics-09-collections --example s07_entry_word_count`

| Call | Meaning |
|---|---|
| `.entry(k).or_insert(v)` | insert `v` if missing; returns `&mut V` either way |
| `.entry(k).or_insert_with(\|\| ..)` | same, but builds the value only when needed |
| `.entry(k).or_default()` | insert `V::default()` (0, `""`, empty Vec...) if missing |
| `.entry(k).and_modify(\|v\| ..).or_insert(v)` | run the closure if present, insert if not |

`*counts.entry(word).or_insert(0) += 1` is the idiom for counting: `or_insert` returns `&mut usize`, and `*` writes through it.

### Iteration order is unspecified

A `HashMap` iterates in whatever order its buckets happen to be in. The default hasher is also seeded randomly for each map (so attackers cannot craft keys that all collide), which means the order can change **from one run to the next**. If you print a map or its keys directly, your output is not reproducible. Collect into a Vec and sort, as the word-count example does, or use a `BTreeMap` (Section 8), which is always sorted by key.

### Keys need Hash and Eq

`f64` implements neither (because `NaN != NaN`), so it cannot be a key:

```rust
let mut prices: HashMap<f64, &str> = HashMap::new();
prices.insert(1.5, "tea");
println!("{}", prices.len());
```

▶ Must fail with E0599: [snippets/s07_f64_key.rs](snippets/s07_f64_key.rs)

```text
error[E0599]: the method `insert` exists for struct `HashMap<f64, &str>`, but its trait bounds were not satisfied
 --> snippets/s07_f64_key.rs:8:12
  |
8 |     prices.insert(1.5, "tea");
  |            ^^^^^^
  |
  = note: the following trait bounds were not satisfied:
          `f64: Eq`
          `f64: Hash`
```

The error is E0599 rather than a trait error because `insert` lives in an `impl` block that requires `K: Eq + Hash`; for an `f64` key that block does not apply, so the method is not found. For money, use integer cents as the key. For your own structs, `#[derive(PartialEq, Eq, Hash)]` (Section 8 quiz).

**Quiz:** What does this print?

```rust
let mut m = HashMap::new();
m.insert("k", 1);
let old = m.insert("k", 2);
println!("{old:?} {}", m["k"]);
```

- **A.** `None 2`
- **B.** `Some(1) 2`
- **C.** `Some(2) 2`

<details>
<summary>Answer</summary>

**B.** `Some(1) 2`

Right. The second `insert` replaces the value and hands back the one it replaced. If you want to keep the first value instead, use `m.entry("k").or_insert(2)`.

▶ Run: `cargo run -p basics-09-collections --example quiz_s07_insert_returns`

</details>

### Pitfalls

- Test output that prints a `HashMap` passes on your machine and fails in CI. Sort, or use `BTreeMap`.
- `if !m.contains_key(&k) { m.insert(k, v); }` hashes twice and does not read well. Use `entry`.
- `or_insert(expensive())` evaluates its argument every time, even when the key exists (the same eager-argument rule as `unwrap_or` in [Error handling](../08-errors/README.md)). Use `or_insert_with(|| expensive())` or `or_default()`.

<a id="more"></a>

## HashSet, BTreeMap, BTreeSet and VecDeque

### HashSet: membership and set operations

A `HashSet<T>` is essentially a `HashMap<T, ()>`: it stores each value once and answers "is it in there?" in O(1) on average. `insert` returns `false` when the value was already present, which makes "first time seeing this?" checks a one-liner.

```rust
use std::collections::HashSet;

fn sorted(set: &HashSet<i32>) -> Vec<i32> {
    let mut v: Vec<i32> = set.iter().copied().collect();
    v.sort();                                  // a set has no order: sort to print
    v
}

fn main() {
    let mut a: HashSet<i32> = HashSet::new();
    println!("{} {}", a.insert(1), a.insert(1)); // true false: already there
    a.extend([2, 3, 4]);
    let b: HashSet<i32> = HashSet::from([3, 4, 5, 6]);

    let union: HashSet<i32> = a.union(&b).copied().collect();
    let inter: HashSet<i32> = a.intersection(&b).copied().collect();
    let diff: HashSet<i32> = a.difference(&b).copied().collect();
    let sym: HashSet<i32> = a.symmetric_difference(&b).copied().collect();
    println!("{:?}", sorted(&union));          // [1, 2, 3, 4, 5, 6]
    println!("{:?}", sorted(&inter));          // [3, 4]
    println!("{:?}", sorted(&diff));           // [1, 2]
    println!("{:?}", sorted(&sym));            // [1, 2, 5, 6]

    println!("{}", a.contains(&3));            // true
    println!("{}", inter.is_subset(&a));       // true
    let unique = "mississippi".chars().collect::<HashSet<char>>().len();
    println!("{unique}");                      // 4
}
```

▶ Run: `cargo run -p basics-09-collections --example s08_hashset`

`union`, `intersection`, `difference` and `symmetric_difference` return lazy iterators of `&T`; `.copied()` (or `.cloned()` for non-`Copy` types) plus `collect` turns them into a new set. Like `HashMap`, a `HashSet` has no defined order, so the helper sorts before printing.

### BTreeMap and BTreeSet: always sorted

The `BTree` versions keep their keys in sorted order. Operations are O(log n) instead of O(1) average, and keys need `Ord` instead of `Hash`. In return you get deterministic iteration, the smallest and largest key for free, and **range queries**:

```rust
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let mut scores: BTreeMap<&str, u32> = BTreeMap::new();
    scores.insert("cy", 70);
    scores.insert("al", 90);
    scores.insert("bo", 85);
    println!("{scores:?}");                          // {"al": 90, "bo": 85, "cy": 70}
    println!("{:?}", scores.first_key_value());      // Some(("al", 90))

    let mut temps: BTreeMap<u32, f64> = BTreeMap::new(); // hour -> temperature
    for (h, t) in [(6, 12.5), (9, 15.0), (12, 21.0), (15, 22.5), (18, 17.0)] {
        temps.insert(h, t);
    }
    for (h, t) in temps.range(9..=15) {              // keys from 9 to 15 inclusive
        print!("{h}h={t} ");                         // 9h=15 12h=21 15h=22.5
    }
    println!();

    let set: BTreeSet<char> = "hello world".chars().filter(|c| c.is_alphabetic()).collect();
    println!("{set:?}");                             // {'d', 'e', 'h', 'l', 'o', 'r', 'w'}
    let after_k: Vec<&char> = set.range('k'..).collect();
    println!("{after_k:?}");                         // ['l', 'o', 'r', 'w']
}
```

▶ Run: `cargo run -p basics-09-collections --example s08_btree`

- Printing a `BTreeMap` with `{:?}` always gives the same output, sorted by key.
- `range(a..b)` (or `a..=b`, `a..`) visits only the keys in that range, without scanning the rest.
- `first_key_value()` and `last_key_value()` give the smallest and largest entries; `pop_first()` and `pop_last()` remove them.
- The entry API works the same way as on `HashMap`.

### VecDeque: a queue

`Vec` is fast at the back and slow at the front. A `VecDeque<T>` is a ring buffer: it can push and pop at **both** ends in O(1), which makes it the standard queue.

```rust
use std::collections::VecDeque;

fn main() {
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("ana");                  // join at the back
    queue.push_back("bo");
    queue.push_back("cy");
    queue.push_front("vip");                 // cut in at the front
    println!("{queue:?}");                   // ["vip", "ana", "bo", "cy"]

    while let Some(next) = queue.pop_front() { // serve from the front, O(1)
        print!("{next} ");                   // vip ana bo cy
    }
    println!();

    // Keep only the last 3 readings
    let mut last3: VecDeque<i32> = VecDeque::with_capacity(3);
    for reading in [5, 7, 9, 11, 13] {
        if last3.len() == 3 {
            last3.pop_front();
        }
        last3.push_back(reading);
    }
    println!("{last3:?} {:?}", last3.front()); // [9, 11, 13] Some(9)
    let as_vec: Vec<i32> = last3.into_iter().collect();
    println!("{as_vec:?}");                  // [9, 11, 13]
}
```

▶ Run: `cargo run -p basics-09-collections --example s08_vecdeque`

The "last 3 readings" loop is the core of Exercise 5. A `VecDeque` can be indexed (`q[0]`) and iterated like a Vec, but its elements may wrap around the end of the buffer, so it cannot give you one `&[T]` for everything; `make_contiguous()` or `as_slices()` handle that when you need it.

**Quiz:** Does this compile?

```rust
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
struct Point { x: i32, y: i32 }

fn main() {
    let mut seen = HashSet::new();
    seen.insert(Point { x: 1, y: 2 });
    println!("{}", seen.len());
}
```

- **A.** Yes: `PartialEq` and `Eq` are enough to compare points
- **B.** No: `Point` does not implement `Hash`
- **C.** No: a `HashSet` cannot hold structs

<details>
<summary>Answer</summary>

**B.** No: `Point` does not implement `Hash`

Right. A hash set has to hash each value to find its bucket before it compares anything. The compiler says so and suggests the fix: "consider annotating `Point` with `#[derive(Hash)]`". With `#[derive(Debug, PartialEq, Eq, Hash)]` it compiles, and inserting the same point twice leaves one element.

▶ Must fail with E0277: [snippets/quiz_s08_hashset_needs_hash.rs](snippets/quiz_s08_hashset_needs_hash.rs)

▶ The fixed version: `cargo run -p basics-09-collections --example quiz_s08_hashset_derive_hash`

</details>

### Pitfalls

- Using a `Vec` as a queue with `remove(0)` is O(n) per pop. Use `VecDeque`.
- Implementing `Hash` by hand so that it disagrees with `Eq` (two equal values with different hashes) silently breaks lookups. Derive both, or keep them in sync.
- Do not change a key's contents while it is inside a map or set (for example through `RefCell`). Its hash no longer matches its bucket.

<a id="choose"></a>

## Iterator adapters and choosing a collection

### A first look at map, filter and collect

Every collection can produce an iterator, and `collect` can build any collection back from one. In between, *adapters* such as `map` and `filter` transform the items lazily. This is the everyday way to turn one collection into another:

```rust
use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];

    // map + filter + collect into a Vec
    let even_squares: Vec<i32> = nums.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect();
    println!("{even_squares:?}");                   // [4, 16, 36]

    // The same adapters, collected into a String (chars) and a String (&strs)
    let shout: String = "hello".chars().map(|c| c.to_ascii_uppercase()).collect();
    let initials: String = ["Grace", "Ada", "Linus"].iter().map(|n| &n[..1]).collect();
    println!("{shout} {initials}");                 // HELLO GAL

    // Collect (key, value) pairs into a map
    let names = ["ana", "bo", "cyrus"];
    let lens: HashMap<&str, usize> = names.iter().map(|&n| (n, n.len())).collect();
    println!("{}", lens["cyrus"]);                  // 5

    let ages = [31, 25, 47];
    let sorted: BTreeMap<&str, i32> = names.iter().copied().zip(ages).collect();
    println!("{sorted:?}");                         // {"ana": 31, "bo": 25, "cyrus": 47}

    // ... and into a set, to drop duplicates
    let unique: HashSet<char> = "banana".chars().collect();
    println!("{}", unique.len());                   // 3

    // Some adapters end with a single value instead of a collection
    let total: i32 = nums.iter().sum();
    let max = nums.iter().max();
    let any_big = nums.iter().any(|&x| x > 5);
    println!("{total} {max:?} {any_big}");          // 21 Some(6) true
}
```

▶ Run: `cargo run -p basics-09-collections --example s09_adapters`

- `iter()` yields `&T`, so closures see references: `filter(|&&x| ...)` destructures the `&&i32` that `filter` passes, and `map(|&x| ...)` copies the `i32` out. `copied()` does the same for the whole iterator.
- `collect` builds whatever type you ask for: a `Vec<T>`, a `String` from `char`s or `&str`s, a `HashMap` or `BTreeMap` from `(key, value)` pairs, a `HashSet` from values. `zip` pairs two iterators up, which is a quick way to make those pairs.
- `sum`, `max`, `min`, `count`, `any` and `all` consume the iterator and return one value.

`collect` cannot guess the target, so you have to name it with a type annotation or a turbofish (`collect::<Vec<_>>()`):

```rust
let doubled = [1, 2, 3].iter().map(|x| x * 2).collect();
println!("{}", doubled.len());
```

▶ Must fail with E0282: [snippets/s09_collect_needs_type.rs](snippets/s09_collect_needs_type.rs) (`type annotations needed`; the compiler suggests `let doubled: Vec<_> = ...`)

How adapters are lazy, how to write your own iterator, `fold`, and what this compiles to are in [Closures and iterators](../../02-advanced/04-closures-iterators/README.md).

### Choosing a collection

| You need | Use | Notes |
|---|---|---|
| a list in order, indexed by position | `Vec<T>` | the default; fast push/pop at the end |
| text you own and change | `String` | UTF-8; borrow as `&str` |
| a read-only view of part of a list or string | `&[T]` / `&str` | no copy, no allocation |
| look up values by key, order irrelevant | `HashMap<K, V>` | O(1) average; keys `Hash + Eq` |
| look up by key, sorted output or ranges | `BTreeMap<K, V>` | O(log n); keys `Ord` |
| "have I seen this?" or set algebra | `HashSet<T>` | or `BTreeSet<T>` for sorted |
| a queue, or pushes and pops at both ends | `VecDeque<T>` | ring buffer |
| always take the largest item next | `BinaryHeap<T>` | a priority queue; wrap in `std::cmp::Reverse` for smallest |
| a fixed number of items known at compile time | `[T; N]` | on the stack, no heap |

When in doubt, start with `Vec`. For a few dozen elements, a linear scan of a Vec can beat a hash map, and it is simpler. Switch when profiling or the shape of the problem (lookup by key, sorted order, queue) says so. `std::collections::LinkedList` exists but is rarely the right choice; `Vec` or `VecDeque` is almost always faster.

**Quiz:** What does this print?

```rust
let s: String = ["a", "b", "c"].iter().rev().map(|x| x.to_uppercase()).collect();
println!("{s}");
```

- **A.** `ABC`
- **B.** `CBA`
- **C.** Compile error: cannot collect `String`s into a `String`

<details>
<summary>Answer</summary>

**B.** `CBA`

Right. `rev()` walks the array from the end, `map` upper-cases each `&str` into a new `String`, and `String` implements `FromIterator<String>`, so `collect` concatenates them.

▶ Run: `cargo run -p basics-09-collections --example quiz_s09_collect_string`

</details>

### Pitfalls

- `collect::<Vec<_>>()` followed by `.iter()` to keep going allocates for nothing. Chain the adapters and collect once at the end.
- `map` with side effects and no consumer does nothing, because adapters are lazy. Use a `for` loop when you want effects.

<a id="exercises"></a>

## Graded exercises

Each exercise is a `todo!()` stub in [`src/exercises.rs`](src/exercises.rs). Try it first, then open the hint, then the solution. Check your work with:

```sh
cargo test -p basics-09-collections
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-09-collections --features solutions` runs the same tests against them.

### 1. Dedup that keeps first-occurrence order [Warm-up]

Write `fn dedup_keep_first(items: &[i32]) -> Vec<i32>` that removes duplicates anywhere in the slice, keeping each value where it first appeared. `[3, 1, 3, 2, 1]` → `[3, 1, 2]`. `Vec::dedup` is not enough (it only removes neighbours), and sorting would lose the order.

<details>
<summary>Hint</summary>

Keep a `HashSet` of values already seen. `HashSet::insert` returns `true` only the first time, so it is both the check and the update.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::HashSet;

fn dedup_keep_first(items: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &x in items {
        if seen.insert(x) {
            out.push(x);
        }
    }
    out
}
```

Tested in [src/solutions.rs](src/solutions.rs).

</details>

### 2. Run-length encoding [Easy-medium]

Write `fn run_length(s: &str) -> String` that replaces each run of the same char by the char followed by the run length: `"aaabcc"` → `"a3b1c2"`, `""` → `""`, `"ééx"` → `"é2x1"`. Work on chars, not bytes.

<details>
<summary>Hint</summary>

Iterate `s.chars()`. Keep the current char and a count. When the next char differs, push the finished run onto the output (`push` for the char, `push_str(&count.to_string())` for the number) and start a new one. Do not forget the last run after the loop, and handle the empty string first (`let ... else` on `chars.next()` reads well).

</details>

<details>
<summary>Show solution</summary>

```rust
fn run_length(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    let Some(mut current) = chars.next() else {
        return out;
    };
    let mut count = 1;
    for c in chars {
        if c == current {
            count += 1;
        } else {
            out.push(current);
            out.push_str(&count.to_string());
            current = c;
            count = 1;
        }
    }
    out.push(current);
    out.push_str(&count.to_string());
    out
}
```

Tested in [src/solutions.rs](src/solutions.rs), including the empty string, `"zzzzzzzzzzzz"` (a two-digit count) and `"ééx"`.

</details>

### 3. Top-k words with ties broken alphabetically [Medium]

Write `fn top_words(text: &str, k: usize) -> Vec<(String, usize)>`. A word is a run of alphanumeric chars, compared in lowercase. Return up to `k` `(word, count)` pairs, highest count first; equal counts are ordered alphabetically. `top_words("b a B c a b", 2)` → `[("b", 3), ("a", 2)]`.

<details>
<summary>Hint</summary>

`text.split(|c: char| !c.is_alphanumeric())` gives the words plus some empty pieces to skip. Count with `*counts.entry(word.to_lowercase()).or_insert(0) += 1`. Then collect the map into a `Vec`, sort it with `sort_by` on count descending `.then_with` word ascending, and `truncate(k)`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::HashMap;

fn top_words(text: &str, k: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        if !word.is_empty() {
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.truncate(k);
    pairs
}
```

Tested in [src/solutions.rs](src/solutions.rs). Sorting the whole Vec is O(n log n) in the number of distinct words; for a huge vocabulary and a small `k`, a `BinaryHeap` of size `k` does better, but this is the clear version.

</details>

### 4. Group anagrams into a BTreeMap [Medium-hard]

Write `fn group_anagrams(words: &[&str]) -> BTreeMap<String, Vec<String>>`. The key of a word is its lowercase chars, sorted, as a `String` (`"Listen"` → `"eilnst"`). Each key maps to the words with that key, in input order and spelled as given. `["listen", "google", "Silent", "enlist", "elgoog", "cat"]` gives the keys `"act"`, `"eggloo"`, `"eilnst"`, in that order, with `"eilnst"` → `["listen", "Silent", "enlist"]`.

<details>
<summary>Hint</summary>

Build the key with `word.to_lowercase().chars().collect::<Vec<char>>()`, `sort()` it, then `collect::<String>()`. Push the word with `groups.entry(key).or_default().push(word.to_string())`. The `BTreeMap` sorts the keys for you.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::BTreeMap;

fn group_anagrams(words: &[&str]) -> BTreeMap<String, Vec<String>> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for &word in words {
        let mut letters: Vec<char> = word.to_lowercase().chars().collect();
        letters.sort();
        let key: String = letters.into_iter().collect();
        groups.entry(key).or_default().push(word.to_string());
    }
    groups
}
```

Tested in [src/solutions.rs](src/solutions.rs). Because the result is a `BTreeMap`, the tests can compare `g.keys()` against a fixed list; with a `HashMap` they would have to sort first.

</details>

### 5. A ring buffer of the last N values [Hard]

Write a `LastN` type that remembers only the last `cap` values pushed. It needs `new(cap)`, `push(x)`, `len()`, `is_empty()`, `to_vec()` (oldest first) and `average() -> Option<f64>`. `LastN::new(0)` stores nothing. In the crate the struct and its fields (`cap: usize`, `items: VecDeque<i32>`) are given, with `todo!()` bodies.

<details>
<summary>Hint</summary>

On `push`, if the deque is already full, `pop_front()` before `push_back(x)`. Treat `cap == 0` first, or the "full" check never fires and the buffer grows forever. For the average, sum as `i64` (two `i32::MAX` values overflow an `i32`) and divide as `f64`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::VecDeque;

#[derive(Debug)]
struct LastN {
    cap: usize,
    items: VecDeque<i32>,
}

impl LastN {
    fn new(cap: usize) -> Self {
        LastN {
            cap,
            items: VecDeque::with_capacity(cap),
        }
    }

    fn push(&mut self, x: i32) {
        if self.cap == 0 {
            return;
        }
        if self.items.len() == self.cap {
            self.items.pop_front();
        }
        self.items.push_back(x);
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn to_vec(&self) -> Vec<i32> {
        self.items.iter().copied().collect()
    }

    fn average(&self) -> Option<f64> {
        if self.items.is_empty() {
            return None;
        }
        let sum: i64 = self.items.iter().map(|&x| x as i64).sum();
        Some(sum as f64 / self.items.len() as f64)
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs), including a zero capacity, a partly filled buffer and two `i32::MAX` values.

</details>

<a id="recap"></a>

## Cheat sheet

| Task | Code |
|---|---|
| make a Vec | `Vec::new()`, `vec![1, 2, 3]`, `vec![0; n]`, `Vec::with_capacity(n)`, `iter.collect()` |
| add / remove at the end | `push(x)`, `pop()` → `Option<T>` |
| add / remove in the middle | `insert(i, x)`, `remove(i)` (O(n)); `swap_remove(i)` (O(1), reorders) |
| filter in place | `retain(\|x\| ..)`; neighbours only: `dedup()` |
| read safely | `get(i)` → `Option<&T>`, `first()`, `last()`; `v[i]` panics when out of range |
| sort | `sort()` (stable), `sort_unstable()`, `sort_by(\|a, b\| ..)`, `sort_by_key(\|x\| ..)`; floats: `sort_by(\|a, b\| a.total_cmp(b))` |
| search | `contains(&x)`, `iter().position(..)`; sorted: `binary_search(&x)` → `Ok(i)` / `Err(insert_at)` |
| views | `&v[a..b]`, `split_at(i)`, `chunks(n)`, `windows(n)` |
| string length | `len()` bytes; `chars().count()` chars |
| string by char | `chars()`, `char_indices()`, `chars().rev().collect::<String>()` |
| string slice | `&s[a..b]` byte range, panics off a char boundary; `s.get(a..b)` → `Option` |
| build a string | `push(c)`, `push_str(s)`, `+=`, `format!(..)`, `join(sep)`; `a + &b` moves `a` |
| take a string apart | `split`, `split_whitespace`, `split_once`, `trim`, `lines`, `strip_prefix`, `parse::<T>()` |
| HashMap | `insert` → old value, `get`, `get_mut`, `contains_key`, `remove` |
| count / group | `*m.entry(k).or_insert(0) += 1`, `m.entry(k).or_default().push(v)` |
| deterministic map output | collect into a Vec and sort, or use `BTreeMap` |
| sets | `HashSet::insert` → `bool`; `union`, `intersection`, `difference`, `symmetric_difference` |
| sorted map / range | `BTreeMap`, `range(a..=b)`, `first_key_value()` |
| queue | `VecDeque`: `push_back`, `pop_front` (both ends O(1)) |
| transform | `iter().filter(..).map(..).collect::<Vec<_>>()` (also into `String`, maps, sets) |

## Further reading

- [The Book, chapter 8: Common collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [`std::collections` module docs](https://doc.rust-lang.org/std/collections/index.html), including the performance table and "when should you use which collection"
- [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html), [slice methods](https://doc.rust-lang.org/std/primitive.slice.html), [`String`](https://doc.rust-lang.org/std/string/struct.String.html), [`str` methods](https://doc.rust-lang.org/std/primitive.str.html)
- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) and [`Entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

---

[Back to the Rust Basics overview](../README.md) · [Next: Traits and generics, a first look](../10-traits-generics/README.md)
