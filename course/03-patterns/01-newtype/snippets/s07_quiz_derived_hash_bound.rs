// Lesson section 7: Phantom-typed IDs
// expect-error: E0277

use std::collections::HashSet;
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id<T>(u64, PhantomData<T>);

struct User;

fn main() {
    let mut seen = HashSet::new();
    seen.insert(Id::<User>(1, PhantomData));
    println!("{}", seen.len());
}
