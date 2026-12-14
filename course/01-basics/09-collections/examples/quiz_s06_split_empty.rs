// Lesson section 6 quiz: split keeps empty pieces

fn main() {
    let n = "a,,b,".split(',').count();
    let m = "a,,b,".split(',').filter(|p| !p.is_empty()).count();
    println!("{n} {m}");
}

// expect-stdout:
// 4 2
