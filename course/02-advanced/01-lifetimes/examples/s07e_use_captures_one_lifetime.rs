// Lesson section 7: Trait object lifetimes and impl Trait capture

fn tail<'a, 'b>(data: &'a str, _sep: &'b str) -> impl Iterator<Item = char> + use<'a> {
    data.chars().skip(1)
}

fn main() {
    let data = String::from("xyz");
    let it;
    {
        let sep = String::from(",");
        it = tail(&data, &sep);
    } // sep is gone; the iterator only captured 'a
    let s: String = it.collect();
    println!("{s}");
}

// expect-stdout:
// yz
