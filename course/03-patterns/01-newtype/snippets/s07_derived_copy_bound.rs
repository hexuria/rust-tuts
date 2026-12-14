// Lesson section 7: Phantom-typed IDs
// expect-error: E0382

use std::marker::PhantomData;

#[derive(Debug, Clone, Copy)]
struct Id<T>(u64, PhantomData<T>);

struct User {
    name: String,
}

fn main() {
    let a: Id<User> = Id(1, PhantomData);
    let b = a;
    println!("{} {}", a.0, b.0);
}
