// Lesson section 6: Object lifetimes and auto traits
// expect-error: E0597

fn store(_f: Box<dyn Fn() -> usize>) {}

fn main() {
    let name = String::from("ferris");
    let r = &name;
    store(Box::new(move || r.len()));
}
