// Lesson section 1: What a closure really is

fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn main() {
    let double: fn(i32) -> i32 = |x| x * 2; // no captures: coerces
    assert_eq!(apply(double, 4), 8);
    assert_eq!(apply(|x| x + 1, 4), 5);
}
