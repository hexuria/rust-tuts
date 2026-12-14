// Primer: Before the exercises
struct Tally(Vec<u32>);

impl Tally {
    // &mut Self in, &mut Self out: each call reborrows the same value
    fn add(&mut self, n: u32) -> &mut Self {
        self.0.push(n);
        self
    }
}

fn main() {
    let mut t = Tally(Vec::new());
    t.add(1).add(2).add(3);
    for n in t.0.iter_mut() {
        *n *= 10; // iter_mut yields &mut u32
    }
    println!("{:?}", t.0); // [10, 20, 30]

    let s = String::from("hi");
    let s = s + "!" + "?"; // String + &str moves s in and appends
    println!("{s}"); // hi!?
}

// expect-stdout:
// [10, 20, 30]
// hi!?
