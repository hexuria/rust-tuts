// Lesson section 5: Enum strategies: the closed set
// expect-error: E0004

#[derive(Clone, Copy)]
enum Discount { None, Percent(u8), Flat(u64), Bogo }

fn label(d: Discount) -> &'static str {
    match d {
        Discount::None => "full price",
        Discount::Percent(_) => "percent off",
        Discount::Flat(_) => "money off",
    }
}

fn main() {
    println!("{}", label(Discount::Bogo));
}
