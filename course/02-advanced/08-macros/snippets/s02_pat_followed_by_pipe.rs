// expect-error
// Lesson section 2: Fragment specifiers and follow sets

fn main() {
    macro_rules! bad { ($($p:pat)|+) => {}; }
}
