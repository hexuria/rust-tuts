// Lesson section 7: if let, while let, matches! and let-else

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token { Num(i64), Plus, Minus, Eof }

fn main() {
    let t = Token::Num(42);

    // if let: one pattern, optional else
    if let Token::Num(n) = t {
        println!("number {n}");
    } else {
        println!("not a number");
    }

    // while let: loop while the pattern matches
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() { print!("{top} "); }   // 3 2 1
    println!();

    // matches!: pattern test as a bool, guards allowed
    let toks = [Token::Num(1), Token::Plus, Token::Num(2), Token::Eof];
    let ops = toks.iter().filter(|t| matches!(t, Token::Plus | Token::Minus)).count(); // 1
    let even = matches!(t, Token::Num(n) if n % 2 == 0);                         // true
    println!("{ops} {even}");

    // let-else: bind on success, else must diverge; bindings live on after
    fn parse_port(s: &str) -> u16 {
        let Ok(port) = s.parse::<u16>() else {
            return 8080;
        };
        port            // parse_port("3000") == 3000, parse_port("nope") == 8080
    }

    fn first_num(tokens: &[Token]) -> Option<i64> {
        let Some(Token::Num(n)) = tokens.first() else { return None; };
        Some(*n)        // n: &i64, because first() returned Option<&Token>
    }

    assert_eq!(parse_port("3000"), 3000);
    assert_eq!(parse_port("nope"), 8080);
    assert_eq!(first_num(&toks), Some(1));
    assert_eq!(first_num(&[Token::Minus]), None);
}

// expect-stdout:
// number 42
// 3 2 1
// 1 true
