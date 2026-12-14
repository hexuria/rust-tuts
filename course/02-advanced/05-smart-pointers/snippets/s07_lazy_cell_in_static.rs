// Lesson section 7: Lazy and once-initialized cells
// expect-error: E0277

use std::cell::LazyCell;

static ANSWER: LazyCell<u32> = LazyCell::new(|| 42);

fn main() {
    println!("{}", *ANSWER);
}
