// Lesson section 01: Extension traits: methods on types you don't own
// expect-error: E0390

impl str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

fn main() {}
