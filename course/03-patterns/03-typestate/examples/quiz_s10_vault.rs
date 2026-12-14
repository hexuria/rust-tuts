// Lesson section 10: Recap cheat sheet

use std::marker::PhantomData;

struct Locked;
struct Unlocked;

struct Vault<S> { opens: u32, _s: PhantomData<S> }

impl<S> Vault<S> {
    fn to<T>(self) -> Vault<T> { Vault { opens: self.opens, _s: PhantomData } }
}
impl Vault<Locked> {
    fn unlock(self) -> Vault<Unlocked> {
        let mut v: Vault<Unlocked> = self.to();
        v.opens += 1;
        v
    }
}
impl Vault<Unlocked> {
    fn lock(self) -> Vault<Locked> { self.to() }
}

fn main() {
    let v = Vault::<Locked> { opens: 0, _s: PhantomData };
    let v = v.unlock().lock().unlock().lock();
    println!("{} {}", v.opens, std::mem::size_of_val(&v));
}

// expect-stdout:
// 2 4
