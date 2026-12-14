// Primer: Before the exercises
// expect-stdout:
// true
// true

fn main() {
    let got: Option<String> = Some("IV".to_string());
    // Option<String> and Option<&str> are different types, so this does not compile:
    // assert_eq!(got, Some("IV"));
    // as_deref borrows the String inside as a &str, without moving or cloning:
    println!("{}", got.as_deref() == Some("IV")); // true
    println!("{}", got.is_some()); // true: `got` is still usable
}
