// Lesson section 4: Slices, chunks and windows

fn total(xs: &[i32]) -> i32 {               // accepts any slice of i32
    let mut sum = 0;
    for x in xs {
        sum += x;
    }
    sum
}

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6, 7];
    let mid: &[i32] = &v[2..5];             // elements 2, 3, 4 (end excluded)
    println!("{mid:?} {:?} {:?}", &v[..2], &v[5..]); // [3, 4, 5] [1, 2] [6, 7]
    println!("{} {}", total(&v), total(mid)); // 28 12

    let (left, right) = v.split_at(3);
    println!("{left:?} {right:?}");         // [1, 2, 3] [4, 5, 6, 7]

    for c in v.chunks(3) {
        print!("{c:?} ");                   // [1, 2, 3] [4, 5, 6] [7]
    }
    println!();
    for w in v.windows(3) {
        print!("{} ", w.iter().sum::<i32>()); // 6 9 12 15 18
    }
    println!();

    let mut m = vec![1, 2, 3, 4];
    for x in &mut m[1..3] {                 // mutate only part of it
        *x *= 10;
    }
    m[..2].reverse();                       // slice methods work on a sub-range
    println!("{m:?}");                      // [20, 1, 30, 4]
}

// expect-stdout:
// [3, 4, 5] [1, 2] [6, 7]
// 28 12
// [1, 2, 3] [4, 5, 6, 7]
// [1, 2, 3] [4, 5, 6] [7] 
// 6 9 12 15 18 
// [20, 1, 30, 4]
