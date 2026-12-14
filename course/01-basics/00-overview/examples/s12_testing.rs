// Overview section 12: Testing and documentation

/// Returns the larger of two numbers.
fn max2(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_larger() {
        assert_eq!(max2(3, 7), 7);
        assert_eq!(max2(-1, -5), -1, "works for negatives too");
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn overflow_panics_in_debug() {
        let _ = max2(i32::MAX, 0) + 1;
    }
}

fn main() {
    println!("{}", max2(3, 7)); // 7
}

// expect-stdout:
// 7
