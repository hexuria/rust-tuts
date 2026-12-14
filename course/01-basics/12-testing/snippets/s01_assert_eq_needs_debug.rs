// Lesson section 1: assert_eq! prints both sides on failure, so they must implement Debug
// expect-error: E0277

#[derive(PartialEq)]
struct Meters(u32);

fn main() {
    assert_eq!(Meters(3), Meters(3));
}
