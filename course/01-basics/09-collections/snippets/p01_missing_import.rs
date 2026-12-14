// Primer: Before the exercises
// expect-error: E0433

fn main() {
    let mut seen = HashSet::new(); // error[E0433]: cannot find type `HashSet` in this scope
    seen.insert(1);
    println!("{}", seen.len());
}
