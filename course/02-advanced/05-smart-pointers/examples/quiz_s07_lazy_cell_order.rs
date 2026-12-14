// Lesson section 7: Lazy and once-initialized cells

use std::cell::LazyCell;

fn main() {
    let lazy = LazyCell::new(|| {
        println!("computing...");
        42
    });
    println!("before first use");
    println!("value {}", *lazy);
    println!("value {}", *lazy);
}

// expect-stdout:
// before first use
// computing...
// value 42
// value 42
