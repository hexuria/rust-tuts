// expect-error: E0308
// Lesson section 6: quiz. rustc: `else` clause of `let...else` does not diverge

fn main() {
    let s = "42";
    let Ok(n) = s.parse::<i32>() else {
        println!("bad input");
    };
    println!("{n}");
}
