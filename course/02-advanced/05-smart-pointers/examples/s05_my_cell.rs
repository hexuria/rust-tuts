// Lesson section 5: Cell: mutation without references

use std::cell::UnsafeCell;

pub struct MyCell<T> {
    value: UnsafeCell<T>,
}

impl<T: Copy> MyCell<T> {
    pub fn new(v: T) -> Self {
        MyCell { value: UnsafeCell::new(v) }
    }
    pub fn get(&self) -> T {
        // SAFETY: no reference to the inside ever escapes, and the type is
        // !Sync (UnsafeCell is !Sync), so no other access can overlap this copy.
        unsafe { *self.value.get() }
    }
    pub fn set(&self, v: T) {
        // SAFETY: same argument; the write cannot invalidate an outstanding &T
        // because we never hand one out.
        unsafe { *self.value.get() = v }
    }
}

fn main() {
    let c = MyCell::new(1);
    let r1 = &c;
    let r2 = &c;
    r1.set(r2.get() + 41);
    println!("{}", c.get());
}

// expect-stdout:
// 42
