// Lesson section 8: Cow, and choosing the right pointer

use std::borrow::Cow;

// Escape < and > for HTML, allocating only if the input contains one.
fn escape(input: &str) -> Cow<'_, str> {
    if !input.contains(['<', '>']) {
        return Cow::Borrowed(input);
    }
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

fn main() {
    let a = escape("plain text");
    let b = escape("a < b");
    println!("{a} borrowed={}", matches!(a, Cow::Borrowed(_)));
    println!("{b} borrowed={}", matches!(b, Cow::Borrowed(_)));

    // to_mut clones a Borrowed value on first call, then mutates in place.
    let mut c: Cow<'_, [i32]> = Cow::Borrowed(&[1, 2, 3]);
    println!("before: borrowed={}", matches!(c, Cow::Borrowed(_)));
    c.to_mut().push(4);
    println!("after: owned={} {:?}", matches!(c, Cow::Owned(_)), c);

    // into_owned: no clone if already Owned.
    let s: String = b.into_owned();
    println!("{s}");

    // std uses Cow too: from_utf8_lossy borrows when the bytes are valid UTF-8.
    let ok = String::from_utf8_lossy(b"hello");
    let bad = String::from_utf8_lossy(b"he\xFFllo");
    println!("{ok} {}", matches!(ok, Cow::Borrowed(_)));
    println!("{bad} {}", matches!(bad, Cow::Borrowed(_)));

    // Cow<str> derefs to &str
    let len = a.len();
    println!("{len}");
}

// expect-stdout:
// plain text borrowed=true
// a &lt; b borrowed=false
// before: borrowed=true
// after: owned=true [1, 2, 3, 4]
// a &lt; b
// hello true
// he�llo false
// 10
