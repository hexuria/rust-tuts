// Lesson section 2: Drop order, precisely

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("{}", self.0); } }

fn main() {
    let a = N("a");
    let _ = a;
    println!("after let _");
    let b = N("b");
    let _c = b;
    println!("end");
}

// expect-stdout:
// after let _
// end
// b
// a
