// Primer: Before the exercises
// expect-stdout:
// Ok("summing a.txt")
// Err("usage: sum <file>, got 1 args")
// Some(("port", "80"))
// Some(("a", "b = c"))
// None
// 4 3
// true
fn command(args: &[&str]) -> Result<String, String> {
    // A slice pattern: exactly two elements, the first equal to "sum".
    // `let ... else` binds `path` or runs the else block, which must diverge.
    let ["sum", path] = args else {
        return Err(format!("usage: sum <file>, got {} args", args.len()));
    };
    Ok(format!("summing {path}"))
}

fn setting(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once('=')?; // splits at the first '='
    Some((key.trim(), value.trim()))
}

fn main() {
    println!("{:?}", command(&["sum", "a.txt"])); // Ok("summing a.txt")
    println!("{:?}", command(&["sum"])); // Err("usage: sum <file>, got 1 args")
    println!("{:?}", setting(" port = 80 ")); // Some(("port", "80"))
    println!("{:?}", setting("a = b = c")); // Some(("a", "b = c"))
    println!("{:?}", setting("no equals")); // None

    // len() counts bytes; chars().count() counts characters.
    let name = "zoë";
    println!("{} {}", name.len(), name.chars().count()); // 4 3
    println!("{}", (3..=16).contains(&name.chars().count())); // true
}
