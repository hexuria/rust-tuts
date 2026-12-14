// Lesson section 8: E0505 fixed by ending the borrow before the move

fn main() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");    // last use of r: borrow ends here
    let t = s;          // fine now
    println!("{t}");
}

// expect-stdout:
// hi
// hi
