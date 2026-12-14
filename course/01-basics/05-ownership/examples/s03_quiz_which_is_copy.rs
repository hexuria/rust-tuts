// Lesson section 3: quiz. `(u8, &str, [f64; 3])` is Copy: this compiles only if it is.

fn assert_copy<T: Copy>(_: &T) {}

fn main() {
    let t: (u8, &str, [f64; 3]) = (1, "hi", [0.0; 3]);
    assert_copy(&t);
    let u = t;          // a copy: t is still usable
    println!("{:?} {:?}", t.1, u.1);
}

// expect-stdout:
// "hi" "hi"
