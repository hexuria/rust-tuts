// Primer: Before the exercises
fn names(lines: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {                       // line: &&str
        out.push(line.trim().to_string());    // method calls see through the extra &
    }
    out
}

fn main() {
    println!("{:?}", names(&[" ana ", "bo"]));    // ["ana", "bo"]

    let pairs = [("ana", 90), ("cy", 75)];
    let owned: Vec<(String, u32)> = pairs.iter().map(|&(n, s)| (n.to_string(), s)).collect();
    println!("{owned:?}");                        // [("ana", 90), ("cy", 75)]
}

// expect-stdout:
// ["ana", "bo"]
// [("ana", 90), ("cy", 75)]
