//! Section 1: `#[test]` and the assert macros.

/// Adds two numbers.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// A point on a grid.
#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Mirrors a point in the y axis.
pub fn mirror(p: Point) -> Point {
    Point { x: -p.x, y: p.y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn add_is_commutative() {
        let (a, b) = (3, 5);
        assert!(
            add(a, b) == add(b, a),
            "add({a}, {b}) should equal add({b}, {a})"
        );
    }

    #[test]
    fn mirror_flips_x_only() {
        let p = mirror(Point { x: 3, y: 4 });
        assert_eq!(p, Point { x: -3, y: 4 }, "mirror gave {p:?}");
        assert_ne!(p.x, 3);
    }

    #[test]
    fn prints_progress() {
        // Captured: you only see this with `-- --nocapture` or `-- --show-output`.
        println!("checking add with negative numbers");
        assert_eq!(add(-2, -3), -5);
    }
}
