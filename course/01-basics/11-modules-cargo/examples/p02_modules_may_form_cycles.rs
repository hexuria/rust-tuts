// Primer: Why Rust does it this way
// expect-stdout:
// ping 3 -> pong 2 -> ping 1 -> pong 0 -> done

mod ping {
    pub fn ping(n: u32) -> String {
        if n == 0 { "done".to_string() } else { format!("ping {n} -> {}", crate::pong::pong(n - 1)) }
    }
}

mod pong {
    pub fn pong(n: u32) -> String {
        if n == 0 { "pong 0 -> done".to_string() } else { format!("pong {n} -> {}", super::ping::ping(n - 1)) }
    }
}

fn main() {
    println!("{}", ping::ping(3)); // ping 3 -> pong 2 -> ping 1 -> pong 0 -> done
}
