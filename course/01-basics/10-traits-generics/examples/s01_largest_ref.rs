// Lesson section 1: return a reference instead, and drop the Copy bound

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let words = vec![String::from("pear"), String::from("fig"), String::from("plum")];
    println!("{}", largest(&words));          // plum
    println!("{}", largest(&[3, 9, 2]));       // 9
}

// expect-stdout:
// plum
// 9
