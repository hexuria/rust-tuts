// Primer: Before the exercises
// expect-stdout:
// "key" at byte 2
// "value" at byte 8

fn main() {
    let line = String::from("  key = value ");
    // trim, split_once and split_at return slices of the same buffer, so their
    // results borrow `line`, not some temporary.
    let (key, value) = line.split_once('=').unwrap();
    let (key, value) = (key.trim(), value.trim());
    let base = line.as_ptr() as usize;
    println!("{key:?} at byte {}", key.as_ptr() as usize - base); // "key" at byte 2
    println!("{value:?} at byte {}", value.as_ptr() as usize - base); // "value" at byte 8
}
