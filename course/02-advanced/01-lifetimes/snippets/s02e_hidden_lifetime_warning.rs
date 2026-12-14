// Lesson section 2: Lifetimes in structs and impls
// expect-warning: hiding a lifetime that's elided elsewhere is confusing

struct Parser<'a> {
    input: &'a str,
}

fn make(input: &str) -> Parser { // warning: write Parser<'_>
    Parser { input }
}

fn main() {
    let p = make("abc");
    println!("{}", p.input);
}
