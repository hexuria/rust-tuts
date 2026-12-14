// Lesson section 1 quiz: u8 is PartialOrd and Copy, so this call compiles

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[1u8, 2]));   // 2
}

// expect-stdout:
// 2
