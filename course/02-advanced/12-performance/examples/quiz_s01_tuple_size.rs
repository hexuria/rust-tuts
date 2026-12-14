// Lesson section 1: Size, alignment and size_of_val

fn main() {
    println!("{}", size_of::<(u8, u64, u8)>());
}

// expect-stdout:
// 16
