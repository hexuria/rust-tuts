// Lesson section 6: Bounds checks, iterators, inline and cold

use std::hint::cold_path;

// Small and called from other crates in a real library: make the body
// available for cross-crate inlining.
#[inline]
pub fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

// The error path: keep it out of line and tell the optimizer it is rare.
#[cold]
#[inline(never)]
fn bad_byte(pos: usize, b: u8) -> String {
    format!("unexpected byte {b:#04x} at {pos}")
}

fn parse_u32(s: &str) -> Result<u32, String> {
    let mut n: u32 = 0;
    for (pos, &b) in s.as_bytes().iter().enumerate() {
        if !is_digit(b) {
            return Err(bad_byte(pos, b));
        }
        n = match n.checked_mul(10).and_then(|n| n.checked_add(u32::from(b - b'0'))) {
            Some(n) => n,
            None => {
                cold_path(); // a hint for this one branch
                return Err("overflow".to_string());
            }
        };
    }
    Ok(n)
}

fn main() {
    println!("{:?}", parse_u32("4096"));
    println!("{:?}", parse_u32("40x6"));
    println!("{:?}", parse_u32("99999999999"));
}

// expect-stdout:
// Ok(4096)
// Err("unexpected byte 0x78 at 2")
// Err("overflow")
