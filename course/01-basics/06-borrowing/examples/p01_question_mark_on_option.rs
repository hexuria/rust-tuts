// Primer: Before the exercises

fn first_doubled(xs: &[i32]) -> Option<i32> {
    let first = xs.first()?; // on None, return None from the whole function
    Some(*first * 2)
}

fn main() {
    println!("{:?}", first_doubled(&[21, 5])); // Some(42)
    println!("{:?}", first_doubled(&[]));      // None
}

// expect-stdout:
// Some(42)
// None
