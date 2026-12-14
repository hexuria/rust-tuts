// Lesson section 3: Trait-object strategies: runtime choice, open set
// expect-error: E0038

trait Discount: Clone {
    fn apply(&self, c: u64) -> u64;
}
#[derive(Clone)]
struct Half;
impl Discount for Half { fn apply(&self, c: u64) -> u64 { c / 2 } }
fn main() {
    let chain: Vec<Box<dyn Discount>> = vec![Box::new(Half)];
    let copy = chain.clone();
    println!("{}", copy.len());
}
