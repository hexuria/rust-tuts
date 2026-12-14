// Lesson section 6: Higher-ranked trait bounds
// expect-error: E0277
// The projection form of the bound is accepted at the definition, but calling it
// with a Vec fails: "this is a known limitation of the trait solver that will be
// lifted in the future".

use std::fmt::Debug;

fn show<C>(c: C) -> String
where
    for<'a> &'a C: IntoIterator,
    for<'a> <&'a C as IntoIterator>::Item: Debug,
{
    let mut out = String::new();
    for x in &c {
        out += &format!("{x:?} ");
    }
    out
}

fn main() {
    println!("{}", show(vec![1, 2]));
}
