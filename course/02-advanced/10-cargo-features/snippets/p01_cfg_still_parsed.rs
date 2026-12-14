// Primer: Mental model
// expect-error

#[cfg(any())] // always false: the function is removed
fn never_compiled() {
    let = 5; // but it must still parse
}

fn main() {
    println!("unreachable");
}
