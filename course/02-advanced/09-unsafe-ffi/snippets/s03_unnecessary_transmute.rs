// Lesson section 3: transmute (the `unnecessary_transmutes` lint suggests `f32::to_bits`)
// expect-warning: unnecessary transmute

fn main() {
    let f = 1.0_f32;
    let bits: u32 = unsafe { std::mem::transmute(f) };
    println!("{bits:#x}");
}
