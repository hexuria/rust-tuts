// Exercise 1: Stop moving (solution as a runnable program)

fn print_len(s: &str) { println!("{} has {} bytes", s, s.len()); }

fn main() {
    let s = String::from("ferris");
    print_len(&s);   // &String coerces to &str
    print_len(&s);   // ferris has 6 bytes (twice)
}

// expect-stdout:
// ferris has 6 bytes
// ferris has 6 bytes
