// Lesson section 2: Capture modes and disjoint fields
// The Drop quiz without the Drop impl: the closure captures only `p.name`.

struct Player {
    name: String,
    score: u32,
}

fn main() {
    let p = Player { name: String::from("ferris"), score: 7 };
    let greet = move || println!("hi {}", p.name);
    println!("score {}", p.score);
    greet();
}

// expect-stdout:
// score 7
// hi ferris
