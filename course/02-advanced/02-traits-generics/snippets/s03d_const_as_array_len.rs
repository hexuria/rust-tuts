// Lesson section 3: Associated types versus generic parameters
// expect-error

trait Shape {
    const SIDES: usize;
}

fn corners<S: Shape>() -> [u8; S::SIDES] {
    [0; S::SIDES]
}

fn main() {}
