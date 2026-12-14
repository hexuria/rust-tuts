// Lesson section 8: Cow, and choosing the right pointer

use std::borrow::Cow;

struct Label {
    text: Cow<'static, str>,
}

impl Label {
    fn new(text: impl Into<Cow<'static, str>>) -> Self {
        Label { text: text.into() }
    }
}

fn main() {
    let fixed = Label::new("OK");                     // &'static str: no allocation
    let dynamic = Label::new(format!("Item {}", 3));  // String: moved in, no copy
    println!("{} {}", fixed.text, dynamic.text);
    println!("{} {}", matches!(fixed.text, Cow::Borrowed(_)), matches!(dynamic.text, Cow::Owned(_)));
}

// expect-stdout:
// OK Item 3
// true true
