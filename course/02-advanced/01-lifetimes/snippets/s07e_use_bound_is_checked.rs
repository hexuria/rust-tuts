// Lesson section 7: Trait object lifetimes and impl Trait capture
// expect-error: E0700
// `use<'a>` is checked: the hidden type borrows 'b, which is not listed.

fn tail<'a, 'b>(_data: &'a str, sep: &'b str) -> impl Iterator<Item = char> + use<'a> {
    sep.chars().skip(1)
}

fn main() {}
