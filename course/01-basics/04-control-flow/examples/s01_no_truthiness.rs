// Lesson section 1: No truthiness. Conditions must be `bool`.

fn main() {
    let n = 3;
    if n != 0 { println!("n is non-zero"); }

    let v: Vec<i32> = Vec::new();
    if !v.is_empty() { println!("v has items"); }
    let opt: Option<i32> = None;
    if opt.is_some() { println!("opt is Some"); }    // or better: if let Some(x) = opt (section 6)
}

// expect-stdout:
// n is non-zero
