// Lesson section 4 pitfall: an integer can't be cast to an enum
// expect-error: E0605

#[derive(Debug, Clone, Copy)]
enum Color { Red = 1, Green = 2 }

fn main() {
    let r = Color::Red as u8;    // fine: enum to integer
    let c = 2u8 as Color;        // error[E0605]: non-primitive cast
    println!("{r} {c:?} {:?}", Color::Green);
}
