// Lesson section 4 quiz: how many windows?

fn main() {
    let v = [1, 2, 3, 4, 5];
    println!("{} {}", v.chunks(2).count(), v.windows(2).count());
}

// expect-stdout:
// 3 4
