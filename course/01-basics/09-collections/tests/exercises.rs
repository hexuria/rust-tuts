use basics_09_collections::exercises::*;

// Exercise 1
#[test]
fn ex1_keeps_first_occurrence_order() {
    assert_eq!(dedup_keep_first(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
    assert_eq!(dedup_keep_first(&[5, 5, 5]), vec![5]);
    assert_eq!(dedup_keep_first(&[1, 2, 3]), vec![1, 2, 3]);
}

#[test]
fn ex1_empty_and_negative() {
    assert_eq!(dedup_keep_first(&[]), Vec::<i32>::new());
    assert_eq!(dedup_keep_first(&[-1, 0, -1, 0, 7]), vec![-1, 0, 7]);
}

// Exercise 2
#[test]
fn ex2_runs() {
    assert_eq!(run_length("aaabcc"), "a3b1c2");
    assert_eq!(run_length("abc"), "a1b1c1");
    assert_eq!(run_length("zzzzzzzzzzzz"), "z12");
    assert_eq!(run_length("aabaa"), "a2b1a2");
}

#[test]
fn ex2_empty_and_unicode() {
    assert_eq!(run_length(""), "");
    assert_eq!(run_length("ééx"), "é2x1");
    assert_eq!(run_length("  "), " 2");
}

// Exercise 3
#[test]
fn ex3_counts_and_ties() {
    assert_eq!(
        top_words("b a B c a b", 2),
        vec![("b".to_string(), 3), ("a".to_string(), 2)]
    );
    // all tied: alphabetical
    assert_eq!(
        top_words("pear fig apple", 3),
        vec![
            ("apple".to_string(), 1),
            ("fig".to_string(), 1),
            ("pear".to_string(), 1)
        ]
    );
}

#[test]
fn ex3_punctuation_and_case() {
    let text = "The cat. The dog! the CAT, a dog... and a bird?";
    assert_eq!(
        top_words(text, 4),
        vec![
            ("the".to_string(), 3),
            ("a".to_string(), 2),
            ("cat".to_string(), 2),
            ("dog".to_string(), 2),
        ]
    );
}

#[test]
fn ex3_k_larger_than_words_and_zero() {
    assert_eq!(top_words("one", 10), vec![("one".to_string(), 1)]);
    assert_eq!(top_words("one two", 0), Vec::<(String, usize)>::new());
    assert_eq!(top_words("", 3), Vec::<(String, usize)>::new());
    assert_eq!(top_words("...!!", 3), Vec::<(String, usize)>::new());
}

// Exercise 4
#[test]
fn ex4_groups() {
    let g = group_anagrams(&["listen", "google", "Silent", "enlist", "elgoog", "cat"]);
    let keys: Vec<&String> = g.keys().collect();
    assert_eq!(keys, vec!["act", "eggloo", "eilnst"]);
    assert_eq!(g["eilnst"], vec!["listen", "Silent", "enlist"]);
    assert_eq!(g["eggloo"], vec!["google", "elgoog"]);
    assert_eq!(g["act"], vec!["cat"]);
}

#[test]
fn ex4_empty_and_duplicates() {
    assert!(group_anagrams(&[]).is_empty());
    let g = group_anagrams(&["ab", "ba", "ab"]);
    assert_eq!(g.len(), 1);
    assert_eq!(g["ab"], vec!["ab", "ba", "ab"]);
}

// Exercise 5
#[test]
fn ex5_keeps_last_n() {
    let mut b = LastN::new(3);
    assert!(b.is_empty());
    assert_eq!(b.average(), None);
    for x in [1, 2, 3, 4, 5] {
        b.push(x);
    }
    assert_eq!(b.len(), 3);
    assert_eq!(b.to_vec(), vec![3, 4, 5]);
    assert_eq!(b.average(), Some(4.0));
}

#[test]
fn ex5_partial_fill() {
    let mut b = LastN::new(4);
    b.push(10);
    b.push(-5);
    assert_eq!(b.to_vec(), vec![10, -5]);
    assert_eq!(b.average(), Some(2.5));
    assert!(!b.is_empty());
}

#[test]
fn ex5_zero_capacity() {
    let mut b = LastN::new(0);
    b.push(1);
    b.push(2);
    assert!(b.is_empty());
    assert_eq!(b.to_vec(), Vec::<i32>::new());
    assert_eq!(b.average(), None);
}

#[test]
fn ex5_no_overflow() {
    let mut b = LastN::new(2);
    b.push(i32::MAX);
    b.push(i32::MAX);
    assert_eq!(b.average(), Some(i32::MAX as f64));
}
