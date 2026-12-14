// Lesson section 6: Destructuring in `let`

fn main() {
    struct Point { x: i32, y: i32, z: i32 }

    let (a, mut b) = (10, 20);          // only b is mutable
    b += a;                                // b == 30

    let ((c, d), e) = ((1, 2.5), 'z');   // nested

    let p = Point { x: 1, y: 2, z: 3 };
    let Point { x: px, y, .. } = p;     // rename x to px, y shorthand, ignore the rest

    let [first, .., last] = [1, 2, 3, 4, 5];  // array/slice-style pattern
    println!("{b} {c} {d} {e} {px} {y} {first} {last}");   // 30 1 2.5 z 1 2 1 5
}

// expect-stdout:
// 30 1 2.5 z 1 2 1 5
