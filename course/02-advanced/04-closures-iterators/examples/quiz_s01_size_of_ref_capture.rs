// Lesson section 1: What a closure really is

fn main() {
    let a = 1u8;
    let by_ref = || a + 1;
    println!("{}", std::mem::size_of_val(&by_ref));
}

// expect-stdout:
// 8
