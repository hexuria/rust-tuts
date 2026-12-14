// Lesson section 4: Allocation: Vec, String and boxed slices

fn main() {
    let mut names: Vec<String> = Vec::with_capacity(100);
    names.push("ferris".to_string());
    names.clear();
    println!("{} {}", names.len(), names.capacity());
}

// expect-stdout:
// 0 100
