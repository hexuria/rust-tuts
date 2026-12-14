// Primer: Common misconceptions
// expect-error: E0308

fn main() {
    let s = String::from("go");
    match s {
        "go" => println!("going"), // error[E0308]: mismatched types
        _ => println!("staying"),
    }
}
