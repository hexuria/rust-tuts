// Lesson section 3: Enums, niches, fat pointers and zero-sized types

fn main() {
    println!("{}", size_of::<Option<Option<Option<bool>>>>());
}

// expect-stdout:
// 1
