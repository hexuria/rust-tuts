// Primer: Before the exercises

fn apply_twice<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x)) // a bound like this lets you call `f` like a function
}

fn main() {
    let offset = 10;
    let add = |n| n + offset;                  // captures `offset` from the scope
    println!("{}", apply_twice(add, 1));       // 21
    println!("{}", apply_twice(|n| n * n, 3)); // 81
}

// expect-stdout:
// 21
// 81
