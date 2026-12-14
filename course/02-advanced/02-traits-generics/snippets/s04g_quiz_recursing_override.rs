// Lesson section 4: Default methods, supertraits and sealed traits (quiz)
// expect-warning: function cannot return without recursing
// At run time the program overflows its stack and aborts ("has overflowed its stack").

trait Greet {
    fn greet(&self) -> String {
        "hello".to_string()
    }
}

struct Loud;

impl Greet for Loud {
    fn greet(&self) -> String {
        <Self as Greet>::greet(self).to_uppercase()
    }
}

fn main() {
    println!("{}", Loud.greet());
}
