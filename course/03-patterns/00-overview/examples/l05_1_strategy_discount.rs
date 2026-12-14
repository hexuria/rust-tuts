// Overview lesson 5: Strategy: traits, closures and enums

#[derive(Clone, Copy)]
enum Discount { None, Percent(u32), Fixed(u32) }

impl Discount {
    fn apply(self, cents: u32) -> u32 {
        match self {
            Discount::None => cents,
            Discount::Percent(p) => cents - cents * p / 100,
            Discount::Fixed(f) => cents.saturating_sub(f),
        }
    }
}

// Static dispatch: one copy of this function per strategy type.
fn total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    prices.iter().map(|&p| rule(p)).sum()
}

fn main() {
    let prices = [1000, 250];
    println!("{}", total(&prices, |p| Discount::Percent(10).apply(p))); // 1125
    println!("{}", total(&prices, |p| Discount::Fixed(300).apply(p))); // 700

    // Dynamic dispatch: strategies chosen at run time and stored together.
    let tax = 8;
    let rules: Vec<Box<dyn Fn(u32) -> u32>> =
        vec![Box::new(|p| Discount::None.apply(p)), Box::new(move |p| p + p * tax / 100)];
    for r in &rules {
        println!("{}", total(&prices, r)); // 1250, then 1350
    }
}

// expect-stdout:
// 1125
// 700
// 1250
// 1350
