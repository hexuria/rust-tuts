// Overview section 11: no_std, core and alloc (exercise solution)

// Uses only core: no format!, no String, no heap.
fn u16_to_str(n: u16, buf: &mut [u8; 5]) -> &str {
    let mut i = buf.len();
    let mut n = n;
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 { break; }
    }
    core::str::from_utf8(&buf[i..]).unwrap()
}

fn main() {
    let mut buf = [0u8; 5];
    assert_eq!(u16_to_str(0, &mut buf), "0");
    assert_eq!(u16_to_str(8080, &mut buf), "8080");
    assert_eq!(u16_to_str(u16::MAX, &mut buf), "65535");
    println!("ok");
}

// expect-stdout:
// ok
