// Lesson section 1 quiz: capacity is not length
// Panics with: index out of bounds: the len is 0 but the index is 0
// expect: panic

fn main() {
    let v: Vec<i32> = Vec::with_capacity(5);
    let x = v[0];
    println!("{x}");
}
