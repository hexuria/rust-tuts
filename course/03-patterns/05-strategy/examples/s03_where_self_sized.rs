// Lesson section 3: Trait-object strategies: runtime choice, open set

trait Discount {
    fn apply(&self, cents: u64) -> u64;

    // Generic convenience, excluded from the vtable.
    fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64
    where
        Self: Sized,
    {
        self.apply(prices.into_iter().sum())
    }
}

struct Half;
impl Discount for Half {
    fn apply(&self, c: u64) -> u64 { c / 2 }
}

fn main() {
    println!("{}", Half.apply_all([10, 20, 30]));   // 30
    let d: Box<dyn Discount> = Box::new(Half);
    println!("{}", d.apply(60));                    // 30
    // d.apply_all([1, 2]) would not compile: Self = dyn Discount is not Sized.
}

// expect-stdout:
// 30
// 30
