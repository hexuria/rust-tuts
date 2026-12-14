// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error: E0308
// An `Id<Order>` is not an `Id<User>`.

use std::marker::PhantomData;

struct Id<T> {
    raw: u32,
    _t: PhantomData<T>,
}

impl<T> Id<T> {
    fn new(raw: u32) -> Self {
        Id { raw, _t: PhantomData }
    }
}

struct User;
struct Order;

fn load_user(id: Id<User>) -> u32 {
    id.raw
}

fn main() {
    let o: Id<Order> = Id::new(7);
    println!("{}", load_user(o));
}
