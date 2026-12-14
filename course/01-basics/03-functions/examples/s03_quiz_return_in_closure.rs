// Lesson section 3: quiz. `return` inside a closure returns from the closure.

fn find() -> i32 {
    let check = |x: i32| {
        if x > 0 {
            return 1;
        }
        0
    };
    let r = check(5);
    r + 10
}

fn main() {
    println!("{}", find());
}

// expect-stdout:
// 11
