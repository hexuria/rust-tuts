// Lesson section 5: Enum strategies: the closed set

use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Discount {
    None,
    Percent(u8),
    Flat(u64),
    CheapestFree { min_items: u8 },
}

impl Discount {
    fn apply(self, items: &[u64]) -> u64 {
        let sum: u64 = items.iter().sum();
        match self {
            Discount::None => sum,
            Discount::Percent(p) => sum - sum * u64::from(p) / 100,
            Discount::Flat(f) => sum.saturating_sub(f),
            Discount::CheapestFree { min_items } if items.len() >= usize::from(min_items) => {
                sum - items.iter().copied().min().unwrap_or(0)
            }
            Discount::CheapestFree { .. } => sum,
        }
    }
}

// Config format: "none", "percent:10", "flat:500", "cheapest-free:3"
impl FromStr for Discount {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let (kind, arg) = s.split_once(':').unwrap_or((s, ""));
        let num = |a: &str| a.parse::<u64>().map_err(|e| format!("{s}: {e}"));
        match kind {
            "none" => Ok(Discount::None),
            "percent" => match num(arg)? {
                p @ 0..=100 => Ok(Discount::Percent(p as u8)),
                _ => Err(format!("{s}: over 100")),
            },
            "flat" => Ok(Discount::Flat(num(arg)?)),
            "cheapest-free" => Ok(Discount::CheapestFree { min_items: num(arg)?.min(255) as u8 }),
            other => Err(format!("unknown discount {other:?}")),
        }
    }
}

impl fmt::Display for Discount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Discount::None => write!(f, "none"),
            Discount::Percent(p) => write!(f, "percent:{p}"),
            Discount::Flat(c) => write!(f, "flat:{c}"),
            Discount::CheapestFree { min_items } => write!(f, "cheapest-free:{min_items}"),
        }
    }
}

fn main() {
    let items = [1200, 800, 300];
    for s in ["none", "percent:10", "flat:500", "cheapest-free:3", "percent:150", "bogo"] {
        match s.parse::<Discount>() {
            Ok(d) => {
                assert_eq!(d.to_string().parse::<Discount>(), Ok(d)); // round trip
                println!("{:<16} {}", d.to_string(), d.apply(&items));
            }
            Err(e) => println!("error: {e}"),
        }
    }
    println!("{}", std::mem::size_of::<Discount>());
}

// expect-stdout:
// none             2300
// percent:10       2070
// flat:500         1800
// cheapest-free:3  2000
// error: percent:150: over 100
// error: unknown discount "bogo"
// 16
