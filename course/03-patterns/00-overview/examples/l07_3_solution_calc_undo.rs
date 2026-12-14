// Overview lesson 7: Command and undo (exercise solution)

#[derive(Clone, Copy)]
enum Op { Add(i64), Set(i64) }
#[derive(Default)]
struct Calc { value: i64, history: Vec<Op> }

impl Calc {
    fn apply(&mut self, op: Op) -> Op {
        match op {
            Op::Add(n) => { self.value += n; Op::Add(-n) }
            Op::Set(n) => Op::Set(std::mem::replace(&mut self.value, n)),
        }
    }
    fn exec(&mut self, op: Op) { let inv = self.apply(op); self.history.push(inv); }
    fn undo(&mut self) -> bool {
        let Some(op) = self.history.pop() else { return false };
        self.apply(op);
        true
    }
}

fn main() {
    let mut c = Calc::default();
    c.exec(Op::Add(5));
    c.exec(Op::Set(100));
    c.exec(Op::Add(-1));
    assert_eq!(c.value, 99);
    assert!(c.undo() && c.value == 100);
    assert!(c.undo() && c.undo() && c.value == 0);
    assert!(!c.undo());
    println!("ok");
}

// expect-stdout:
// ok
