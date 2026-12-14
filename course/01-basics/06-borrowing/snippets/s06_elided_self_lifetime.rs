// Lesson section 6: elision rule 3 ties the output to `self`, not to `other`
// (rustc gives this error without an error code: "lifetime may not live long enough")
// expect-error

struct Doc { title: String }

impl Doc {
    fn pick(&self, other: &str) -> &str { other }
}

fn main() {
    let d = Doc { title: String::from("t") };
    println!("{} {}", d.title, d.pick("x"));
}
