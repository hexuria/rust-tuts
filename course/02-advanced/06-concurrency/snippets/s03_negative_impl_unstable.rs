// Lesson section 3: Opting in and out (negative impls are unstable)
// expect-error: E0658

struct ThreadBound {
    id: u32,
}

impl !Send for ThreadBound {}

fn main() {
    let t = ThreadBound { id: 1 };
    println!("{}", t.id);
}
