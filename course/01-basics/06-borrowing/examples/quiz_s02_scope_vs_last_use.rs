// Lesson section 2 quiz: scope doesn't matter, last use does

fn main() {
    let mut s = String::from("hi");
    let r = &s;
    println!("{r}");
    let m = &mut s;
    m.push('!');
    println!("{s}");
}

// expect-stdout:
// hi
// hi!
