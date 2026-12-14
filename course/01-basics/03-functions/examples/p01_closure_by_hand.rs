// Primer: Mental model
struct Counter {
    n: u32,                       // the captured variable, owned (as with `move`)
}

impl Counter {
    fn call(&mut self) -> u32 {   // &mut self: this is why such a closure is FnMut
        self.n += 1;
        self.n
    }
}

fn main() {
    let mut by_hand = Counter { n: 0 };
    let mut n: u32 = 0;
    let mut closure = move || {
        n += 1;
        n
    };
    println!("{} {}", by_hand.call(), by_hand.call());   // 1 2
    println!("{} {}", closure(), closure());             // 1 2
    println!("{}", size_of_val(&closure));               // 4: just the captured u32
}

// expect-stdout:
// 1 2
// 1 2
// 4
