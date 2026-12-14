// Lesson section 5: Cell: mutation without references

use std::cell::Cell;
fn f(a: &Cell<i32>, b: &Cell<i32>) -> i32 {
    a.set(1);
    b.set(2);
    a.get()
}
fn main() {
    let x = Cell::new(0);
    println!("{}", f(&x, &x));
    let y = Cell::new(0);
    let z = Cell::new(0);
    println!("{}", f(&y, &z));
}

// expect-stdout:
// 2
// 1
