// Overview section 2: Traits and generics (exercise solution)

use std::ops::Add;
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vec2 { x: f64, y: f64 }
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 { Vec2 { x: self.x + o.x, y: self.y + o.y } }
}
fn total<T>(items: &[T]) -> T where T: Add<Output = T> + Copy + Default {
    items.iter().fold(T::default(), |acc, &x| acc + x)
}
fn main() {
    let s = total(&[Vec2 { x: 1.0, y: 2.0 }, Vec2 { x: 3.0, y: 4.0 }]);
    assert_eq!(s, Vec2 { x: 4.0, y: 6.0 });
    println!("ok");
}

// expect-stdout:
// ok
