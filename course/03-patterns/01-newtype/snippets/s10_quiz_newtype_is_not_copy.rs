// Lesson section 10: Recap cheat sheet
// expect-error: E0382

struct Meters(f64);

fn main() {
    let a = Meters(1.0);
    let b = a;
    println!("{} {}", a.0, b.0);
}
