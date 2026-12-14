// Primer: Before the exercises

// The returned slice borrows from `line`; `'_` says so in the signature.
#[derive(Debug)]
struct Key<'a>(&'a str);

fn key(line: &str) -> Option<Key<'_>> {
    let (k, _rest) = line.split_once('=')?; // `?` on Option: return None early
    Some(Key(k))
}

fn main() {
    let line = "rustc-env=A=b=c";
    println!("{:?}", line.split_once('=')); // Some(("rustc-env", "A=b=c"))
    println!("{:?}", line.split('=').count()); // 4
    println!("{:?}", key(line)); // Some(Key("rustc-env"))
    println!("{:?}", key("no equals sign").map(|k| k.0)); // None

    // Try the longer prefix first: "//" also matches the start of "///".
    let doc = "/// docs";
    let wrong = doc.strip_prefix("//");
    let right = doc.strip_prefix("///").or_else(|| doc.strip_prefix("//"));
    println!("{wrong:?} {right:?}"); // Some("/ docs") Some(" docs")
}

// expect-stdout:
// Some(("rustc-env", "A=b=c"))
// 4
// Some(Key("rustc-env"))
// None
// Some("/ docs") Some(" docs")
