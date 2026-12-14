// Lesson section 4 quiz: None? returns None from the function immediately

fn f() -> Option<i32> {
    let a = Some(1)?;
    let b: i32 = None?;
    println!("reached");
    Some(a + b)
}

fn main() {
    println!("{:?}", f());
}

// expect-stdout:
// None
