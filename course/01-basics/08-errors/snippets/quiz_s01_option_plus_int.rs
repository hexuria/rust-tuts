// Lesson section 1 quiz: no implicit unwrapping
// expect-error: E0369

fn main() {
    let maybe: Option<i32> = Some(5);
    let x: i32 = maybe + 1;
    println!("{x}");
}
