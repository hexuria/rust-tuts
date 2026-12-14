// Primer: Before the exercises

fn main() {
    let text = "1\n\n x \n";
    for (i, line) in text.lines().enumerate() {
        println!("line {}: {:?}", i + 1, line.trim()); // line 1: "1", line 2: "", line 3: "x"
    }
}

// expect-stdout:
// line 1: "1"
// line 2: ""
// line 3: "x"
