// Lesson section 3: Reborrowing

fn bump(n: &mut i32) { *n += 1; }

fn main() {
    let mut n = 0;
    let r = &mut n;
    bump(r);              // implicitly bump(&mut *r)
    bump(r);              // r still usable
    let r3 = &mut *r;     // explicit reborrow: r is frozen while r3 is live
    *r3 += 10;            // last use of r3
    *r += 1;              // r is back
    println!("{n}");      // 13
}

// expect-stdout:
// 13
