// Lesson section 8: Const generics, GATs, marker traits and PhantomData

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
    let u: Id<User> = Id::new(7);
    let _o: Id<Order> = Id::new(7);
    println!("{}", load_user(u)); // 7
    println!("{}", std::mem::size_of::<Id<User>>()); // 4
}

// expect-stdout:
// 7
// 4
