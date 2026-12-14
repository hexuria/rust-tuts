// Lesson section 6: Ord requires Eq (and PartialOrd)
// expect-error: E0277

#[derive(PartialEq, PartialOrd, Ord)]   // error[E0277]: the trait bound `Version: Eq` is not satisfied
struct Version {
    major: u32,
    minor: u32,
}

fn main() {}
