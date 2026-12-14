// Lesson section 2: Drop order, precisely

#![allow(dead_code)]
struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Pair {
    a: N,
    b: N,
}
fn make(s: &'static str) -> N {
    N(s)
}

fn main() {
    let _x = N("x");
    let _ = N("underscore");
    let p = Pair { a: N("p.a"), b: N("p.b") };
    let t = (N("t.0"), N("t.1"));
    let arr = [N("arr0"), N("arr1")];
    let len = make("temp").0.len();
    println!("len {len}");
    let q = Pair { a: N("q.a"), b: N("q.b") };
    let moved = q.a;
    drop(moved);
    println!("end of main");
    let _ = (&p, &t, &arr);
}

// expect-stdout:
// drop underscore
// drop temp
// len 4
// drop q.a
// end of main
// drop q.b
// drop arr0
// drop arr1
// drop t.0
// drop t.1
// drop p.a
// drop p.b
// drop x
