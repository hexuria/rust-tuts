// Lesson section 2: loop and while. `break value` makes the loop an expression.

fn main() {
    let mut tries = 0;
    let found = loop {
        tries += 1;
        if tries * tries > 50 {
            break tries;          // the loop expression evaluates to tries
        }
    };
    println!("found {found}");   // found 8
}

// expect-stdout:
// found 8
