// Lesson section 4: Unsafe operations inside unsafe fn need their own block (compiles with a warning and prints 5)
// expect-warning: dereference of raw pointer is unsafe and requires unsafe block

/// # Safety
/// `p` must be non-null, aligned and valid for reads.
unsafe fn read_it(p: *const i32) -> i32 {
    *p
}

fn main() {
    let x = 5;
    // SAFETY: &raw const x is valid for reads.
    println!("{}", unsafe { read_it(&raw const x) });
}
