// Lesson section 1: Why Rust needs builders

fn window(title: &str, width: u32, height: u32, resizable: bool, decorated: bool) -> String {
    format!("{title}: {width}x{height} resizable={resizable} decorated={decorated}")
}

fn main() {
    println!("{}", window("Editor", 600, 800, true, false));
}

// expect-stdout:
// Editor: 600x800 resizable=true decorated=false
