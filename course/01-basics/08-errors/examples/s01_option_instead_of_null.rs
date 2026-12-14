// Lesson section 1: Why Rust has no null and no exceptions

fn find_user(id: u32) -> Option<&'static str> {
    match id { 1 => Some("ada"), 2 => Some("grace"), _ => None }
}

fn main() {
    match find_user(9) {
        Some(name) => println!("hello {name}"),
        None => println!("no such user"),   // forced to handle it
    }
    let r: Result<i32, _> = "42".parse::<i32>();
    // "42".parse::<i32>();   // warning: unused `Result` that must be used
    println!("{r:?}");                      // Ok(42)
}

// expect-stdout:
// no such user
// Ok(42)
