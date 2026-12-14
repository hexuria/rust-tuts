// Lesson section 9: collect needs to know what to build
// expect-error: E0282

fn main() {
    let doubled = [1, 2, 3].iter().map(|x| x * 2).collect();
    println!("{}", doubled.len());
}
