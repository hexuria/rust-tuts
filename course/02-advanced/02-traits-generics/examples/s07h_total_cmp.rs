// Lesson section 7: Operator and conversion traits

fn main() {
    let mut v = vec![2.5, 1.0, -0.0, 3.0];
    v.sort_by(f64::total_cmp);
    println!("{:?}", v); // [-0.0, 1.0, 2.5, 3.0]
}

// expect-stdout:
// [-0.0, 1.0, 2.5, 3.0]
