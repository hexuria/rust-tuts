// Lesson section 3: Repetition

macro_rules! addr {
    ($host:literal $(: $port:literal)?) => {
        format!("{}:{}", $host, [80u16 $(, $port)?].last().unwrap())
    };
}
fn main() {
    assert_eq!(addr!("example.org"), "example.org:80");
    assert_eq!(addr!("localhost": 8080), "localhost:8080");
}
