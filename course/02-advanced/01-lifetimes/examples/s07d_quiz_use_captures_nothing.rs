// Lesson section 7: Trait object lifetimes and impl Trait capture (quiz)

fn indices(v: &[i32]) -> impl Iterator<Item = usize> + use<> {
    0..v.len()
}

fn main() {
    let mut v = vec![1, 2, 3];
    let it = indices(&v);
    v.push(4);
    let got: Vec<usize> = it.collect();
    println!("{got:?} {v:?}");
}

// expect-stdout:
// [0, 1, 2] [1, 2, 3, 4]
