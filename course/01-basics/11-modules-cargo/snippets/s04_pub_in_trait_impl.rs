// Lesson section 4: trait impl methods take the trait's visibility, `pub` is not allowed
// expect-error: E0449

trait Greet {
    fn hello(&self) -> String;
}

struct Robot;

impl Greet for Robot {
    pub fn hello(&self) -> String {
        "beep".to_string()
    }
}

fn main() {
    println!("{}", Robot.hello());
}
