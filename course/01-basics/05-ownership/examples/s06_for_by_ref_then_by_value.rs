// Lesson section 6: `for x in &v` borrows, `for x in v` consumes

fn consume(s: String) { println!("{s}"); }

fn main() {
    let v = vec![String::from("a"), String::from("b")];
    for x in &v { println!("{x}"); }   // borrows; v still usable
    for x in v { consume(x); }         // each element moved out; v consumed
    // v.len()  // error[E0382]: borrow of moved value: `v`
}

// expect-stdout:
// a
// b
// a
// b
