// Overview lesson 5: Strategy: traits, closures and enums (exercise solution)

#[derive(Clone, Copy)]
enum SortBy { Alpha, Length, Key(fn(&str) -> usize) }

impl SortBy {
    fn sort(self, v: &mut [String]) {
        match self {
            SortBy::Alpha => v.sort(),
            SortBy::Length => v.sort_by_key(|s| s.len()),
            SortBy::Key(f) => v.sort_by_key(|s| f(s)),
        }
    }
}

fn main() {
    let words = || -> Vec<String> { ["pear", "fig", "banana", "kiwi"].map(String::from).to_vec() };
    let mut v = words();
    SortBy::Alpha.sort(&mut v);
    assert_eq!(v, ["banana", "fig", "kiwi", "pear"]);
    let mut v = words();
    SortBy::Length.sort(&mut v);
    assert_eq!(v, ["fig", "pear", "kiwi", "banana"]);
    let mut v = words();
    SortBy::Key(|s| s.matches('a').count()).sort(&mut v);
    assert_eq!(v, ["fig", "kiwi", "pear", "banana"]);
    println!("ok");
}

// expect-stdout:
// ok
