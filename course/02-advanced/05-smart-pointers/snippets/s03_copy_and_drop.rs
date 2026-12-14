// Lesson section 3: Drop: exactly when destructors run
// expect-error: E0184

#[derive(Clone, Copy)]
struct Token;

impl Drop for Token {
    fn drop(&mut self) {}
}

fn main() {}
