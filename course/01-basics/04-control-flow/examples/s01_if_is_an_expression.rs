// Lesson section 1: if / else, an expression with a type

fn classify(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else if n < 10 {
        "small"
    } else {
        "large"
    }                       // the whole chain is the function's tail expression
}

fn main() {
    let n = 7;
    let parity = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {parity}");   // 7 is odd
    println!("{} {} {} {}", classify(-1), classify(0), classify(n), classify(42));
}

// expect-stdout:
// 7 is odd
// negative zero small large
