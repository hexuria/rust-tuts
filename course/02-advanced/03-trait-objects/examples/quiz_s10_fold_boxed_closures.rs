// Lesson section 10: Recap cheat sheet

fn main() {
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x| x + 1), Box::new(|x| x * 2)];
    let r = ops.iter().fold(5, |acc, f| f(acc));
    println!("{r}");
}

// expect-stdout:
// 12
