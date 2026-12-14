// Lesson section 7: `pub use` cannot re-export an item you cannot see
// expect-error: E0603

mod numbers {
    fn parse(s: &str) -> Vec<i64> {
        s.split(',').filter_map(|p| p.trim().parse().ok()).collect()
    }
}

pub use numbers::parse;

fn main() {
    println!("{:?}", parse("1,2"));
}
