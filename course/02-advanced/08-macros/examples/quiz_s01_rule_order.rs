// Lesson section 1: How macro_rules matching works

macro_rules! which {
    ($e:expr) => { "expr" };
    ($i:ident) => { "ident" };
}
macro_rules! which_rev {
    ($i:ident) => { "ident" };
    ($e:expr) => { "expr" };
}
fn main() {
    let x = 1;
    let _ = x;
    println!("{} {}", which!(x), which_rev!(x));
}

// expect-stdout:
// expr ident
