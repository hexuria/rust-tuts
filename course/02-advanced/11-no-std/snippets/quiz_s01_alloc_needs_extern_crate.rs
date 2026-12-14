// Lesson section 1 quiz: alloc is not in the extern prelude, even with std
// expect-error: E0433

fn total(v: &alloc::vec::Vec<i32>) -> i32 {
    v.iter().sum()
}

fn main() {
    println!("{}", total(&vec![1, 2, 3]));
}
