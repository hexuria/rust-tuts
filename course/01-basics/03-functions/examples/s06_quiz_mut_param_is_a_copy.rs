// Lesson section 6: quiz. `mut n: i32` only makes the local copy mutable.

fn add_one(n: &mut i32) { *n += 1; }
#[allow(unused_assignments)]
fn add_one_copy(mut n: i32) { n += 1; }

fn main() {
    let mut c = 1;
    add_one(&mut c);
    add_one_copy(c);
    println!("{c}");
}

// expect-stdout:
// 2
