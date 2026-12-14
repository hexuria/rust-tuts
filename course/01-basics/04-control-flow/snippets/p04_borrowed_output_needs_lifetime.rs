// Primer: Before the exercises
// expect-error: E0106
fn names(lines: &[&str]) -> Vec<&str> {      // error[E0106]: missing lifetime specifier
    let mut out = Vec::new();
    for line in lines {
        out.push(line.trim());
    }
    out
}

fn main() {
    println!("{:?}", names(&[" ana ", "bo"]));
}
