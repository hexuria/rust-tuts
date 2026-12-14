// Lesson section 5: `if let` on a reference does not move the payload

fn main() {
    let opt = Some(String::from("o"));
    if let Some(s) = &opt { println!("{s}"); }   // match on a reference: s is &String
    println!("{:?}", opt);                      // still usable
    // With `if let Some(s) = opt`, the line above would be
    // error[E0382]: borrow of partially moved value: `opt`
}

// expect-stdout:
// o
// Some("o")
