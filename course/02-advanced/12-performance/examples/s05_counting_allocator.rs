// Lesson section 5: Counting allocations with a global allocator

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        // SAFETY: we forward the caller's contract unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr came from System.alloc or System.realloc with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed); // count a regrow as an allocation too
        // SAFETY: as for dealloc, plus the caller's new_size contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Runs f and returns how many allocations it made, plus its result.
fn count<T>(f: impl FnOnce() -> T) -> (usize, T) {
    let before = ALLOCS.load(Relaxed);
    let out = f();
    (ALLOCS.load(Relaxed) - before, out)
}

fn main() {
    let (n, _) = count(|| { let mut v = Vec::new(); for i in 0..1000 { v.push(i); } v });
    println!("push 1000 into Vec::new():   {n}");
    let (n, _) = count(|| { let mut v = Vec::with_capacity(1000); for i in 0..1000 { v.push(i); } v });
    println!("push 1000 with_capacity:     {n}");
    let (n, _) = count(|| (0..1000).collect::<Vec<i32>>());
    println!("collect a range:             {n}");

    let words = ["alpha", "beta", "gamma", "delta"];
    let (n, _) = count(|| { let mut s = String::new(); for w in words { s = format!("{s}{w} "); } s });
    println!("format! in a loop:           {n}");
    let (n, _) = count(|| { let mut s = String::new(); for w in words { s.push_str(w); s.push(' '); } s });
    println!("push_str in a loop:          {n}");
    let (n, _) = count(|| words.join(" "));
    println!("join:                        {n}");

    let text = "a b\nc d e\nf\n".repeat(100); // 300 lines, 600 words
    let (n, words_seen) = count(|| {
        text.lines().map(|l| l.split(' ').map(str::to_string).collect::<Vec<_>>().len()).sum::<usize>()
    });
    println!("split, to_string, collect:   {n} ({words_seen} words)");
    let (n, words_seen) = count(|| text.lines().map(|l| l.split(' ').count()).sum::<usize>());
    println!("split and count:             {n} ({words_seen} words)");
}

// expect-stdout:
// push 1000 into Vec::new():   9
// push 1000 with_capacity:     1
// collect a range:             1
// format! in a loop:           7
// push_str in a loop:          3
// join:                        1
// split, to_string, collect:   900 (600 words)
// split and count:             0 (600 words)
