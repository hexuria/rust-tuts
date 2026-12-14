// Lesson section 6: Function pointers: the humble strategy

fn main() {
    let v = vec![|x: i32| x + 1, |x: i32| x * 2];
    println!("{}", v[1](5));
}

// expect-stdout:
// 10
