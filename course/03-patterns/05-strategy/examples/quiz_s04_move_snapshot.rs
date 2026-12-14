// Lesson section 4: Closures as strategies

fn main() {
    let mut base: u64 = 100;
    let backoff = move |n: u32| base << n;
    base = 1000;
    println!("{} {}", backoff(1), base);
}

// expect-stdout:
// 200 1000
