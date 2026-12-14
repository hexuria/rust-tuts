// Lesson section 4: code outside a module (like an integration test) cannot call its private functions
// expect-error: E0603

mod money {
    pub fn parse_price(s: &str) -> Option<u64> {
        let (whole, _frac) = split_price(s)?;
        whole.parse::<u64>().ok().map(|w| w * 100)
    }

    fn split_price(s: &str) -> Option<(&str, &str)> {
        Some(s.split_once('.').unwrap_or((s, "")))
    }
}

fn main() {
    println!("{:?}", money::parse_price("3"));
    println!("{:?}", money::split_price("12.50"));
}
