// Lesson section 2: two fixes for iterator invalidation

fn main() {
    // Fix 1: indices. The range 0..v.len() is computed once, so new items aren't visited.
    let mut v3 = vec![1, 2, 3];
    for i in 0..v3.len() { if v3[i] == 2 { v3.push(99); } }
    println!("{v3:?}");   // [1, 2, 3, 99]

    // Fix 2: collect, then mutate. The shared borrow ends when collect() returns.
    let mut v2 = vec![1, 2, 3];
    let extra: Vec<i32> = v2.iter().filter(|&&x| x % 2 == 1).map(|x| x * 10).collect();
    v2.extend(extra);
    println!("{v2:?}");   // [1, 2, 3, 10, 30]
}

// expect-stdout:
// [1, 2, 3, 99]
// [1, 2, 3, 10, 30]
