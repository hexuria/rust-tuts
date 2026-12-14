// Lesson section 5: Casting: `as` vs From / TryFrom (quiz)
// expect-error: E0277

fn main() {
    let x = 5u8;
    let y: u32 = x.into();
    let z: u8 = y.into();
}
