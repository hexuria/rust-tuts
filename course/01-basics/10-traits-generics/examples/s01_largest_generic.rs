// Lesson section 1: why generics (one generic function)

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
    println!("{}", largest(&[34, 50, 25, 100, 65]));   // 100   (T = i32)
    println!("{}", largest(&['y', 'm', 'a', 'q']));    // y     (T = char)
    println!("{}", largest(&[1.5, -2.0, 0.25]));       // 1.5   (T = f64)
}

// expect-stdout:
// 100
// y
// 1.5
