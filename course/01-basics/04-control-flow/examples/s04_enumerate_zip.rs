// Lesson section 4: enumerate and zip

fn main() {
    let fruits = ["apple", "fig", "kiwi"];
    for (i, f) in fruits.iter().enumerate() { print!("{i}:{f} "); }
    println!();
    // 0:apple 1:fig 2:kiwi

    let prices = [3, 1, 2, 9];
    for (f, p) in fruits.iter().zip(prices.iter()) { print!("{f}=${p} "); }
    println!();
    // apple=$3 fig=$1 kiwi=$2      (the 9 is ignored)

    let mut nums = vec![11, 21, 31];
    for (i, x) in nums.iter_mut().enumerate() { *x += i as i32; }
    println!("{nums:?}");
    // [11, 21, 31] becomes [11, 22, 33]
}

// expect-stdout:
// 0:apple 1:fig 2:kiwi
// apple=$3 fig=$1 kiwi=$2
// [11, 22, 33]
