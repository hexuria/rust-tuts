//! Section 2: expecting panics, tests that return `Result`, and ignored tests.

/// Returns `part` as a whole-number percentage of `whole`, rounded down.
///
/// # Panics
///
/// Panics if `whole` is zero.
pub fn percent(part: u32, whole: u32) -> u32 {
    if whole == 0 {
        panic!("whole must not be zero (part was {part})");
    }
    part * 100 / whole
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::num::ParseIntError;

    #[test]
    #[should_panic]
    fn zero_whole_panics() {
        percent(1, 0);
    }

    #[test]
    #[should_panic(expected = "whole must not be zero")]
    fn zero_whole_panics_with_message() {
        percent(1, 0);
    }

    #[test]
    #[should_panic(expected = "zero")]
    fn expected_is_a_substring() {
        percent(7, 0);
    }

    #[test]
    fn parses_then_computes() -> Result<(), ParseIntError> {
        let part: u32 = "21".parse()?;
        let whole: u32 = "84".parse()?;
        assert_eq!(percent(part, whole), 25);
        Ok(())
    }

    #[test]
    fn any_error_type() -> Result<(), Box<dyn Error>> {
        let whole: u32 = "200".parse()?;
        let text = std::str::from_utf8(b"50")?;
        assert_eq!(percent(text.parse()?, whole), 25);
        Ok(())
    }

    #[test]
    fn bad_input_is_an_err() {
        let r: Result<u32, _> = "abc".parse::<u32>();
        assert!(r.is_err());
        let e = r.unwrap_err();
        assert_eq!(e.to_string(), "invalid digit found in string");
    }

    #[test]
    #[ignore = "slow: adds up ten million numbers"]
    fn big_sum_does_not_overflow_u64() {
        let total: u64 = (1..=10_000_000u64).sum();
        assert_eq!(total, 50_000_005_000_000);
    }
}
