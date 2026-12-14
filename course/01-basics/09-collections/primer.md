# Primer: Collections: Vec, String and HashMap

*This primer gives you one way to picture every standard collection, the reasons Rust's collections behave differently from Python's or Java's, and the comparison, casting and lookup details the exercises use without the lesson teaching them. The lesson itself follows.*

## The big picture

A collection is a value that owns a variable number of other values. The standard library has a small set of them: `Vec<T>` and `String` in the prelude, and `VecDeque`, `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet`, `BinaryHeap` and `LinkedList` in `std::collections`. Each one is an ordinary generic struct written in Rust, with no special support from the compiler beyond the `vec!` macro and string literals.

Everything you learned about ownership and borrowing applies to them directly. A collection owns its elements, so it frees them when it is dropped. Reading an element through it borrows the collection. Changing the collection's shape (push, insert, remove) needs `&mut`, and that is exactly where the borrow checker stops you from keeping a reference across a reallocation (lesson section "Pushing while you hold a reference").

The lesson tours each type. This primer gives you the frame that ties them together and fills in the background the exercises assume.

## Mental model

Every collection offers the same three ways in, and the method name usually tells you which one you are using:

```text
                      you get        the collection        typical methods
borrow to read        &T             keeps everything      get, iter, contains, [i], keys
borrow to change      &mut T         keeps everything      get_mut, iter_mut, entry, sort
take out              T (owned)      gives it up           pop, remove, pop_front, into_iter
```

When you are not sure what a method returns, ask which row it belongs to. `v.iter()` yields `&T`; `v.into_iter()` yields `T` and uses up `v`; `map.get(k)` gives `Option<&V>`; `map.remove(k)` gives `Option<V>`. Putting a value *in* (`push`, `insert`) moves it into the collection, so a `String` you push is no longer yours.

The second half of the model is the shape of the memory, because it explains the costs:

```text
Vec<T> / String     one contiguous buffer        fast index, fast push/pop at the end
VecDeque<T>         one buffer used as a ring    fast push/pop at both ends
HashMap / HashSet   buckets chosen by hashing    fast lookup by key, no order
BTreeMap / BTreeSet a sorted tree                lookup by key, always in order
```

Exercise 5 uses `VecDeque`. Picture it as a fixed row of slots with a moving start. With room for 4, push 1, 2, 3, 4, pop the front, then push 5:

```text
slot:     0   1   2   3
        [ 5 | 2 | 3 | 4 ]
              ^ start         in order: 2, 3, 4, 5
```

Nothing moved when 1 was removed: only the start index changed, and 5 reused the free slot. That is why `pop_front` on a `VecDeque` is O(1), while `Vec::remove(0)` shifts every remaining element.

## Why Rust does it this way

- **Python and JavaScript** lists and dicts hold references to heap objects, and assignment copies the reference. Two names can quietly share one list. In Rust, `let b = a;` *moves* the vector, and sharing takes an explicit `&a` or an explicit `a.clone()`, so you can always see where copies and aliases happen.
- **C++** has the same contiguous `std::vector` and similar costs, but a pointer or iterator into a vector that reallocates is undefined behaviour. Rust has the same layout and turns that bug into a compile error.
- **Java** collections hold boxed objects (`ArrayList<Integer>` stores pointers to `Integer` objects). A Rust `Vec<i32>` stores the integers themselves, side by side, with no per-element allocation.
- **Go** maps iterate in a deliberately varied order. Rust's `HashMap` order is also unspecified, and the default hasher is seeded randomly to resist denial-of-service attacks built from colliding keys. When you need order, you pick `BTreeMap` (sorted) rather than relying on insertion order as in Python's `dict`.
- **Strings** are UTF-8 in every Rust `String` and `&str`, so `s[0]` is not allowed: a byte index would not be a character (lesson section "Why s[0] does not compile").

The trade-off is that you choose the right type up front and say what you mean (`get` versus indexing, `iter` versus `into_iter`, `clone` when you really want a copy). In return there are no hidden copies, no hidden sharing and no reallocation bugs.

