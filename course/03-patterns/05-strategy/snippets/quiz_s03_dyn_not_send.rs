// Lesson section 3: Trait-object strategies: runtime choice, open set
// expect-error: E0277

trait Discount { fn apply(&self, c: u64) -> u64; }
struct Percent(u64);
impl Discount for Percent { fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 } }
struct Checkout { discount: Box<dyn Discount> }
fn main() {
    let c = Checkout { discount: Box::new(Percent(10)) };
    let h = std::thread::spawn(move || c.discount.apply(1000));
    println!("{}", h.join().unwrap());
}
