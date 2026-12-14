// Lesson section 2: indexing panics, get returns an Option

fn main() {
    let v = vec![10, 20, 30];
    println!("{}", v[1]);                 // 20
    println!("{:?}", v.get(1));           // Some(20)
    println!("{:?}", v.get(10));          // None
    println!("{:?} {:?}", v.first(), v.last()); // Some(10) Some(30)

    let mut m = vec![1, 2, 3];
    if let Some(x) = m.get_mut(0) {
        *x = 100;
    }
    m[2] += 5;
    println!("{m:?}");                    // [100, 2, 8]
}

// expect-stdout:
// 20
// Some(20)
// None
// Some(10) Some(30)
// [100, 2, 8]
