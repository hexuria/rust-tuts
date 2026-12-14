// Lesson section 6: derived ordering follows declaration order

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Debug, PartialEq, PartialOrd)]
struct Reading {
    sensor: u8,
    value: f64,                    // f64 is PartialOrd, so PartialOrd derives; Ord would not
}

fn main() {
    println!("{}", Size::Small < Size::Large);                      // true: earlier variant is smaller
    println!("{:?}", [Size::Large, Size::Small, Size::Medium].iter().max()); // Some(Large)

    let r1 = Reading { sensor: 1, value: 99.0 };
    let r2 = Reading { sensor: 2, value: 0.5 };
    println!("{}", r1 < r2);                                         // true: sensor is compared first

    let nan = Reading { sensor: 1, value: f64::NAN };
    println!("{:?}", r1.partial_cmp(&nan));                          // None: NaN can't be ordered
}

// expect-stdout:
// true
// Some(Large)
// true
// None
