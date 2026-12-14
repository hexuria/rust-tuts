// Lesson section 1: Box: an owning pointer with one special power

fn main() {
    let pair = Box::new((String::from("left"), String::from("right")));
    let l = pair.0; // partial move out of the Box, like out of a local tuple
    let r = pair.1;
    println!("{l} {r}");
}

// expect-stdout:
// left right
