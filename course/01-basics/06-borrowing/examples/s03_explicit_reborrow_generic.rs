// Lesson section 3: `&mut *r` reborrows explicitly, so `r` is usable afterwards

fn takes<T>(_: T) {}

fn main() {
    let mut n = 1;
    let r = &mut n;
    takes(&mut *r);  // explicit reborrow
    *r += 1;         // fine
    println!("{n}"); // 2
}

// expect-stdout:
// 2
