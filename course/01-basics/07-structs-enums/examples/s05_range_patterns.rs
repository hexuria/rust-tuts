// Lesson section 5: exhaustive integer ranges, and exclusive range patterns

fn half(b: u8) -> &'static str {
    match b {
        0..=127 => "low",
        128..=255 => "high",   // together the two ranges cover every u8: no `_` needed
    }
}

fn bucket(n: u32) -> &'static str {
    match n {
        0..10 => "single digit",   // exclusive range pattern: 0 to 9
        10..100 => "two digits",
        _ => "more",
    }
}

fn main() {
    println!("{} {}", half(5), half(200));
    println!("{} {} {}", bucket(9), bucket(10), bucket(100));
}

// expect-stdout:
// low high
// single digit two digits more
