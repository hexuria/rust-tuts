// Lesson section 2 quiz: Option::map takes self by value
// expect-error: E0382

fn main() {
    let name: Option<String> = Some("x".to_string());
    let len = name.map(|s| s.len());
    println!("{len:?} {name:?}");
}
