// Lesson section 4: Allocation: Vec, String and boxed slices

use std::rc::Rc;

fn main() {
    let mut v = Vec::with_capacity(10);
    v.extend([1u32, 2, 3]);
    println!("{} {}", v.len(), v.capacity());

    // into_boxed_slice drops the spare capacity (one reallocation here).
    let frozen: Box<[u32]> = v.into_boxed_slice();
    println!("{}", frozen.len());

    println!("Vec<u32> {}  Box<[u32]> {}", size_of::<Vec<u32>>(), size_of::<Box<[u32]>>());
    println!("String {}  Box<str> {}  Rc<str> {}", size_of::<String>(), size_of::<Box<str>>(), size_of::<Rc<str>>());

    // Many owners of one immutable string: clone the Rc, not the text.
    let name: Rc<str> = Rc::from("a long, shared, never-changing name");
    let copies: Vec<Rc<str>> = (0..3).map(|_| Rc::clone(&name)).collect();
    println!("{} {}", copies.len(), Rc::strong_count(&name));
}

// expect-stdout:
// 3 10
// 3
// Vec<u32> 24  Box<[u32]> 16
// String 24  Box<str> 16  Rc<str> 16
// 3 4
