// Lesson section 3 quiz: map_err on an Ok value

fn main() {
    let m: Result<i32, usize> = Ok::<i32, String>(5).map_err(|e| e.len());
    println!("{m:?}");
}

// expect-stdout:
// Ok(5)
