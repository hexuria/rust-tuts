// Lesson section 01: The problem: many operations over a tree of node types

// The GoF shape: nodes are trait objects, visitors are trait objects.
trait Node {
    fn accept(&self, v: &mut dyn Visitor);
}
trait Visitor {
    fn visit_num(&mut self, n: &Num);
    fn visit_add(&mut self, a: &Add);
}

struct Num(f64);
struct Add(Box<dyn Node>, Box<dyn Node>);

impl Node for Num {
    fn accept(&self, v: &mut dyn Visitor) { v.visit_num(self) } // dispatch #2
}
impl Node for Add {
    fn accept(&self, v: &mut dyn Visitor) { v.visit_add(self) }
}

// Operation 1: evaluation, using an explicit value stack.
struct Eval { stack: Vec<f64> }
impl Visitor for Eval {
    fn visit_num(&mut self, n: &Num) { self.stack.push(n.0) }
    fn visit_add(&mut self, a: &Add) {
        a.0.accept(self); // dispatch #1 on the child's type
        a.1.accept(self);
        let r = self.stack.pop().unwrap();
        let l = self.stack.pop().unwrap();
        self.stack.push(l + r);
    }
}

// Operation 2: printing. No node type had to change to add it.
struct Show { out: String }
impl Visitor for Show {
    fn visit_num(&mut self, n: &Num) { self.out += &n.0.to_string() }
    fn visit_add(&mut self, a: &Add) {
        self.out.push('(');
        a.0.accept(self);
        self.out += " + ";
        a.1.accept(self);
        self.out.push(')');
    }
}

fn main() {
    let tree: Box<dyn Node> = Box::new(Add(
        Box::new(Num(1.0)),
        Box::new(Add(Box::new(Num(2.0)), Box::new(Num(3.5)))),
    ));
    let mut ev = Eval { stack: vec![] };
    tree.accept(&mut ev);
    let mut sh = Show { out: String::new() };
    tree.accept(&mut sh);
    println!("{} = {}", sh.out, ev.stack[0]); // (1 + (2 + 3.5)) = 6.5
}

// expect-stdout:
// (1 + (2 + 3.5)) = 6.5
