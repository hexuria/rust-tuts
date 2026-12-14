// Lesson section 4: References to static mut are denied (quiz)
// expect-error

static mut LOG: Vec<&str> = Vec::new();

fn main() {
    unsafe {
        LOG.push("start");
        println!("{}", LOG.len());
    }
}
