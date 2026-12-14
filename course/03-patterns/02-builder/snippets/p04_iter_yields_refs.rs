// Primer: Before the exercises
// expect-error: E0271

fn codes(list: impl IntoIterator<Item = u16>) -> Vec<u16> {
    list.into_iter().collect()
}

fn main() {
    let borrowed = [429, 503];
    println!("{:?}", codes(borrowed.iter()));
}
