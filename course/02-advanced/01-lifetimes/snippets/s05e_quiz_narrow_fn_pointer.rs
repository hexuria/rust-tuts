// Lesson section 5: Variance (quiz)
// expect-error

fn narrow<'a>(f: fn(&'static str)) -> fn(&'a str) {
    f
}

fn main() {
    fn takes_static(_: &'static str) {}
    let _g = narrow(takes_static);
}
