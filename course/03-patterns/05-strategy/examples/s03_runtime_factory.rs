// Lesson section 3: Trait-object strategies: runtime choice, open set

trait Discount {
    fn name(&self) -> String;
    fn apply(&self, cents: u64) -> u64;
}

struct Percent(u64);
struct Flat(u64);

impl Discount for Percent {
    fn name(&self) -> String { format!("{}% off", self.0) }
    fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 }
}
impl Discount for Flat {
    fn name(&self) -> String { format!("{} off", self.0) }
    fn apply(&self, c: u64) -> u64 { c.saturating_sub(self.0) }
}

// The factory is where the runtime decision lives.
fn from_config(s: &str) -> Option<Box<dyn Discount>> {
    let (kind, arg) = s.split_once(':')?;
    let n: u64 = arg.parse().ok()?;
    match kind {
        "percent" if n <= 100 => Some(Box::new(Percent(n))),
        "flat" => Some(Box::new(Flat(n))),
        _ => None,
    }
}

fn main() {
    let config = ["percent:10", "flat:150", "bogus:1", "percent:250"];
    let chain: Vec<Box<dyn Discount>> = config.iter().filter_map(|s| from_config(s)).collect();
    let mut total = 2000;
    for d in &chain {
        total = d.apply(total);
        println!("{:>8} -> {total}", d.name());
    }
}

// expect-stdout:
//  10% off -> 1800
//  150 off -> 1650
