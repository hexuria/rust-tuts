// expect-error: E0382
// Exercise 1: the starting code. The first call moves `s`.

fn print_len(s: String) { println!("{} has {} bytes", s, s.len()); }

fn main() {
    let s = String::from("ferris");
    print_len(s);
    print_len(s);
}
