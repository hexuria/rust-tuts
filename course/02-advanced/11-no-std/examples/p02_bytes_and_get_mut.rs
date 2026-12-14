// Primer: Before the exercises

fn main() {
    let mut buf = [0u8; 3];
    println!("{}", buf.get_mut(..4).is_none()); // true: out of range is None, not a panic

    let head = buf.get_mut(..2).unwrap();
    head[0] = b'0' + 4; // b'0' is the u8 48, and the ASCII digits are consecutive
    head[1] = b'2';
    println!("{:?}", core::str::from_utf8(head)); // Ok("42")
}

// expect-stdout:
// true
// Ok("42")
