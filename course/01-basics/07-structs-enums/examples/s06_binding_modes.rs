// Lesson section 6: binding modes, move, ref, ref mut and match ergonomics

fn main() {
    let name: Option<String> = Some(String::from("Ferris"));

    // 1. Match on a reference. A non-reference pattern meeting a &T switches the
    //    default binding mode to `ref`, so s: &String. (RFC 2005, "match ergonomics")
    match &name {
        Some(s) => println!("{s} ({})", s.len()),
        None => {}
    }

    // 2. Say `ref` explicitly while matching the owned value.
    match name {
        Some(ref s) => println!("{s}"),
        None => {}
    }
    println!("{:?}", name);    // still owned: Some("Ferris")

    let mut maybe = Some(5);
    if let Some(n) = &mut maybe { *n += 1; }                 // n: &mut i32
    match maybe { Some(ref mut n) => *n *= 10, None => {} } // same, explicit
    println!("{maybe:?}");    // Some(60)

    // The reverse: a & pattern dereferences, copying out of a reference.
    let v = vec![1, 2, 3];
    if let Some(&first) = v.first() { println!("{}", first + 1); } // first: i32, not &i32
}

// expect-stdout:
// Ferris (6)
// Ferris
// Some("Ferris")
// Some(60)
// 2
