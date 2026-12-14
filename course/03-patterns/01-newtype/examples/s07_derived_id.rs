// Lesson section 7: Phantom-typed IDs
// The README fragment, plus the import and a `main` that uses it with an
// entity type that happens to be Copy, Eq and Hash, so every derive applies.
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id<T>(u64, PhantomData<T>);

fn main() {
    let a: Id<u8> = Id(1, PhantomData);
    let b = a; // a copy, because u8: Copy
    println!("{a:?} {}", a == b);
}

// expect-stdout:
// Id(1, PhantomData<u8>) true
