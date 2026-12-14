// Lesson section 5 pitfalls: truncating by chars, and case changes that change the length

fn main() {
    let name = "Zoë Ångström";
    let short: String = name.chars().take(5).collect();   // safe at any length
    println!("{short}");                                   // Zoë Å
    println!("{:?}", name.get(..6));                      // None: byte 6 is inside 'Å'
    println!("{} -> {}", "ß", "ß".to_uppercase());        // ß -> SS
}

// expect-stdout:
// Zoë Å
// None
// ß -> SS
