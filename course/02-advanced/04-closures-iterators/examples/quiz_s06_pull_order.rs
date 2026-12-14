// Lesson section 6: The Iterator trait and laziness

fn main() {
    let out: Vec<i32> = [1, 2, 3]
        .into_iter()
        .map(|x| { println!("map {x}"); x * 10 })
        .filter(|x| { println!("filter {x}"); *x != 20 })
        .collect();
    assert_eq!(out, [10, 30]);
}

// expect-stdout:
// map 1
// filter 10
// map 2
// filter 20
// map 3
// filter 30
