// Primer: Before the exercises
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("crab");
    println!("{}", shout(&owned));   // CRAB: &String coerces to &str
    println!("{}", shout("lit"));    // LIT
    println!("{owned}");             // crab: owned was only borrowed
}

// expect-stdout:
// CRAB
// LIT
// crab
