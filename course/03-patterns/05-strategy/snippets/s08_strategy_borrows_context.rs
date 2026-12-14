// Lesson section 8: Choosing an encoding
// expect-error: E0502

trait Discount { fn apply(&self, checkout: &mut Checkout); }
struct Checkout { items: Vec<u64>, total: u64, discount: Box<dyn Discount> }
impl Checkout {
    fn finish(&mut self) {
        self.total = self.items.iter().sum();
        self.discount.apply(self);
    }
}
struct Half;
impl Discount for Half { fn apply(&self, c: &mut Checkout) { c.total /= 2; } }
fn main() {
    let mut c = Checkout { items: vec![100, 300], total: 0, discount: Box::new(Half) };
    c.finish();
    println!("{}", c.total);
}
