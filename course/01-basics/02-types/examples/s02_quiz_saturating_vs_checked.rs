// Lesson section 2: Overflow: debug vs release, and saying what you mean (quiz)

fn main() {
    let hp: u32 = 5;
    let dmg: u32 = 8;
    println!("{} {:?}", hp.saturating_sub(dmg), hp.checked_sub(dmg));
}

// expect-stdout:
// 0 None
