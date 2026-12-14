// Primer: Before the exercises

fn default_codes() -> Vec<u16> {
    println!("computing the default");
    vec![503]
}

fn main() {
    let set: Option<Vec<u16>> = Some(vec![429]);
    let a = set.clone().unwrap_or(default_codes()); // computing the default
    let b = set.unwrap_or_else(default_codes); // (prints nothing)
    println!("{a:?} {b:?}"); // [429] [429]

    let attempts: Option<u32> = None;
    println!("{}", attempts.unwrap_or(3)); // 3
}

// expect-stdout:
// computing the default
// [429] [429]
// 3
