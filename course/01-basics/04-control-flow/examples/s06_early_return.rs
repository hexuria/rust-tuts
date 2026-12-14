// Lesson section 6: Early return

fn first_even(xs: &[i32]) -> Option<i32> {
    for &x in xs {
        if x % 2 == 0 { return Some(x); }   // early exit from inside the loop
    }
    None                                   // tail expression: the normal result
}

fn main() {
    println!("{:?} {:?}", first_even(&[1, 4, 6]), first_even(&[1, 3]));

    // continue and break are diverging too, so they work in match arms:
    let mut sum = 0;
    for s in ["1", "x", "3"] {
        let n: i32 = match s.parse() { Ok(n) => n, Err(_) => continue };
        sum += n;
    }                                          // sum == 4
    println!("{sum}");
}

// expect-stdout:
// Some(4) None
// 4
