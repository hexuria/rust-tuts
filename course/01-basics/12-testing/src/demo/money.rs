//! Sections 3, 4 and 8: a public function with a private helper, its unit
//! tests, and table-driven tests.

/// Parses a price like `"12.50"` or `"3"` into cents.
///
/// Returns `None` for anything else: a sign, more than two decimals, an empty
/// part, or a value too large for a `u64` of cents.
pub fn parse_price(s: &str) -> Option<u64> {
    let (whole, frac) = split_price(s)?;
    let whole: u64 = whole.parse().ok()?;
    let frac: u64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<u64>().ok()? * 10,
        2 => frac.parse().ok()?,
        _ => return None,
    };
    whole.checked_mul(100)?.checked_add(frac)
}

/// Splits `"12.50"` into `("12", "50")` and `"3"` into `("3", "")`.
///
/// Private: only this module and its child modules (such as `tests`) can
/// call it.
fn split_price(s: &str) -> Option<(&str, &str)> {
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) if !f.is_empty() => (w, f),
        Some(_) => return None, // "3."
        None => (s, ""),
    };
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(frac) {
        return None;
    }
    Some((whole, frac))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_price_is_private_but_testable() {
        assert_eq!(split_price("12.50"), Some(("12", "50")));
        assert_eq!(split_price("3"), Some(("3", "")));
        assert_eq!(split_price("3."), None);
        assert_eq!(split_price("+3"), None); // u64::from_str would accept "+3"
    }

    #[test]
    fn parse_price_table() {
        let cases = [
            ("12.50", Some(1250)),
            ("3", Some(300)),
            ("0.5", Some(50)),
            ("0.05", Some(5)),
            ("1.234", None),
            ("", None),
            ("-1", None),
            ("+3", None),
            ("1.2.3", None),
            ("184467440737095517", None), // * 100 overflows u64
        ];
        for (input, expected) in cases {
            assert_eq!(parse_price(input), expected, "parse_price({input:?})");
        }
    }

    mod cases {
        use super::*;

        macro_rules! price_tests {
            ($($name:ident: $input:expr => $expected:expr,)*) => {
                $(
                    #[test]
                    fn $name() {
                        assert_eq!(parse_price($input), $expected);
                    }
                )*
            };
        }

        price_tests! {
            whole_number: "3" => Some(300),
            two_decimals: "12.50" => Some(1250),
            three_decimals_rejected: "1.234" => None,
        }
    }
}
