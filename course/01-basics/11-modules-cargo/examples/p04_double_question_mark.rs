// Primer: Before the exercises
// expect-stdout:
// Some((1, 2, 3))
// None
// None

fn parse3(s: &str) -> Option<(u64, u64, u64)> {
    // Each item is an Option<u64>: None when the part is not a number.
    let mut it = s.split('.').map(|p| p.parse::<u64>().ok());
    // it.next() is an Option<Option<u64>>. The first ? handles "no more parts",
    // the second handles "this part is not a number".
    let v = (it.next()??, it.next()??, it.next()??);
    if it.next().is_some() {
        return None; // a fourth part
    }
    Some(v)
}

fn main() {
    println!("{:?}", parse3("1.2.3")); // Some((1, 2, 3))
    println!("{:?}", parse3("1.x.3")); // None
    println!("{:?}", parse3("1.2")); // None
}
