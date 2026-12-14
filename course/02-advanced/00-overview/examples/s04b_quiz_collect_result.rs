// Overview section 4: Closures and iterators (quiz)

fn main() {
    let r: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{r:?}");
}

// expect-stdout:
// Err(ParseIntError { kind: InvalidDigit })
