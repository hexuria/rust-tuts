// Lesson section 3: Associated types versus generic parameters

use std::fmt::Display;

fn sum_u32<I: Iterator<Item = u32>>(it: I) -> u32 {
    it.sum()
}

fn join_where<I>(it: I) -> String
where
    I: IntoIterator,
    I::Item: Display,
{
    it.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn join_inline<I: IntoIterator<Item: Display>>(it: I) -> String {
    it.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn main() {
    println!("{}", sum_u32([1u32, 2, 3].into_iter())); // 6
    println!("{} {}", join_where(vec![1, 2]), join_inline(["a", "b"])); // 1,2 a,b
}

// expect-stdout:
// 6
// 1,2 a,b
