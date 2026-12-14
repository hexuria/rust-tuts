// Primer: Before the exercises
// expect-error: E0515

fn lowered_key(line: &str) -> &str {
    let lower = line.trim().to_lowercase(); // a new String, owned by this function
    &lower // error[E0515]: cannot return reference to local variable `lower`
}

fn main() {
    println!("{}", lowered_key(" Host "));
}
