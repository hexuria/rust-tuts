// Lesson section 2 quiz: `mod` declares a new module, it does not import an existing one
// expect-error: E0583

mod config {
    pub fn port() -> u16 {
        8080
    }
}

mod server {
    mod config; // looks for server/config.rs, does not find crate::config

    pub fn start() -> u16 {
        config::port()
    }
}

fn main() {
    println!("{}", server::start());
}
