// Overview section 7: Structs, enums and match (exercise solution, with the Rect it extends)

struct Rect { w: u32, h: u32 }

impl Rect {
    fn can_hold(&self, other: &Rect) -> bool {
        self.w >= other.w && self.h >= other.h
    }
}

fn main() {
    let big = Rect { w: 8, h: 7 };
    let small = Rect { w: 5, h: 1 };
    let tall = Rect { w: 1, h: 9 };
    println!("{} {} {}", big.can_hold(&small), small.can_hold(&big), big.can_hold(&tall));   // true false false
}

// expect-stdout:
// true false false
