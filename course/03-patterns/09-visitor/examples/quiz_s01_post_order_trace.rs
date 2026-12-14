// Lesson section 01: The problem: many operations over a tree of node types (quiz)

trait Node { fn accept(&self, v: &mut dyn Visitor); }
trait Visitor {
    fn visit_num(&mut self, n: &Num);
    fn visit_add(&mut self, a: &Add);
}
struct Num(f64);
struct Add(Box<dyn Node>, Box<dyn Node>);
impl Node for Num { fn accept(&self, v: &mut dyn Visitor) { v.visit_num(self) } }
impl Node for Add { fn accept(&self, v: &mut dyn Visitor) { v.visit_add(self) } }

struct Trace;
impl Visitor for Trace {
    fn visit_num(&mut self, n: &Num) { print!("{} ", n.0) }
    fn visit_add(&mut self, a: &Add) {
        a.0.accept(self);
        a.1.accept(self);
        print!("add ");
    }
}

fn main() {
    let t = Add(Box::new(Add(Box::new(Num(1.0)), Box::new(Num(2.0)))), Box::new(Num(3.0)));
    t.accept(&mut Trace);
    println!();
}

// expect-stdout:
// 1 2 add 3 add
