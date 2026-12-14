// Lesson section 5: a mutable slice changes elements, not the length

fn add_one_all(v: &mut [i32]) { for x in v.iter_mut() { *x += 1; } }

fn main() {
    let mut nums = vec![1, 2, 3];
    add_one_all(&mut nums);      // &mut Vec<i32> -> &mut [i32]
    println!("{nums:?}");         // [2, 3, 4]
}

// expect-stdout:
// [2, 3, 4]