## Before the exercises

**Importing the collection types.** `Vec` and `String` are in the prelude, so they are always available. Everything else lives in `std::collections` and needs a `use`, which is why the exercise files start with `use std::collections::{BTreeMap, VecDeque};`. Forget it and the compiler tells you, including the `use` line to add:

```rust
fn main() {
    let mut seen = HashSet::new(); // error[E0433]: cannot find type `HashSet` in this scope
    seen.insert(1);
    println!("{}", seen.len());
}
```

▶ Must fail with E0433: [snippets/p01_missing_import.rs](snippets/p01_missing_import.rs)

The stubs import only what the given signatures need. If your solution uses `HashSet` or `HashMap`, add them to that `use` line.

**`Ordering`, `cmp` and `then_with`.** Exercise 3 sorts with `sort_by`, whose closure returns a `std::cmp::Ordering`: an enum with three variants, `Less`, `Equal` and `Greater`. `a.cmp(&b)` produces one for any type that implements `Ord` (integers, `char`, `String`, `&str`, tuples). To sort *descending* on a key, compare in the other order (`b.cmp(a)`). `x.then_with(|| ...)` keeps `x` unless it is `Equal`, and only then calls the closure for a tie-breaker. On a pair, `.0` and `.1` are the fields, so for a `(word, count)` tuple the count is `.1`.

```rust
use std::cmp::Ordering;

fn main() {
    println!("{:?}", 3.cmp(&5));                 // Less
    println!("{:?}", "pear".cmp("fig"));         // Greater
    println!("{}", 3.cmp(&5) == Ordering::Less); // true
    let a = ("fig", 2);
    let b = ("apple", 2);
    // count descending (note b before a), then word ascending
    let order = b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0));
    println!("{order:?}");                       // Greater: a goes after b
}
```

▶ Run: `cargo run -p basics-09-collections --example p02_ordering`

String ordering is by byte value, so it is alphabetical only for consistent case. Exercise 3 lowercases words first, which makes "alphabetical" well defined.

**Integer overflow and `as` casts.** Exercise 5 asks for the average of `i32` values "summed in `i64`". Adding two `i32::MAX` values does not fit in an `i32`: in a debug build (what `cargo test` uses) that panics with "attempt to add with overflow", and in a release build it silently wraps around. Converting each value with `x as i64` first is always lossless, because every `i32` fits in an `i64`. For the mean you then need floating point: integer division truncates, so convert both sides with `as f64` before dividing.

```rust
let big = i32::MAX;
println!("{:?}", big.checked_add(big));  // None: the sum does not fit in i32
println!("{}", big as i64 + big as i64); // 4294967294
println!("{}", 7 / 2);                   // 3: integer division truncates
println!("{}", 7 as f64 / 2 as f64);     // 3.5: `as` binds tighter than `/`
```

▶ Run: `cargo run -p basics-09-collections --example p03_overflow_and_casts`

`as` between number types never fails; going the other way (`i64 as i32`, `f64 as i32`) can silently lose information, which is why lesson 10's `From` and `TryFrom` exist.

**Indexing a map, and comparing across types.** The exercise 4 tests read `g["eilnst"]`. Maps implement indexing for reading: it returns the value or **panics** if the key is missing, so use `get` when absence is possible. The key type is `String`, yet a `&str` works for the lookup, because maps accept any borrowed form of the key. The tests also compare values of different types: `Vec<String>` with a `vec!` of `&str`, and the `Vec<&String>` from `keys()` with a list of literals. That works because `String` and `&str` can be compared with `==`, and a `Vec<T>` can be compared with a `Vec<U>` whenever `T` can be compared with `U`.

```rust
use std::collections::BTreeMap;

fn main() {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    groups.entry("act".to_string()).or_default().push("cat".to_string());
    println!("{:?}", groups["act"]);              // ["cat"]: a &str looks up a String key
    println!("{}", groups["act"] == vec!["cat"]); // true: Vec<String> == Vec<&str>
    let keys: Vec<&String> = groups.keys().collect();
    println!("{}", keys == vec!["act"]);          // true
    println!("{:?}", groups.get("dog"));          // None, where groups["dog"] would panic
}
```

