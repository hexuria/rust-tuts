// Lesson section 6: in the 2024 edition, `ref` is rejected where the default binding mode is already `ref`
// (an error without a code: "cannot explicitly borrow within an implicitly-borrowing pattern")
// expect-error

fn main() {
    let name: Option<String> = Some(String::from("Ferris"));
    match &name {
        Some(ref s) => println!("{s}"),
        None => {}
    }
}
