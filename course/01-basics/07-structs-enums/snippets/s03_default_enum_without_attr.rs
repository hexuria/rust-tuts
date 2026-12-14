// Lesson section 3: #[derive(Default)] on an enum needs a #[default] variant
// expect-error: E0665

#[derive(Default)]
enum Level { Low, High }

fn main() {}
