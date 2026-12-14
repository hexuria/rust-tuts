// Lesson section 3: Outlives bounds and implied bounds (quiz)

fn peel<'a, 'b>(x: &'a &'b str) -> &'a str {
    *x
}

fn main() {
    let s: &str = "hi";
    println!("{}", peel(&s));
}

// expect-stdout:
// hi
