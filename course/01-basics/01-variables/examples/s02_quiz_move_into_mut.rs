// Lesson section 2: `mut`: opting in to change (quiz)

fn main() {
    let s = String::from("hi");
    let mut t = s;
    t.push('!');
    println!("{t}");
}

// expect-stdout:
// hi!
