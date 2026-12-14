// Lesson section 3: transmute (quiz: different sizes)
// expect-error: E0512

fn main() {
    let x: u32 = 1;
    let y: u64 = unsafe { std::mem::transmute(x) };
    println!("{y}");
}
