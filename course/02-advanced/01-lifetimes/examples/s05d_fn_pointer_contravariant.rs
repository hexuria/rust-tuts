// Lesson section 5: Variance

fn widen<'a>(f: fn(&'a str)) -> fn(&'static str) {
    f // fn(&'a str) <: fn(&'static str)
}

fn print_it(s: &str) {
    println!("{s}");
}

fn main() {
    let g: fn(&'static str) = widen(print_it);
    g("called through a widened fn pointer");
}

// expect-stdout:
// called through a widened fn pointer
