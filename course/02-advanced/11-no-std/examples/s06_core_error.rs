// Lesson section 6: errors in no_std
// PortError (src/port.rs, a no_std crate) implements core::error::Error.
// A std program can walk its source chain and box it with ?.
use advanced_11_no_std::port::parse_port;
use std::error::Error;

fn connect(input: &str) -> Result<u16, Box<dyn Error>> {
    let port = parse_port(input)?; // PortError -> Box<dyn std::error::Error>
    Ok(port)
}

fn main() {
    let err = parse_port("99999").unwrap_err();
    println!("{err}");
    if let Some(cause) = err.source() {
        println!("  caused by: {cause}");
    }
    println!("{:?}", connect("9000"));
    println!("{}", connect("22").unwrap_err());
}

// expect-stdout:
// port is not a number
//   caused by: number too large to fit in target type
// Ok(9000)
// port 22 is reserved
