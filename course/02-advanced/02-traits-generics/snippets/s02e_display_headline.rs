// Lesson section 2: Trait bounds and where clauses
// expect-error: E0277
// The same mistake with `Display`: a friendlier headline from `on_unimplemented`.

fn main() {
    println!("{}", vec![1, 2]);
}
