// Lesson section 1 quiz: assert! only needs a bool, so PartialEq alone is enough

#[derive(PartialEq)]
struct Meters(u32);

fn main() {
    assert!(Meters(3) == Meters(3));
    println!("assert! compiled and passed");
}

// expect-stdout:
// assert! compiled and passed
