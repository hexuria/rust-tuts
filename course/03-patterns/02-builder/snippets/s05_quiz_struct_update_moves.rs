// Lesson section 5: The alternative: config structs with `Default`
// expect-error: E0382

#[derive(Debug, Clone)]
struct Cfg { host: String, port: u16 }

fn main() {
    let prod = Cfg { host: "0.0.0.0".into(), port: 80 };
    let staging = Cfg { port: 9090, ..prod };
    println!("{} {}", prod.port, staging.port);
    println!("{}", prod.host);
}
