// Lesson section 3: Enums, niches, fat pointers and zero-sized types

fn main() {
    let v: Vec<()> = Vec::new();
    println!("{}", v.capacity());
}

// expect-stdout:
// 18446744073709551615
