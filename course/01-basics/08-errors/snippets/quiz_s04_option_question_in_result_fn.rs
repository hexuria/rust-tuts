// Lesson section 4 quiz: ? on an Option inside a function that returns Result
// expect-error: E0277

fn first_even(v: &[i32]) -> Result<i32, String> {
    let x = v.iter().find(|n| *n % 2 == 0)?;
    Ok(*x)
}

fn main() {
    println!("{:?}", first_even(&[2]));
}
