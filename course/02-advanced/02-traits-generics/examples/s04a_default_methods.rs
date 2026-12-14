// Lesson section 4: Default methods, supertraits and sealed traits

trait Greet {
    fn name(&self) -> String;
    fn greet(&self) -> String {
        format!("Hello, {}", self.name())
    }
}

struct En;
struct Fr;

impl Greet for En {
    fn name(&self) -> String {
        "Ann".into()
    }
}

impl Greet for Fr {
    fn name(&self) -> String {
        "Luc".into()
    }
    fn greet(&self) -> String {
        format!("Bonjour, {}", self.name())
    }
}

fn main() {
    println!("{}", En.greet()); // Hello, Ann
    println!("{}", Fr.greet()); // Bonjour, Luc
}

// expect-stdout:
// Hello, Ann
// Bonjour, Luc
