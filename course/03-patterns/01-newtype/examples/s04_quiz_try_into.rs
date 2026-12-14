// Lesson section 4: Invariants: parse, don't validate

mod pct {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Percentage(u8);
    #[derive(Debug, PartialEq)]
    pub struct OutOfRange(pub u32);
    impl TryFrom<u32> for Percentage {
        type Error = OutOfRange;
        fn try_from(v: u32) -> Result<Self, OutOfRange> {
            if v <= 100 { Ok(Percentage(v as u8)) } else { Err(OutOfRange(v)) }
        }
    }
    impl Percentage {
        pub fn of(self, amount: u64) -> u64 { amount * self.0 as u64 / 100 }
    }
}
use pct::Percentage;

fn main() {
    let a = Percentage::try_from(40u32).map(|p| p.of(250));
    let b: Result<Percentage, _> = 250u32.try_into();
    println!("{a:?} {b:?}");
}

// expect-stdout:
// Ok(100) Err(OutOfRange(250))
