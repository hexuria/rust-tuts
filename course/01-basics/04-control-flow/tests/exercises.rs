use basics_04_control_flow::exercises::*;

#[test]
fn ex1_sign() {
    assert_eq!(sign(42), 1);
    assert_eq!(sign(-7), -1);
    assert_eq!(sign(0), 0);
    assert_eq!(sign(i32::MAX), 1);
    assert_eq!(sign(i32::MIN), -1);
}

#[test]
fn ex1_sign_match_agrees_with_sign() {
    for n in [-100, -1, 0, 1, 100, i32::MIN, i32::MAX] {
        assert_eq!(sign_match(n), sign(n), "n = {n}");
    }
    assert_eq!(sign_match(5), 1);
    assert_eq!(sign_match(-5), -1);
    assert_eq!(sign_match(0), 0);
}

fn owned(v: &[(&str, u32)]) -> Vec<(String, u32)> {
    v.iter().map(|&(n, s)| (n.to_string(), s)).collect()
}

#[test]
fn ex2_parse_scores_example() {
    assert_eq!(
        parse_scores(&["ana: 90", "garbage", "bo:x", "cy :75"]),
        owned(&[("ana", 90), ("cy", 75)])
    );
}

#[test]
fn ex2_parse_scores_edge_cases() {
    assert_eq!(parse_scores(&[]), owned(&[]));
    assert_eq!(parse_scores(&["", ":", "x:", ":5"]), owned(&[("", 5)]));
    assert_eq!(parse_scores(&["neg: -1"]), owned(&[])); // u32 cannot be negative
    assert_eq!(parse_scores(&["  dee  :  0  "]), owned(&[("dee", 0)]));
    // split_once splits at the first colon only:
    assert_eq!(parse_scores(&["a:1:2"]), owned(&[]));
}

#[test]
fn ex3_two_sum() {
    assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
    assert_eq!(two_sum(&[2, 7, 11, 15], 26), Some((2, 3)));
    assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    assert_eq!(two_sum(&[1, 2, 3], 100), None);
    assert_eq!(two_sum(&[], 0), None);
    assert_eq!(two_sum(&[5], 10), None); // an element cannot pair with itself
}

#[test]
fn ex3_two_sum_returns_first_pair_in_loop_order() {
    // (0, 3) and (1, 2) both sum to 5; the outer loop reaches i = 0 first.
    assert_eq!(two_sum(&[1, 2, 3, 4], 5), Some((0, 3)));
}

#[test]
fn ex4_balanced_true() {
    assert!(balanced("(a[b]{c})"));
    assert!(balanced(""));
    assert!(balanced("no brackets at all"));
    assert!(balanced("{[()()]}"));
}

#[test]
fn ex4_balanced_false() {
    assert!(!balanced("(]"));
    assert!(!balanced("(("));
    assert!(!balanced(")("));
    assert!(!balanced("([)]"));
    assert!(!balanced("}"));
}
