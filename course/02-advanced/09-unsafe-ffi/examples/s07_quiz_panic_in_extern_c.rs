// Lesson section 7: Panics must not cross extern "C" (quiz: the process aborts)
// expect: panic

extern "C" fn boom() {
    panic!("boom");
}

fn main() {
    let r = std::panic::catch_unwind(|| boom());
    println!("caught: {}", r.is_err());
}
