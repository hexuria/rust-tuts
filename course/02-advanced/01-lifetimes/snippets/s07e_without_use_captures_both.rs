// Lesson section 7: Trait object lifetimes and impl Trait capture
// expect-error: E0597
// `tail` without `+ use<'a>`: edition 2024 captures 'b too.

fn tail<'a, 'b>(data: &'a str, _sep: &'b str) -> impl Iterator<Item = char> {
    data.chars().skip(1)
}

fn main() {
    let data = String::from("xyz");
    let it;
    {
        let sep = String::from(",");
        it = tail(&data, &sep);
    }
    let s: String = it.collect();
    println!("{s}");
}
