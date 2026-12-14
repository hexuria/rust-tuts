// Primer: Before the exercises

enum Light {
    Off,
    On(u32),
}

fn run(cmds: &[&str]) -> Result<u32, String> {
    let mut state = Light::Off;
    for cmd in cmds {
        let mut words = cmd.split_whitespace();
        let (verb, arg) = (words.next(), words.next());
        state = match (state, verb, arg) {
            (Light::Off, Some("on"), None) => Light::On(0),
            (Light::On(_), Some("dim"), Some(n)) => {
                let n: u32 = n.parse().map_err(|_| format!("bad level {n}"))?;
                Light::On(n)
            }
            (Light::On(n), Some("report"), None) => return Ok(n),
            _ => return Err(format!("invalid command {cmd:?}")),
        };
    }
    Err("input ended".into())
}

fn main() {
    println!("{:?}", run(&["on", "dim 40", "report"])); // Ok(40)
    println!("{:?}", run(&["dim 40"])); // Err("invalid command \"dim 40\"")
    println!("{:?}", run(&["on", "dim x"])); // Err("bad level x")
    println!("{:?}", run(&["on"])); // Err("input ended")
}

// expect-stdout:
// Ok(40)
// Err("invalid command \"dim 40\"")
// Err("bad level x")
// Err("input ended")
