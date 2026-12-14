// Lesson section 2: Deref and DerefMut: what makes a pointer feel like a pointer

use std::ops::Deref;

struct Stack(Vec<i32>);

impl Deref for Stack {
    type Target = Vec<i32>;
    fn deref(&self) -> &Vec<i32> {
        &self.0
    }
}

impl Stack {
    fn len(&self) -> usize {
        999
    }
}

fn main() {
    let s = Stack(vec![1, 2, 3]);
    println!("{}", s.len());
    println!("{}", (*s).len());
    println!("{}", s.first().unwrap());
}

// expect-stdout:
// 999
// 3
// 1
