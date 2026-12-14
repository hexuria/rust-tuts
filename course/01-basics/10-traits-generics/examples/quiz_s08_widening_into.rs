// Lesson section 8 quiz: u32 -> u64 can never lose information, so From exists

fn main() {
    let a: u64 = 7u32.into();
    println!("{a}");   // 7
}

// expect-stdout:
// 7
