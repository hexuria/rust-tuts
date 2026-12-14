// Lesson section 7: Phantom-typed IDs
// expect-error: E0277

use std::marker::PhantomData;
use std::rc::Rc;

struct Id<T>(u64, PhantomData<T>);

struct Node {
    parent: Option<Rc<Node>>,
}

fn need_send<S: Send>(_: S) {}

fn main() {
    let id: Id<Node> = Id(1, PhantomData);
    need_send(id);
}
