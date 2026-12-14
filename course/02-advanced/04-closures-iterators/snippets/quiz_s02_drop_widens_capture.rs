// Lesson section 2: Capture modes and disjoint fields
// expect-error: E0382

struct Player {
    name: String,
    score: u32,
}
impl Drop for Player {
    fn drop(&mut self) {}
}

fn main() {
    let p = Player { name: String::from("ferris"), score: 7 };
    let greet = move || println!("hi {}", p.name);
    println!("score {}", p.score);
    greet();
}
