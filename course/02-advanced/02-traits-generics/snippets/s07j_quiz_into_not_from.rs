// Lesson section 7: Operator and conversion traits (quiz)
// expect-error: E0308

struct Celsius(f64);
struct Fahrenheit(f64);

impl Into<Fahrenheit> for Celsius {
    fn into(self) -> Fahrenheit {
        Fahrenheit(self.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let f: Fahrenheit = Celsius(100.0).into(); // fine
    let g = Fahrenheit::from(Celsius(0.0));
    println!("{} {}", f.0, g.0);
}
