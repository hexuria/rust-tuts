// Lesson section 2: generic enums, Option and Result included

// The standard library defines these two (shown in a module so they don't clash):
mod std_like {
    #[allow(dead_code)]
    pub enum Option<T> {
        Some(T),
        None,
    }

    #[allow(dead_code)]
    pub enum Result<T, E> {
        Ok(T),
        Err(E),
    }
}

// Your own generic enum works the same way.
#[derive(Debug)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L, R> Either<L, R> {
    fn is_left(&self) -> bool {
        matches!(self, Either::Left(_))
    }

    fn flip(self) -> Either<R, L> {
        match self {
            Either::Left(l) => Either::Right(l),
            Either::Right(r) => Either::Left(r),
        }
    }
}

fn main() {
    let _mine: std_like::Option<u8> = std_like::Option::Some(1);
    let _res: std_like::Result<u8, String> = std_like::Result::Err("no".to_string());

    let a: Either<i32, &str> = Either::Left(7);
    let b: Either<i32, &str> = Either::Right("seven");
    println!("{} {}", a.is_left(), b.is_left());   // true false
    println!("{:?}", a.flip());                     // Right(7)
}

// expect-stdout:
// true false
// Right(7)
