// Lesson section 3: Fn, FnMut and FnOnce
// A simplified copy of the std definitions. These are new traits that only reuse the names;
// the real ones also need the unstable `rust-call` ABI.

pub trait FnOnce<Args> {
    type Output;
    fn call_once(self, args: Args) -> Self::Output;
}

pub trait FnMut<Args>: FnOnce<Args> {
    fn call_mut(&mut self, args: Args) -> Self::Output;
}

pub trait Fn<Args>: FnMut<Args> {
    fn call(&self, args: Args) -> Self::Output;
}

fn main() {}
