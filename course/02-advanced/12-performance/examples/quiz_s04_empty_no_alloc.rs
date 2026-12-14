// Lesson section 4: Allocation: Vec, String and boxed slices

fn main() {
    let a = String::new();
    let b: Vec<u64> = Vec::with_capacity(0);
    let c = String::from("");
    // A capacity of 0 means no heap allocation was made.
    println!("{} {} {}", a.capacity(), b.capacity(), c.capacity());
}

// expect-stdout:
// 0 0 0
