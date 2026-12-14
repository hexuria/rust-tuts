use basics_06_borrowing::exercises::*;

// Exercise 1
#[test]
fn ex1_readme_case() {
    assert_eq!(first_then_push(vec![10, 20], 30), (10, vec![10, 20, 30]));
}

#[test]
fn ex1_single_element() {
    assert_eq!(first_then_push(vec![7], -1), (7, vec![7, -1]));
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn ex1_empty_panics() {
    let _ = first_then_push(Vec::new(), 1);
}

// Exercise 2
#[test]
fn ex2_readme_cases() {
    assert_eq!(largest(&[3, 9, 2]), Some(&9));
    assert_eq!(largest(&[]), None);
}

#[test]
fn ex2_negatives_and_single() {
    assert_eq!(largest(&[-5, -2, -9]), Some(&-2));
    assert_eq!(largest(&[42]), Some(&42));
}

#[test]
fn ex2_points_into_the_slice() {
    let v = vec![1, 8, 3];
    let r = largest(&v).unwrap();
    assert!(std::ptr::eq(r, &v[1]));
}

#[test]
fn ex2_first_of_equal_maxima() {
    let v = [4, 9, 1, 9];
    let r = largest(&v).unwrap();
    assert!(std::ptr::eq(r, &v[1]), "expected a reference to index 1");
}

// Exercise 3
#[test]
fn ex3_readme_case() {
    let mut v = vec![1, 2, 3, 4];
    dup_evens(&mut v);
    assert_eq!(v, [1, 2, 3, 4, 2, 4]);
}

#[test]
fn ex3_empty_and_all_odd() {
    let mut empty: Vec<i32> = Vec::new();
    dup_evens(&mut empty);
    assert!(empty.is_empty());
    let mut odd = vec![1, 3, 5];
    dup_evens(&mut odd);
    assert_eq!(odd, [1, 3, 5]);
}

#[test]
fn ex3_appended_items_are_not_rescanned() {
    let mut v = vec![2];
    dup_evens(&mut v);
    assert_eq!(v, [2, 2]);
}

#[test]
fn ex3_negative_and_zero_are_even() {
    let mut v = vec![-2, 0, 7];
    dup_evens(&mut v);
    assert_eq!(v, [-2, 0, 7, -2, 0]);
}

// Exercise 4
#[test]
fn ex4_readme_cases() {
    assert_eq!(
        split_first_word("hello brave new world"),
        ("hello", "brave new world")
    );
    assert_eq!(split_first_word("hello"), ("hello", ""));
}

#[test]
fn ex4_edges() {
    assert_eq!(split_first_word(""), ("", ""));
    assert_eq!(split_first_word(" lead"), ("", "lead"));
    assert_eq!(split_first_word("a  b"), ("a", " b"));
    assert_eq!(split_first_word("trail "), ("trail", ""));
}

#[test]
fn ex4_multibyte() {
    assert_eq!(split_first_word("héllo wörld"), ("héllo", "wörld"));
}

#[test]
fn ex4_results_borrow_from_input() {
    let s = String::from("ab cd");
    let (a, b) = split_first_word(&s);
    assert!(std::ptr::eq(a.as_ptr(), s.as_ptr()));
    assert!(std::ptr::eq(b.as_ptr(), s[3..].as_ptr()));
}
