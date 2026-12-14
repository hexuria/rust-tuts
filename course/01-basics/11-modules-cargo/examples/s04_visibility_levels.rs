// Lesson section 4: Visibility: private by default, pub and its restricted forms

mod network {
    pub fn connect() -> String {
        format!("connected via {}", handshake())
    }

    fn handshake() -> &'static str {             // private: network and its descendants
        "tls"
    }

    pub mod server {
        pub(crate) fn start() -> &'static str {  // the whole crate
            "server up"
        }

        pub(super) fn port() -> u16 {            // network and its descendants
            8080
        }

        pub(in crate::network) fn token() -> &'static str { // same scope as pub(super) here
            "t0k3n"
        }

        pub fn status() -> String {
            // a child may use its ancestors' private items
            format!("{} on {}", super::handshake(), port())
        }
    }

    pub fn describe() -> String {
        format!("port {}, token {}", server::port(), server::token())
    }
}

fn main() {
    println!("{}", network::connect());        // connected via tls
    println!("{}", network::server::start());  // server up
    println!("{}", network::server::status()); // tls on 8080
    println!("{}", network::describe());       // port 8080, token t0k3n
}

// expect-stdout:
// connected via tls
// server up
// tls on 8080
// port 8080, token t0k3n
