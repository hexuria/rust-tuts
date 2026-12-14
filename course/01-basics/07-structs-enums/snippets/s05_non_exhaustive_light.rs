// Lesson section 5: a match that misses a variant
// expect-error: E0004

enum Light { Red, Yellow, Green }

fn main() {
    let l = Light::Green;
    match l {
        Light::Red => println!("stop"),
        Light::Yellow => println!("slow"),
    }
}
