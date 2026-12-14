// Lesson section 4 quiz: pub(super) in network::server reaches network, not the crate root
// expect-error: E0603

mod network {
    pub mod server {
        pub(super) fn port() -> u16 {
            8080
        }
    }

    pub fn port() -> u16 {
        server::port()
    }
}

fn main() {
    println!("{}", network::port());          // call 1
    println!("{}", network::server::port());  // call 2
}
