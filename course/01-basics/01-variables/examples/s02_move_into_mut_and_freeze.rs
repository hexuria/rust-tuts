// Lesson section 2: `mut`: opting in to change

fn main() {
    let s = String::from("hi");
    let mut t = s;            // move into a mutable binding
    t.push('!');

    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    let v = v;                // freeze: from here on v is immutable
    println!("{t} {v:?}");    // hi! [1, 2]
}

// expect-stdout:
// hi! [1, 2]
