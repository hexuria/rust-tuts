// Lesson section 6: Higher-ranked trait bounds

use std::collections::BTreeSet;
use std::fmt::Debug;

fn show_twice<C, T>(c: C) -> String
where
    for<'a> &'a C: IntoIterator<Item = &'a T>,
    T: Debug,
{
    let mut out = String::new();
    for x in &c {
        out += &format!("{x:?} ");
    }
    for x in &c {
        out += &format!("{x:?} ");
    }
    out
}

fn main() {
    assert_eq!(show_twice(vec![1, 2]), "1 2 1 2 ");
    assert_eq!(show_twice(BTreeSet::from(["b", "a"])), "\"a\" \"b\" \"a\" \"b\" ");
    println!("{}", show_twice([7u8]));
}

// expect-stdout:
// 7 7
