// Lesson section 1: Generics and monomorphization
// expect-error: E0283

fn main() {
    let v = (1..4).map(|x| x * 2).collect();
    println!("{:?}", v);
}
