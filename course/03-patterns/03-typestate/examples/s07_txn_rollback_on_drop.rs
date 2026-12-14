// Lesson section 7: Real-world uses, must_use and Drop

use std::marker::PhantomData;

struct Handle { name: String, finished: bool }

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.finished {
            println!("{}: dropped before commit, rolling back", self.name);
        }
    }
}

struct Active;
struct Prepared;

#[must_use = "a transaction must be committed, or it rolls back on drop"]
struct Txn<S> { h: Handle, _s: PhantomData<S> }

impl Txn<Active> {
    fn begin(name: &str) -> Self {
        Txn { h: Handle { name: name.into(), finished: false }, _s: PhantomData }
    }
    fn prepare(self) -> Txn<Prepared> {
        Txn { h: self.h, _s: PhantomData } // moving h is fine: Txn has no Drop
    }
}

impl Txn<Prepared> {
    fn commit(mut self) {
        self.h.finished = true;
        println!("{}: committed", self.h.name);
    }
}

fn main() {
    Txn::begin("t1").prepare().commit(); // t1: committed
    {
        let _t = Txn::begin("t2").prepare();
    } // t2: dropped before commit, rolling back
}

// expect-stdout:
// t1: committed
// t2: dropped before commit, rolling back
