// Lesson section 4: converting between Option and Result before using ?

fn first_even(v: &[i32]) -> Result<i32, String> {
    let x = v.iter().find(|n| *n % 2 == 0)
        .ok_or_else(|| "no even number".to_string())?;
    Ok(*x)
}

fn parse_opt(s: &str) -> Option<i32> {
    let n: i32 = s.parse().ok()?;     // drop the error, then ?
    Some(n)
}

fn main() {
    println!("{:?} {:?}", first_even(&[1, 4, 6]), first_even(&[1, 3]));
    println!("{:?} {:?}", parse_opt("12"), parse_opt("twelve"));
}

// expect-stdout:
// Ok(4) Err("no even number")
// Some(12) None
