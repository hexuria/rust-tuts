// Lesson section 6: Tuples, unit, arrays and slices

fn main() {
    fn sum(xs: &[i32]) -> i32 {
        xs.iter().sum()
    }

    let arr = [1, 2, 3, 4, 5];
    let v = vec![4, 5];
    println!("{}", sum(&arr));          // 15  &[i32; 5] coerces to &[i32]
    println!("{}", sum(&v));            // 9   &Vec<i32> coerces too
    println!("{}", sum(&arr[1..4]));    // 9   indices 1, 2, 3 -> 2 + 3 + 4 (end excluded)

    let s: &[i32] = &arr[..];
    let back: [i32; 5] = s.try_into().unwrap();  // slice -> array: checked length
    println!("{back:?}");                        // [1, 2, 3, 4, 5]
}

// expect-stdout:
// 15
// 9
// 9
// [1, 2, 3, 4, 5]
