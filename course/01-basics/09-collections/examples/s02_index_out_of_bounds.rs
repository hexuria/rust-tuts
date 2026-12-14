// Lesson section 2: indexing past the end panics
// Panics with: index out of bounds: the len is 3 but the index is 10
// expect: panic

fn main() {
    let v = vec![10, 20, 30];
    let x = v[10];
    println!("{x}");
}