▶ Run: `cargo run -p basics-09-collections --example p04_map_index_and_mixed_eq`

**Empty collections need a type.** The tests write `Vec::<i32>::new()` and `Vec::<(String, usize)>::new()`. An empty `vec![]` gives the compiler no element to infer from, so the `::<...>` (the turbofish) names the type explicitly, as `collect::<Vec<_>>()` does in the lesson.

**Private fields and a constructor.** `LastN` has private fields (`cap`, `items` have no `pub`), so code outside the module, including the tests, cannot write `LastN { cap: 3, items: ... }`. The only way to make one is `LastN::new`, which lets the type guarantee that `items.len()` never exceeds `cap`. Methods inside the `impl` can use the fields freely. This is how Rust does encapsulation: privacy is per module, not per object, and lesson 11 covers modules. The `len` and `is_empty` pair is a convention too: Clippy warns about a public `len` without `is_empty`.

**Continuing an iterator after `next()`.** A natural exercise 2 solution takes the first character with `chars.next()` (or `let ... else`, from lesson 7) and then runs `for c in chars` over the rest. A `for` loop over an iterator starts wherever the iterator currently is, so the first character is not seen twice.

## Words to know

- **length / capacity**: how many elements are stored, and how many fit before the buffer must grow.
- **amortized O(1)**: cheap on average over many operations, even though an occasional one (a reallocation) is expensive.
- **ring buffer**: a fixed buffer used circularly with a moving start index; how `VecDeque` stores its elements.
- **hash**: a number computed from a key that picks where in a `HashMap` the entry lives; keys need `Hash + Eq`.
- **entry API**: `map.entry(key)`, which finds or creates a slot in one lookup (`or_insert`, `or_default`).
- **`Ordering`**: `Less`, `Equal` or `Greater`, the result of `cmp` and of `sort_by` comparators.
- **stable sort**: a sort that keeps equal elements in their original order (`sort`, `sort_by`).
- **turbofish**: the `::<T>` syntax that names a generic type at a call site.
- **prelude**: the names every module sees without importing, including `Vec`, `String`, `Option` and `Result`.

## Common misconceptions

- **"`map[key] = value` inserts or updates."** Maps support indexing only for reading. Writing through an index is rejected:

  ```rust
  use std::collections::HashMap;

  fn main() {
      let mut counts: HashMap<&str, i32> = HashMap::new();
      counts.insert("a", 1);
      counts["a"] = 2; // error[E0594]: cannot assign to data in an index of `HashMap<&str, i32>`
      println!("{counts:?}");
  }
  ```

  ▶ Must fail with E0594: [snippets/p05_assign_through_map_index.rs](snippets/p05_assign_through_map_index.rs)

  Use `insert`, `get_mut`, or `*map.entry(k).or_insert(0) += 1`.
- **"A `HashMap` remembers insertion order."** It does not, and the order can differ between runs. Use `BTreeMap` for sorted keys, or keep a separate `Vec` if you need the order things arrived in.
- **"`for x in v` and `for x in &v` are the same."** The first moves the elements out and uses up `v`; the second borrows and yields `&T`.
- **"`Vec::with_capacity(n)` makes a vector of length `n`."** It makes an empty vector with room for `n`; `v[0]` still panics (the lesson's quiz in section 1 shows it).
- **"`s.len()` counts characters."** It counts bytes. `"é".len()` is 2; use `s.chars().count()` for characters.
- **"Integer overflow is undefined, like in C."** It is defined in Rust: a panic in debug builds and two's complement wrapping in release builds. Use `checked_`, `wrapping_` or `saturating_` methods, or a wider type, to choose the behaviour explicitly.

## Where to go next

- [The Book: Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [std: `std::collections` (with a guide to choosing a collection)](https://doc.rust-lang.org/std/collections/index.html)
- [std: `Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [std: `std::cmp::Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html)
- [The Reference: Type cast expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions)
