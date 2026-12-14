// Exercise 1: the newtypes keep units apart
// expect-error: E0308

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Fahrenheit(f64);

fn main() {
    println!("{}", Celsius(1.0) == Fahrenheit(1.0));
}
