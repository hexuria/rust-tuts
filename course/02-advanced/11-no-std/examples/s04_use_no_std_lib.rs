// Lesson section 4: a no_std library used from an ordinary std program
// The library (src/port.rs) is #![no_std]; this example is a normal std binary.
use advanced_11_no_std::port::{PortError, parse_port};

fn main() {
    for input in [" 8080 ", "80", "http", ""] {
        match parse_port(input) {
            Ok(port) => println!("{input:?} -> {port}"),
            Err(e) => println!("{input:?} -> error: {e}"),
        }
    }
    assert_eq!(parse_port("443"), Err(PortError::Reserved(443)));
}

// expect-stdout:
// " 8080 " -> 8080
// "80" -> error: port 80 is reserved
// "http" -> error: port is not a number
// "" -> error: empty port
