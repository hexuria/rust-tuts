// Lesson section 6: Display has no built-in derive
// expect-error

#[derive(Debug, Display)]          // error: cannot find derive macro `Display` in this scope
struct Money {
    cents: i64,
}

fn main() {
    println!("{:?}", Money { cents: 5 });
}
