// Lesson section 5: The alternative: config structs with `Default`

struct C { a: u32, b: u32 }

impl Default for C {
    fn default() -> Self {
        println!("default() called");
        C { a: 1, b: 2 }
    }
}

#[allow(clippy::needless_update)]
fn main() {
    let c = C { a: 10, b: 20, ..Default::default() };
    println!("{} {}", c.a, c.b);
}

// expect-stdout:
// default() called
// 10 20
