use basics_02_types::exercises::*;

// Exercise 1

#[test]
fn ex1_sum_does_not_fit_in_u8() {
    let (c, d) = mixed_sum(200, 1000);
    assert_eq!(c, 1200);
    assert!(d.is_err(), "1200 must not be truncated to {d:?}");
}

#[test]
fn ex1_sum_fits_in_u8() {
    assert_eq!(mixed_sum(200, 55), (255, Ok(255)));
    assert_eq!(mixed_sum(0, 0), (0, Ok(0)));
    assert_eq!(mixed_sum(1, 2), (3, Ok(3)));
}

#[test]
fn ex1_boundary_and_large_values() {
    let (c, d) = mixed_sum(200, 56);
    assert_eq!(c, 256);
    assert!(d.is_err());
    let (c, d) = mixed_sum(255, u32::MAX - 255);
    assert_eq!(c, u32::MAX);
    assert!(d.is_err());
}

// Exercise 2

#[test]
fn ex2_examples_from_the_lesson() {
    assert_eq!(percent(1, 4), Some(25));
    assert_eq!(percent(5, 0), None);
    assert_eq!(percent(3, 1), None);
    assert_eq!(percent(u32::MAX, 1), None);
}

#[test]
fn ex2_edges() {
    assert_eq!(percent(0, 5), Some(0));
    assert_eq!(percent(0, 0), None); // still division by zero
    assert_eq!(percent(1, 3), Some(33)); // integer division truncates
    assert_eq!(percent(2, 3), Some(66));
    assert_eq!(percent(255, 100), Some(255)); // largest value that fits
    assert_eq!(percent(256, 100), None);
    // 42_949_673 * 100 overflows u32, so this is None even though the ratio is 100%.
    assert_eq!(percent(42_949_673, 42_949_673), None);
    assert_eq!(percent(42_949_672, 42_949_672), Some(100));
}

// Exercise 3

#[test]
fn ex3_chars_version() {
    assert_eq!(digit_sum("a1b2c3 ٣"), 6);
    assert_eq!(digit_sum(""), 0);
    assert_eq!(digit_sum("no digits"), 0);
    assert_eq!(digit_sum("999"), 27);
    assert_eq!(digit_sum("١٢٣ ９ ²"), 0); // Arabic-Indic, full-width and superscript digits
    assert_eq!(digit_sum(&"9".repeat(100)), 900); // more than a u8 can hold
}

#[test]
fn ex3_bytes_version() {
    assert_eq!(digit_sum_bytes("a1b2c3 ٣"), 6);
    assert_eq!(digit_sum_bytes(""), 0);
    assert_eq!(digit_sum_bytes("no digits"), 0);
    assert_eq!(digit_sum_bytes("999"), 27);
    assert_eq!(digit_sum_bytes("١٢٣ ９ ²"), 0);
    assert_eq!(digit_sum_bytes(&"9".repeat(100)), 900);
}

#[test]
fn ex3_both_versions_agree() {
    for s in ["", "0", "x9y8", "naïve 42 🦀 7", "٣3"] {
        assert_eq!(digit_sum(s), digit_sum_bytes(s), "input {s:?}");
    }
}

// Exercise 4

#[test]
fn ex4_examples_from_the_lesson() {
    assert_eq!(median(&[3.0, f64::NAN, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
    assert_eq!(median(&[f64::NAN]), None);
}

#[test]
fn ex4_edges() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[f64::NAN, f64::NAN]), None);
    assert_eq!(median(&[7.5]), Some(7.5));
    assert_eq!(median(&[-1.0, -3.0, -2.0]), Some(-2.0));
    assert_eq!(median(&[f64::INFINITY, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&[1.0, f64::NAN, 2.0]), Some(1.5));
}

#[test]
fn ex4_does_not_modify_the_input() {
    let xs = [3.0, 1.0, 2.0];
    median(&xs);
    assert_eq!(xs, [3.0, 1.0, 2.0]);
}
