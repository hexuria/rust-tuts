// Lesson section 5: Enum strategies: the closed set

#![allow(dead_code)]
#[non_exhaustive]
#[derive(Debug)]
pub enum Discount { None, Percent(u8) }

pub fn label(d: &Discount) -> &'static str {
    match d {
        Discount::None => "full",
        Discount::Percent(_) => "off",
    }
}

fn main() {
    println!("{}", label(&Discount::Percent(5)));
}

// expect-stdout:
// off
