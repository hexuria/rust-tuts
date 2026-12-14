// Lesson section 4: Invariants: parse, don't validate

mod pct {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Percentage(u8); // invariant: 0..=100

    #[derive(Debug, PartialEq)]
    pub struct OutOfRange(pub u32);

    impl TryFrom<u32> for Percentage {
        type Error = OutOfRange;
        fn try_from(v: u32) -> Result<Self, OutOfRange> {
            if v <= 100 { Ok(Percentage(v as u8)) } else { Err(OutOfRange(v)) }
        }
    }

    impl Percentage {
        pub const fn get(self) -> u8 {
            self.0
        }
        pub fn of(self, amount: u64) -> u64 {
            amount * self.0 as u64 / 100 // no overflow check needed for the factor
        }
    }
}

use pct::{OutOfRange, Percentage};

fn main() {
    let tip = Percentage::try_from(15).unwrap();
    println!("{} {}", tip.get(), tip.of(2_000)); // 15 300
    let bad: Result<Percentage, _> = 140u32.try_into();
    assert_eq!(bad, Err(OutOfRange(140)));
    println!("ok");
}

// expect-stdout:
// 15 300
// ok
