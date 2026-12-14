// Lesson section 5: Returning and storing closures

fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let k = 10;
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(move |x| x + k),
        Box::new(|x| x * x),
        Box::new(add_one),
    ];
    let results: Vec<i32> = ops.iter().map(|f| f(3)).collect();
    assert_eq!(results, [13, 9, 4]);
}
