use advanced_01_lifetimes::exercises::*;
use std::collections::{BTreeSet, VecDeque};

// Exercise 1

#[test]
fn ex1_key_outlives_value_source() {
    let key_src = String::from("host");
    let k;
    {
        let value_src = String::from("localhost");
        let p = Pair::new(&key_src, &value_src);
        assert_eq!(p.value(), "localhost");
        k = p.key();
    }
    assert_eq!(k, "host");
}

#[test]
fn ex1_value_outlives_key_source() {
    let value_src = String::from("8080");
    let v;
    {
        let key_src = String::from("port");
        let p = Pair::new(&key_src, &value_src);
        assert_eq!(p.key(), "port");
        v = p.value();
    }
    assert_eq!(v, "8080");
}

#[test]
fn ex1_key_of() {
    assert_eq!(key_of("host = LocalHost"), "host");
    assert_eq!(key_of("  port=8080"), "port");
    assert_eq!(key_of("a=b=c"), "a");
    assert_eq!(key_of("flag"), "flag");
    assert_eq!(key_of(""), "");
}

// Exercise 2

#[test]
fn ex2_tokens_outlive_the_iterator() {
    let src = String::from("  let x =  42 ;");
    let first;
    let all: Vec<&str>;
    {
        let mut it = tokens(&src);
        first = it.next().unwrap();
        let second = it.next().unwrap(); // first is still usable
        assert_eq!((first, second), ("let", "x"));
        all = tokens(&src).collect();
    }
    assert_eq!(first, "let");
    assert_eq!(all, ["let", "x", "=", "42", ";"]);
}

#[test]
fn ex2_empty_and_blank_inputs() {
    assert_eq!(tokens("").next(), None);
    assert_eq!(tokens("   ").next(), None);
    assert_eq!(tokens("\t\n ").count(), 0);
}

#[test]
fn ex2_any_whitespace_separates() {
    let v: Vec<&str> = tokens("a\tb\nc  d ").collect();
    assert_eq!(v, ["a", "b", "c", "d"]);
    let v: Vec<&str> = tokens("single").collect();
    assert_eq!(v, ["single"]);
}

#[test]
fn ex2_fused_after_end() {
    let mut it = tokens("one");
    assert_eq!(it.next(), Some("one"));
    assert_eq!(it.next(), None);
    assert_eq!(it.next(), None);
}

#[test]
fn ex2_tokens_point_into_the_input() {
    let src = String::from("ab cd");
    let toks: Vec<&str> = tokens(&src).collect();
    let base = src.as_ptr() as usize;
    assert_eq!(toks[1].as_ptr() as usize - base, 3);
}

// Exercise 3

#[test]
fn ex3_add_twice_then_read() {
    let alice = String::from("alice");
    let bob = String::from("bob");
    let mut names = Vec::new();
    add(&mut names, &alice);
    add(&mut names, &bob);
    assert_eq!(names.len(), 2);
    assert_eq!(names, ["alice", "bob"]);
}

#[test]
fn ex3_add_all() {
    let owned = [String::from("c"), String::from("d")];
    let mut names = vec!["a"];
    add_all(&mut names, &["b"]);
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    add_all(&mut names, &refs);
    add_all(&mut names, &[]);
    assert_eq!(names, ["a", "b", "c", "d"]);
}

// Exercise 4

#[test]
fn ex4_vec_and_array() {
    assert_eq!(
        count_and_len(vec![String::from("ab"), String::from("cde")]),
        (2, 5)
    );
    assert_eq!(count_and_len([String::from("x"), String::new()]), (2, 1));
}

#[test]
fn ex4_other_collections() {
    assert_eq!(
        count_and_len(VecDeque::from([String::from("four")])),
        (1, 4)
    );
    assert_eq!(
        count_and_len(BTreeSet::from([String::from("a"), String::from("bb")])),
        (2, 3)
    );
}

#[test]
fn ex4_empty_and_multibyte() {
    assert_eq!(count_and_len(Vec::<String>::new()), (0, 0));
    assert_eq!(count_and_len(vec![String::from("é")]), (1, 2));
}
