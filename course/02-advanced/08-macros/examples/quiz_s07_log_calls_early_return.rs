// Lesson section 7: Function-like and attribute proc macros
// Quiz: `return` inside the pasted body skips the exit line.

use advanced_08_macros_derive::log_calls;

#[log_calls]
fn early(x: i32) -> i32 {
    if x > 0 {
        return x; // leaves the function directly
    }
    0
}

fn main() {
    let v = early(5);
    println!("returned {v}");
}

// expect-stdout:
// enter early
// returned 5
