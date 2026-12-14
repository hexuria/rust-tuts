// Lesson section 2: Trait bounds and where clauses

use std::fmt::{Debug, Display};

fn report_inline<T: Display + Clone, U: Debug>(t: &T, u: &U) -> String {
    format!("{t} {u:?}")
}

fn report_where<T, U>(t: &T, u: &U) -> String
where
    T: Display + Clone,
    U: Debug,
{
    format!("{t} {u:?}")
}

fn main() {
    println!("{}", report_inline(&1, &vec![2])); // 1 [2]
    println!("{}", report_where(&"a", &Some(3))); // a Some(3)
}

// expect-stdout:
// 1 [2]
// a Some(3)
