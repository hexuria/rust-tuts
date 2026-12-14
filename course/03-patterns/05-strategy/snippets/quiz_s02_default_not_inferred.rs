// Lesson section 2: Generic strategies: static dispatch, defaults, zero-sized types
// expect-error: E0283

trait Evict { fn victim(&self, last_used: &[u64]) -> usize; }
#[derive(Default)]
struct Lru;
impl Evict for Lru {
    fn victim(&self, last_used: &[u64]) -> usize {
        (0..last_used.len()).min_by_key(|&i| last_used[i]).unwrap()
    }
}
struct Cache<E = Lru> { evict: E }
impl<E: Evict + Default> Cache<E> {
    fn new() -> Self { Cache { evict: E::default() } }
    fn victim(&self, last_used: &[u64]) -> usize { self.evict.victim(last_used) }
}
fn main() {
    let c = Cache::new();
    println!("{}", c.victim(&[3, 1, 2]));
}
