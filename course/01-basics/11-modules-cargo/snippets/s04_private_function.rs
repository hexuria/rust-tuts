// Lesson section 4: calling a private function from outside its module
// expect-error: E0603

mod network {
    pub fn connect() -> String {
        format!("connected via {}", handshake())
    }

    fn handshake() -> &'static str {
        "tls"
    }
}

fn main() {
    println!("{}", network::connect());
    println!("{}", network::handshake());
}
