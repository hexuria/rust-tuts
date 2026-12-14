// Lesson section 1: What a closure really is

fn main() {
    let fs = [|| 1, || 2];
    let total: i32 = fs.iter().map(|f| f()).sum();
    // proof of the answer: the array really is [fn() -> i32; 2]
    let _proof: [fn() -> i32; 2] = fs;
    println!("{total}");
}

// expect-stdout:
// 3
