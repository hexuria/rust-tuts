// Lesson section 2: Type safety: units, IDs and argument mix-ups
// expect-error: E0308

#[derive(Debug, Clone, Copy)]
struct Meters(f64);
#[derive(Debug, Clone, Copy)]
struct Feet(f64);

fn set_altitude(target: Meters) -> String {
    format!("climbing to {:.1} m", target.0)
}

fn main() {
    let cruise = Feet(35_000.0);
    println!("{}", set_altitude(cruise));
}
