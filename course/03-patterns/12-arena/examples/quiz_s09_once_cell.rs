// Lesson section 9: Typed arenas that hand out references

use std::cell::OnceCell;

fn main() {
    let slot = OnceCell::new();
    let first = slot.get_or_init(|| "alpha");
    let second = slot.get_or_init(|| "beta");
    println!("{first} {second} {:?}", slot.set("gamma"));
}

// expect-stdout:
// alpha alpha Err("gamma")
