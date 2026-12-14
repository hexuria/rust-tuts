// Lesson section 7: Function-like and attribute proc macros
// Roughly what #[log_calls] produces for `add`, written by hand.
// Compare with s07_log_calls.rs, which uses the real attribute.

fn add(a: i32, b: i32) -> i32 {
    let name = "add";
    println!("enter {}", name);
    let result = { a + b };
    println!("exit {}", name);
    result
}

fn main() {
    println!("{}", add(2, 3));
}

// expect-stdout:
// enter add
// exit add
// 5
