// Lesson section 2: Generic strategies: static dispatch, defaults, zero-sized types

trait Evict {
    // entries are (key, inserted_at, last_used); return the index to drop
    fn victim(&self, entries: &[(u32, u64, u64)]) -> usize;
}

struct Lru;
struct Fifo;

impl Evict for Lru {
    fn victim(&self, e: &[(u32, u64, u64)]) -> usize {
        (0..e.len()).min_by_key(|&i| e[i].2).unwrap()
    }
}
impl Evict for Fifo {
    fn victim(&self, e: &[(u32, u64, u64)]) -> usize {
        (0..e.len()).min_by_key(|&i| e[i].1).unwrap()
    }
}

struct Cache<E = Lru> {
    cap: usize,
    clock: u64,
    entries: Vec<(u32, u64, u64)>,
    evict: E,
}

impl Cache {
    // `impl Cache` is `impl Cache<Lru>`: the default fills the gap.
    fn new(cap: usize) -> Self { Cache::with_evict(cap, Lru) }
}

impl<E: Evict> Cache<E> {
    fn with_evict(cap: usize, evict: E) -> Self {
        Cache { cap, clock: 0, entries: Vec::new(), evict }
    }
    fn get(&mut self, key: u32) -> bool {
        self.clock += 1;
        match self.entries.iter_mut().find(|e| e.0 == key) {
            Some(e) => { e.2 = self.clock; true }
            None => false,
        }
    }
    fn put(&mut self, key: u32) {
        if self.get(key) { return; }
        if self.entries.len() == self.cap {
            let i = self.evict.victim(&self.entries);
            self.entries.swap_remove(i);
        }
        self.entries.push((key, self.clock, self.clock));
    }
    fn keys(&self) -> Vec<u32> {
        let mut k: Vec<u32> = self.entries.iter().map(|e| e.0).collect();
        k.sort();
        k
    }
}

fn warm(c: &mut Cache) { c.put(42); } // `Cache` here means Cache<Lru>

fn main() {
    let mut lru = Cache::new(2);
    let mut fifo = Cache::with_evict(2, Fifo);
    lru.put(1); lru.put(2); lru.get(1); lru.put(3);
    fifo.put(1); fifo.put(2); fifo.get(1); fifo.put(3);
    println!("lru keeps {:?}, fifo keeps {:?}", lru.keys(), fifo.keys());
    // lru keeps [1, 3], fifo keeps [2, 3]
    warm(&mut lru);
    println!("{:?}", lru.keys()); // [3, 42]
}

// expect-stdout:
// lru keeps [1, 3], fifo keeps [2, 3]
// [3, 42]
