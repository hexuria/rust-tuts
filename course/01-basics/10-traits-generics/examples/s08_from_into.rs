// Lesson section 8: From and Into

#[derive(Debug)]
struct Celsius(f64);

#[derive(Debug)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let boiling = Fahrenheit::from(Celsius(100.0));
    println!("{boiling:?}");                       // Fahrenheit(212.0)

    // Into comes for free: std has `impl<T, U: From<T>> Into<U> for T`.
    let freezing: Fahrenheit = Celsius(0.0).into();
    println!("{freezing:?}");                      // Fahrenheit(32.0)
    println!("{}", boiling.0 - freezing.0);        // 180

    // The same pair of traits all over std:
    let s = String::from("hi");
    let t: String = "hi".into();
    let wide = i64::from(7i32);                    // lossless widening
    let n: u32 = b'A'.into();                      // u8 -> u32
    let v: Vec<u8> = "abc".into();
    println!("{s} {t} {wide} {n} {v:?}");          // hi hi 7 65 [97, 98, 99]
}

// expect-stdout:
// Fahrenheit(212.0)
// Fahrenheit(32.0)
// 180
// hi hi 7 65 [97, 98, 99]
