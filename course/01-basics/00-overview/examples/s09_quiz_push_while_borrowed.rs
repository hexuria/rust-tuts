// Overview section 9: Collections (quiz: the fix, copy the value out before pushing)

fn main() {
    let mut v = vec![1, 2, 3];
    let first = v[0];   // an i32 copy, not a borrow
    v.push(4);
    println!("{first} {v:?}");   // 1 [1, 2, 3, 4]
}

// expect-stdout:
// 1 [1, 2, 3, 4]
