// Lesson section 5: unsafe trait versus unsafe fn (quiz)
// expect-error: E0200

unsafe trait Zeroable {}
impl Zeroable for u32 {}
fn main() {}
