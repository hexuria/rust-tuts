// Lesson section 6: let-else (Rust 1.65+)

fn parse_kv(line: &str) -> Option<(&str, i32)> {
    let Some((k, v)) = line.split_once('=') else {
        return None;
    };
    let Ok(n) = v.trim().parse::<i32>() else {
        return None;
    };
    Some((k.trim(), n))             // k, v, n are all in scope here
}
// parse_kv("a = 5") == Some(("a", 5)); parse_kv("nope") == None; parse_kv("b=x") == None

fn main() {
    println!("{:?} {:?} {:?}", parse_kv("a = 5"), parse_kv("nope"), parse_kv("b=x"));
}

// expect-stdout:
// Some(("a", 5)) None None
