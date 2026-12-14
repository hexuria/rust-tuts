// Lesson section 7: Type inference, annotations and the turbofish (quiz)

fn main() {
    let x = 5;
    let y: u64 = x + 1;
    // Not in the quiz: ask the compiler which type it picked.
    println!("{} {y}", std::any::type_name_of_val(&x));   // u64 6
}

// expect-stdout:
// u64 6
