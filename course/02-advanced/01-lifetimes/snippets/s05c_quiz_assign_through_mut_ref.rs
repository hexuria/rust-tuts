// Lesson section 5: Variance (quiz)
// expect-error: E0597

fn assign<'a>(slot: &mut &'a str, value: &'a str) {
    *slot = value;
}

fn main() {
    let mut r: &'static str = "static";
    {
        let s = String::from("short");
        assign(&mut r, &s);
    }
    println!("{r}");
}
