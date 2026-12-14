// Lesson section 03: The expression problem

trait Node {
    fn eval(&self) -> f64;
    fn show(&self) -> String;
}

struct Num(f64);
struct Add(Box<dyn Node>, Box<dyn Node>);

impl Node for Num {
    fn eval(&self) -> f64 { self.0 }
    fn show(&self) -> String { self.0.to_string() }
}
impl Node for Add {
    fn eval(&self) -> f64 { self.0.eval() + self.1.eval() }
    fn show(&self) -> String { format!("({} + {})", self.0.show(), self.1.show()) }
}

// Added later, possibly in a downstream crate. Nothing above changed.
struct Sqrt(Box<dyn Node>);
impl Node for Sqrt {
    fn eval(&self) -> f64 { self.0.eval().sqrt() }
    fn show(&self) -> String { format!("sqrt({})", self.0.show()) }
}

fn main() {
    let e: Box<dyn Node> = Box::new(Add(Box::new(Num(7.0)), Box::new(Sqrt(Box::new(Num(9.0))))));
    println!("{} = {}", e.show(), e.eval()); // (7 + sqrt(9)) = 10
}

// expect-stdout:
// (7 + sqrt(9)) = 10
