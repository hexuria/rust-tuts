// Primer: Before the exercises
// expect-error: E0716
struct Tally(Vec<u32>);

impl Tally {
    fn new() -> Self {
        Tally(Vec::new())
    }
    fn add(&mut self, n: u32) -> &mut Self {
        self.0.push(n);
        self
    }
}

fn main() {
    // The Tally is a temporary, freed at the end of this statement
    let t = Tally::new().add(1).add(2);
    println!("{}", t.0.len());
}
