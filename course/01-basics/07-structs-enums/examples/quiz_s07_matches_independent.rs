// Lesson section 7 quiz: each matches! is self-contained

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token { Num(i64), Plus }

fn main() {
    let t = Token::Num(42);
    println!("{}", matches!(t, Token::Num(n) if n > 50) || matches!(t, Token::Num(_)));
    let _ = Token::Plus;
}

// expect-stdout:
// true
