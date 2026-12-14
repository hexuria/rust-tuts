// Lesson section 3: the newtype pattern

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct UserId(u64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

impl std::ops::Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}

// Implementing a foreign trait (Display) for a foreign type (Vec) via a wrapper:
struct Lines(Vec<String>);
impl std::fmt::Display for Lines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    println!("{:?}", Meters(1.5) + Meters(2.0)); // Meters(3.5)
    println!("{}", Lines(vec!["a".into(), "b".into()])); // [a, b]
    println!("{:?}", UserId(7));
}

// expect-stdout:
// Meters(3.5)
// [a, b]
// UserId(7)
