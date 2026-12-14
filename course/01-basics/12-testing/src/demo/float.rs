//! Section 9: comparing floating point numbers.

/// True if `a` and `b` differ by at most `tol`, or by at most `tol` times the
/// larger of their magnitudes.
///
/// The absolute test handles values near zero, the relative test handles
/// large values. NaN is never close to anything, and an infinity is close
/// only to itself.
///
/// ```
/// use basics_12_testing::demo::float::approx_eq;
///
/// assert!(approx_eq(0.1 + 0.2, 0.3, 1e-9));
/// assert!(!approx_eq(1.0, 1.1, 1e-9));
/// assert!(!approx_eq(f64::NAN, f64::NAN, 1.0));
/// ```
pub fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
    if a == b {
        return true; // equal values, including the same infinity
    }
    if !a.is_finite() || !b.is_finite() {
        return false; // NaN, or an infinity against anything else
    }
    let diff = (a - b).abs();
    diff <= tol || diff <= tol * a.abs().max(b.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_one_plus_point_two() {
        let sum: f64 = 0.1 + 0.2;
        assert_ne!(sum, 0.3); // exact comparison: not equal
        assert!((sum - 0.3).abs() < 1e-9); // absolute tolerance
        assert!(approx_eq(sum, 0.3, 1e-9));
    }

    #[test]
    fn large_values_need_a_relative_tolerance() {
        let a: f64 = 1e20;
        let b = a + 1e5;
        assert!((a - b).abs() > 1e-9); // fails an absolute 1e-9 test
        assert!(approx_eq(a, b, 1e-9)); // passes the relative one
    }

    #[test]
    fn nan_is_not_equal_to_itself() {
        let x = f64::NAN;
        let y = (-1.0_f64).sqrt(); // also NaN
        assert!(x != y);
        assert!(x.is_nan() && y.is_nan());
        assert!(!approx_eq(x, y, 1.0));
    }

    #[test]
    fn infinities() {
        assert!(approx_eq(f64::INFINITY, f64::INFINITY, 1e-9));
        assert!(!approx_eq(f64::INFINITY, f64::MAX, 1e-9));
    }
}
