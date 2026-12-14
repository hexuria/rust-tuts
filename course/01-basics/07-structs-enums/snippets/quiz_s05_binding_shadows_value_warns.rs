// Lesson section 5 quiz: the same program, checked for its warnings
// (rustc also warns "unused variable: `expected`" for the outer binding)
// expect-warning: unreachable pattern

fn main() {
    let expected = 3;
    let n = 7;
    match n {
        expected => println!("matched {expected}"),
        _ => println!("other"),
    }
}
