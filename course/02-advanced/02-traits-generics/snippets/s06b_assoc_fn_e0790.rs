// Lesson section 6: Disambiguation and method resolution
// expect-error: E0790

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Animal for Dog {
    fn baby_name() -> String {
        "puppy".to_string()
    }
}

fn main() {
    println!("{}", Animal::baby_name());
}
