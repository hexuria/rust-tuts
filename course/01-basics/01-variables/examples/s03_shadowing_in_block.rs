// Lesson section 3: Shadowing vs `mut`

fn main() {
    let x = 5;
    let x = x + 1;               // new binding, initialised from the old x
    {
        let x = x * 2;           // shadows only inside this block
        println!("inner: {x}");  // inner: 12
    }
    println!("outer: {x}");      // outer: 6
}

// expect-stdout:
// inner: 12
// outer: 6
