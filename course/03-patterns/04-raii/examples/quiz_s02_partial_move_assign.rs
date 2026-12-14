// Lesson section 2: Drop order, precisely

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("{}", self.0); } }
struct Pair {
    x: N,
    y: N,
}

fn main() {
    let mut p = Pair { x: N("x1"), y: N("y1") };
    let taken = p.x;
    p.x = N("x2");
    p.y = N("y2");
    drop(taken);
    println!("end");
}

// expect-stdout:
// y1
// x1
// end
// x2
// y2
