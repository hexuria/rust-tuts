// Lesson section 6 pitfall: parse does not trim

fn main() {
    println!("{:?}", " 42".parse::<i32>());         // Err(ParseIntError { kind: InvalidDigit })
    println!("{:?}", " 42".trim().parse::<i32>());  // Ok(42)
}

// expect-stdout:
// Err(ParseIntError { kind: InvalidDigit })
// Ok(42)
