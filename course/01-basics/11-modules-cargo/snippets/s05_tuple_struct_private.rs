// Lesson section 5: a tuple struct with a private field has a private constructor
// expect-error: E0603

mod units {
    #[derive(Debug)]
    pub struct Meters(f64);

    impl Meters {
        pub fn new(m: f64) -> Meters {
            Meters(m.max(0.0))
        }
    }
}

fn main() {
    println!("{:?}", units::Meters::new(2.5));
    println!("{:?}", units::Meters(-1.0));
}
