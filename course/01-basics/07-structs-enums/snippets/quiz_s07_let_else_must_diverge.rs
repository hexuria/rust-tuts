// Lesson section 7 quiz: the else block of let-else must diverge
// expect-error: E0308

fn main() {
    let s = "not a number";
    let Ok(n) = s.parse::<i32>() else {
        println!("bad");
    };
    println!("{n}");
}
