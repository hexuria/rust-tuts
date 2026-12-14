// Lesson section 5 quiz: arms with guards don't count towards exhaustiveness
// expect-error: E0004

fn f(o: Option<i32>) -> i32 {
    match o {
        Some(n) if n > 0 => n,
        None => 0,
    }
}

fn main() {
    println!("{}", f(Some(1)));
}
