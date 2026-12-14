// Lesson section 1: What unsafe means (quiz: calling an unsafe fn without a block)
// expect-error: E0133

unsafe fn danger() -> i32 { 7 }

fn main() {
    let x = danger();
    println!("{x}");
}
