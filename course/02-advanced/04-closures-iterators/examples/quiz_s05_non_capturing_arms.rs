// Lesson section 5: Returning and storing closures

fn pick(double: bool) -> impl Fn(i32) -> i32 {
    if double { |x| x * 2 } else { |x| x + 2 }
}

fn main() {
    println!("{} {}", pick(true)(5), pick(false)(5));
}

// expect-stdout:
// 10 7
