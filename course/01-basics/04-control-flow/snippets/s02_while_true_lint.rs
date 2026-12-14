// expect-warning: denote infinite loops with `loop { ... }`
// Lesson section 2: the `while_true` lint.

fn main() {
    let mut i = 0;
    while true {
        i += 1;
        if i > 2 { break; }
    }
    println!("{i}");
}
