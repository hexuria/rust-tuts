// Lesson section 4: when every method has a default, the impl block can be empty

trait Greet {
    fn name(&self) -> String {
        String::from("stranger")
    }

    fn hello(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Visitor;
impl Greet for Visitor {}            // takes every default

struct Friend(String);
impl Greet for Friend {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Visitor.hello());                       // Hello, stranger!
    println!("{}", Friend(String::from("Ada")).hello());   // Hello, Ada!
}

// expect-stdout:
// Hello, stranger!
// Hello, Ada!
