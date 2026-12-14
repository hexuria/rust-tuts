// Lesson section 7: Trait object lifetimes and impl Trait capture

fn evens(v: &[i32]) -> impl Iterator<Item = i32> {
    v.iter().copied().filter(|x| x % 2 == 0)
}

fn main() {
    let v = vec![1, 2, 3, 4];
    let e: Vec<i32> = evens(&v).collect();
    println!("{e:?}");
}

// expect-stdout:
// [2, 4]
