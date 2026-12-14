// Lesson section 7: Trait object lifetimes and impl Trait capture (quiz)
// expect-error: E0502

fn indices(v: &[i32]) -> impl Iterator<Item = usize> {
    0..v.len()
}

fn main() {
    let mut v = vec![1, 2, 3];
    let it = indices(&v);
    v.push(4);
    for i in it {
        println!("{i}");
    }
}
