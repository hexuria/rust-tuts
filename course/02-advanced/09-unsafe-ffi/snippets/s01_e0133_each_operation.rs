// Lesson section 1: Two directions of the keyword (E0133 for each unsafe operation without a block)
// expect-error: E0133
// rustc reports four E0133 errors here: the unsafe fn call, the raw pointer
// dereference, the mutable static and the union field.

static mut COUNTER: u32 = 0;

union IntOrFloat {
    i: u32,
    f: f32,
}

unsafe fn danger() -> i32 {
    7
}

fn main() {
    let x = 1;
    let p = &raw const x;
    let a = danger();
    let b = *p;
    let c = COUNTER;
    let u = IntOrFloat { f: 1.0 };
    let d = u.i;
    println!("{a} {b} {c} {d}");
}
