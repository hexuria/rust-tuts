// Lesson section 8: Cow, and choosing the right pointer
// expect-error: E0277

use std::borrow::Cow;

struct NotClone;

fn main() {
    let items = [NotClone];
    let _c: Cow<'_, [NotClone]> = Cow::Borrowed(&items[..]);
}
