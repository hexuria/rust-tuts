// Lesson section 6: Disambiguation and method resolution (quiz)
// expect-warning: call to `.clone()` on a reference in this situation does nothing
// It prints `a`: `c` is a copied `&Config`.

struct Config {
    name: String,
}

fn main() {
    let cfg = Config { name: "a".into() };
    let r: &Config = &cfg;
    let c = r.clone();
    println!("{}", c.name);
}

