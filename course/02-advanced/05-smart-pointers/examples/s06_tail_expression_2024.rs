// Lesson section 6: RefCell: borrow checking at runtime
// Compiles in edition 2024. With --edition 2021, `len` fails with E0597 (`c` does not live long
// enough) because the Ref temporary in the tail expression outlives `c`.

use std::cell::RefCell;

fn len() -> usize {
    let c = RefCell::new(vec![1, 2, 3]);
    c.borrow().len()
}

fn main() {
    println!("{}", len());
}

// expect-stdout:
// 3
