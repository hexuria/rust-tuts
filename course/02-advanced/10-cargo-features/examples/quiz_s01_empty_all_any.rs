// Lesson section 1 quiz: all() with no arguments is true, any() with none is false

#[cfg(all())]
fn which() -> &'static str { "all()" }

#[cfg(any())]
fn which() -> &'static str { "any()" }

fn main() {
    println!("{}", which());
}

// expect-stdout:
// all()
