// Lesson section 2: Type safety: units, IDs and argument mix-ups

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

fn set_altitude(target: Meters) -> String {
    format!("climbing to {:.1} m", target.0)
}

fn main() {
    let cruise = Feet(35_000.0);
    // The conversion is explicit and lives in exactly one place.
    println!("{}", set_altitude(cruise.into())); // climbing to 10668.0 m
}

// expect-stdout:
// climbing to 10668.0 m
