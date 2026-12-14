// Lesson section 4: Unsafe operations inside unsafe fn need their own block (the fix)

/// # Safety
/// `p` must be non-null, aligned and valid for reads.
unsafe fn read_it(p: *const i32) -> i32 {
    // SAFETY: the caller upholds this function's contract.
    unsafe { *p }
}

fn main() {
    let x = 5;
    // SAFETY: &raw const x is valid for reads.
    println!("{}", unsafe { read_it(&raw const x) });
}

// expect-stdout:
// 5
