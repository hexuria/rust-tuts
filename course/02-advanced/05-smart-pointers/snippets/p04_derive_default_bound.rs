// Primer: Before the exercises
// expect-error: E0277
#[derive(Default)] // generates impl<T: Default> Default for Bag<T>
struct Bag<T> {
    items: Vec<T>,
}

struct Token; // no Default

fn main() {
    let b: Bag<Token> = Bag::default();
    println!("{}", b.items.len());
}
