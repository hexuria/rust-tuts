// Lesson section 6: Panics and unwinding

use std::panic;

struct Tx {
    name: &'static str,
    committed: bool,
}

impl Drop for Tx {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        if std::thread::panicking() {
            println!("{}: rollback (unwinding)", self.name);
        } else {
            println!("{}: rollback (dropped without commit)", self.name);
        }
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep the demo's stderr quiet
    let r = panic::catch_unwind(|| {
        let _tx = Tx { name: "t1", committed: false };
        panic!("bug");
    });
    println!("caught: {}", r.is_err());
    {
        let _tx = Tx { name: "t2", committed: false };
    }
    let mut ok = Tx { name: "t3", committed: false };
    ok.committed = true;
}

// expect-stdout:
// t1: rollback (unwinding)
// caught: true
// t2: rollback (dropped without commit)
