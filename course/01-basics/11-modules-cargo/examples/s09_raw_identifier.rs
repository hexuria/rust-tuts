// Lesson section 9: Workspaces, commands and editions (a keyword reserved by an edition, used as a raw identifier)

fn r#gen(seed: u32) -> u32 {
    seed * 31 % 100
}

fn main() {
    let r#gen = r#gen(7);
    println!("{}", r#gen); // 17
}

// expect-stdout:
// 17
