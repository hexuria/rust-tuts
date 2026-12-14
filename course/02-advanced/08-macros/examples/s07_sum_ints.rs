// Lesson section 7: Function-like and attribute proc macros
// sum_ints! from derive/src/lib.rs, imported as `pm`.

use advanced_08_macros_derive as pm;

fn main() {
    let total: i32 = pm::sum_ints!(1, 2, 3, 0x10);
    // The output literal is unsuffixed, so the caller's type wins.
    let small: u8 = pm::sum_ints!(1, 2, 3);
    let big: i64 = pm::sum_ints!(4_000_000_000, 1);
    println!("{total} {small} {big}");
}

// expect-stdout:
// 22 6 4000000001
