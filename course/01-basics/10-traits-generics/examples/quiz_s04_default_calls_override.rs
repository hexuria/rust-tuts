// Lesson section 4 quiz: a default method calls the implementing type's version

trait Speak {
    fn word(&self) -> String {
        String::from("...")
    }

    fn twice(&self) -> String {
        format!("{0} {0}", self.word())
    }
}

struct Dog;

impl Speak for Dog {
    fn word(&self) -> String {
        String::from("woof")
    }
}

fn main() {
    println!("{}", Dog.twice());
}

// expect-stdout:
// woof woof
