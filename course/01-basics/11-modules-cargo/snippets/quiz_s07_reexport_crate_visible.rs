// Lesson section 7 quiz: `pub use` cannot make an item more public than it is
// expect-error: E0364

mod numbers {
    pub(crate) fn parse(s: &str) -> Vec<i64> {
        s.split(',').filter_map(|p| p.trim().parse().ok()).collect()
    }
}

pub use numbers::parse;

fn main() {
    println!("{:?}", parse("1,2"));
}
