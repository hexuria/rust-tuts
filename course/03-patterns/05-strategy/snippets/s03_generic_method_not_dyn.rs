// Lesson section 3: Trait-object strategies: runtime choice, open set
// expect-error: E0038

trait Discount {
    // "Accept any collection of prices" looks friendly...
    fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64;
}
struct Half;
impl Discount for Half {
    fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64 {
        prices.into_iter().sum::<u64>() / 2
    }
}
fn main() {
    let d: Box<dyn Discount> = Box::new(Half);
    println!("{}", d.apply_all(vec![10, 20]));
}
