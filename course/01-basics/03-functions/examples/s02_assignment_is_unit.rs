// Lesson section 2: Statements vs expressions
// Assignment is an expression whose value is (). rustc also warns about the
// parentheses (`unused_parens`: "unnecessary parentheses around assigned value").

fn main() {
    let mut y = 0;
    let z = (y = 5);          // assignment IS an expression...
    println!("{:?} {y}", z);  // () 5   ...but its value is ()
}

// expect-stdout:
// () 5
