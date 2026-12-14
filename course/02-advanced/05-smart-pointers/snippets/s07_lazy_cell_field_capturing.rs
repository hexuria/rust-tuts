// Lesson section 7: Lazy and once-initialized cells
// expect-error: E0308

use std::cell::LazyCell;

struct Settings {
    port: LazyCell<u32>, // F defaults to fn() -> u32
}

fn main() {
    let base = 8000;
    let s = Settings { port: LazyCell::new(move || base + 80) };
    println!("{}", *s.port);
}
