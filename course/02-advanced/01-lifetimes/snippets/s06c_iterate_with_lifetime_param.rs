// Lesson section 6: Higher-ranked trait bounds
// expect-error: E0597
// `show_twice` with a function lifetime parameter instead of `for<'a>`:
// "requires that `c` is borrowed for `'a`".

use std::fmt::Debug;

fn show_twice<'a, C: 'a, T: 'a>(c: C) -> String
where
    &'a C: IntoIterator<Item = &'a T>,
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
    println!("{}", show_twice(vec![1, 2]));
}
