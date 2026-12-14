// Lesson section 7: Operator and conversion traits

#[derive(Debug, Default)]
enum Level {
    Low,
    #[default]
    Medium,
    High,
}

#[derive(Debug, Default)]
struct Settings {
    retries: u8,
    name: String,
    level: Level,
}

fn main() {
    let s = Settings::default();
    println!("{:?}", s); // Settings { retries: 0, name: "", level: Medium }
    let medium = matches!(s.level, Level::Medium);
    println!("{} {} {medium} {:?}", s.retries, s.name.len(), [Level::Low, Level::High]);
    // 0 0 true [Low, High]
}

// expect-stdout:
// Settings { retries: 0, name: "", level: Medium }
// 0 0 true [Low, High]
