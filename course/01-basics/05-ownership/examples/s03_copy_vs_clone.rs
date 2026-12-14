// Lesson section 3: Copy vs Clone

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point { x: i32, y: i32 }   // all fields Copy, so the derive is allowed

fn main() {
    let p = Point { x: 1, y: 2 };
    let q = p;                      // copied, not moved
    println!("{:?} {:?}", p, q);    // both usable

    let t = (1, 'c', true);          // (i32, char, bool) is Copy
    let t2 = t;
    println!("{t:?} {t2:?}");

    let g = String::from("own");
    let r: &String = &g;
    let r2 = r;                     // &T is Copy: r and r2 both usable
    let g2 = g.clone();             // explicit deep copy: new heap buffer
    println!("{r} {r2} {g2}");
}

// expect-stdout:
// Point { x: 1, y: 2 } Point { x: 1, y: 2 }
// (1, 'c', true) (1, 'c', true)
// own own own
