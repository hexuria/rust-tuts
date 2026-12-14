// expect-error: E0507
// Lesson section 8: rustc: cannot move out of `self.name` which is behind a shared reference

struct User { name: String }

impl User {
    fn name(&self) -> String { self.name }
}
