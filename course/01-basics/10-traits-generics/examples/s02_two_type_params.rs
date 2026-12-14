// Lesson section 2: two type parameters, and a method with its own

#[derive(Debug)]
struct Pair<X, Y> {
    left: X,
    right: Y,
}

impl<X, Y> Pair<X, Y> {
    // `mixup` takes a Pair with possibly different types X2, Y2
    fn mixup<X2, Y2>(self, other: Pair<X2, Y2>) -> Pair<X, Y2> {
        Pair { left: self.left, right: other.right }
    }
}

fn main() {
    let p1 = Pair { left: 5, right: 10.4 };      // Pair<i32, f64>
    let p2 = Pair { left: "Hello", right: 'c' };  // Pair<&str, char>
    let p3 = p1.mixup(p2);                        // Pair<i32, char>
    println!("{p3:?}");                           // Pair { left: 5, right: 'c' }
}

// expect-stdout:
// Pair { left: 5, right: 'c' }
