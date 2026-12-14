// Lesson section 2: Struct layout: repr(Rust), repr(C), packed and align

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
enum Level {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
}

impl TryFrom<u8> for Level {
    type Error = u8;
    fn try_from(b: u8) -> Result<Level, u8> {
        Ok(match b {
            0 => Level::Trace,
            1 => Level::Debug,
            2 => Level::Info,
            3 => Level::Warn,
            4 => Level::Error,
            other => return Err(other),
        })
    }
}

#[repr(transparent)]
struct Meters(f64);

fn as_f64s(m: &[Meters]) -> &[f64] {
    // SAFETY: Meters is repr(transparent) over f64, so [Meters] and [f64]
    // have the same layout, and the lifetime is carried over.
    unsafe { std::slice::from_raw_parts(m.as_ptr().cast::<f64>(), m.len()) }
}

fn main() {
    println!("{}", size_of::<Level>());
    println!("{}", Level::Warn as u8);
    println!("{:?}", Level::try_from(4));
    println!("{:?}", Level::try_from(9));

    println!("{} {}", size_of::<Meters>(), align_of::<Meters>());
    let legs = [Meters(1.5), Meters(2.0), Meters(0.25)];
    println!("{}", as_f64s(&legs).iter().sum::<f64>());
}

// expect-stdout:
// 1
// 3
// Ok(Error)
// Err(9)
// 8 8
// 3.75
