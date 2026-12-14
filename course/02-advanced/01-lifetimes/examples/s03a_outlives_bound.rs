// Lesson section 3: Outlives bounds and implied bounds

fn pick<'a, 'b: 'a>(_x: &'a str, y: &'b str) -> &'a str {
    y // fine: 'b outlives 'a, so &'b str is usable as &'a str
}

fn main() {
    println!("{}", pick("a", "b"));
}

// expect-stdout:
// b
