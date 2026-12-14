// Lesson section 2: borrowing instead of moving, as_ref and as_deref

fn main() {
    let name: Option<String> = Some(String::from("Ferris"));
    let len = name.as_ref().map(|s| s.len());   // Some(6), name still usable
    let r: Option<&str> = name.as_deref();      // Some("Ferris")
    println!("{len:?} {name:?} {r:?}");        // Some(6) Some("Ferris") Some("Ferris")

    // Handy for matching on string contents:
    match name.as_deref() {
        Some("Ferris") => println!("the crab"),
        Some(other) => println!("{other}"),
        None => {}
    }
}

// expect-stdout:
// Some(6) Some("Ferris") Some("Ferris")
// the crab
