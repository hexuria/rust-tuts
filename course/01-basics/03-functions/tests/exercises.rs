use basics_03_functions::exercises::*;

#[test]
fn ex1_max3() {
    assert_eq!(max3(3, 9, 4), 9);
    assert_eq!(max3(9, 3, 4), 9);
    assert_eq!(max3(3, 4, 9), 9);
    assert_eq!(max3(-5, -2, -9), -2);
    assert_eq!(max3(7, 7, 7), 7);
    assert_eq!(max3(i32::MIN, i32::MAX, 0), i32::MAX);
}

#[test]
fn ex2_parse_pair_valid() {
    assert_eq!(parse_pair("3, 4"), Some((3, 4)));
    assert_eq!(parse_pair("3,4"), Some((3, 4)));
    assert_eq!(parse_pair("  -1 ,  20 "), Some((-1, 20)));
}

#[test]
fn ex2_parse_pair_malformed() {
    assert_eq!(parse_pair("3;4"), None);
    assert_eq!(parse_pair("x,1"), None);
    assert_eq!(parse_pair("1,x"), None);
    assert_eq!(parse_pair(""), None);
    assert_eq!(parse_pair(","), None);
    assert_eq!(parse_pair("1,2,3"), None);
    assert_eq!(parse_pair("99999999999,1"), None); // overflows i32
}

#[test]
fn ex2_parse_pair_q_matches_let_else_version() {
    for s in [
        "3, 4",
        "3,4",
        " -1 , 20 ",
        "3;4",
        "x,1",
        "1,x",
        "",
        ",",
        "1,2,3",
    ] {
        assert_eq!(parse_pair_q(s), parse_pair(s), "input {s:?}");
    }
    assert_eq!(parse_pair_q("3, 4"), Some((3, 4)));
}

#[test]
fn ex3_counter_counts_up() {
    let mut next = make_counter();
    assert_eq!(next(), 1);
    assert_eq!(next(), 2);
    assert_eq!(next(), 3);
}

#[test]
fn ex3_counters_are_independent() {
    let mut a = make_counter();
    let mut b = make_counter();
    assert_eq!(a(), 1);
    assert_eq!(a(), 2);
    assert_eq!(b(), 1);
    assert_eq!(a(), 3);
    assert_eq!(b(), 2);
}

fn sq(x: i32) -> i32 {
    x * x
}

#[test]
fn ex4_compose_closures() {
    let offset = 10;
    let h = compose(|x| x * 2, move |x| x + offset); // capturing closure
    assert_eq!(h(5), 20);
    assert_eq!(h(0), 10);
}

#[test]
fn ex4_compose_fn_items_and_order() {
    assert_eq!(compose(sq, sq)(3), 81);
    // g(f(x)), not f(g(x)):
    assert_eq!(compose(|x| x + 1, sq)(2), 9);
    assert_eq!(compose(sq, |x| x + 1)(2), 5);
    let p: fn(i32) -> i32 = sq;
    assert_eq!(compose(p, |x| -x)(4), -16);
}
