//! Exercises for the extension and sealed traits lesson. Replace every `todo!()`.
//!
//! Check your work with `cargo test -p patterns-10-extension`.
//! Reference solutions: `src/solutions.rs` (`cargo test -p patterns-10-extension --features solutions`).

/// Exercise 1: a slice extension.
pub mod ex1 {
    /// Extra methods for every slice, `Vec` and array.
    pub trait SliceExt<T> {
        /// The second element, if there is one.
        fn second(&self) -> Option<&T>;
        /// How many elements satisfy `pred`.
        fn count_where<F: Fn(&T) -> bool>(&self, pred: F) -> usize;
    }

    impl<T> SliceExt<T> for [T] {
        fn second(&self) -> Option<&T> {
            todo!()
        }
        fn count_where<F: Fn(&T) -> bool>(&self, pred: F) -> usize {
            let _ = pred;
            todo!()
        }
    }
}

/// Exercise 2: an iterator adapter with a blanket impl.
pub mod ex2 {
    /// Adapter returned by `pairs`: consecutive non-overlapping pairs.
    pub struct Pairs<I> {
        iter: I,
    }

    impl<I: Iterator> Iterator for Pairs<I> {
        type Item = (I::Item, I::Item);
        fn next(&mut self) -> Option<Self::Item> {
            let _ = &mut self.iter;
            todo!("take two items, or stop")
        }
    }

    pub trait PairsExt: Iterator {
        /// `(1..=5).pairs()` yields `(1, 2), (3, 4)`; a leftover last element is dropped.
        fn pairs(self) -> Pairs<Self>
        where
            Self: Sized,
        {
            let _ = self;
            todo!("return the adapter without consuming anything")
        }
    }

    impl<I: Iterator + ?Sized> PairsExt for I {}
}

/// Exercise 3: context for your own error enum.
pub mod ex3 {
    use std::collections::HashMap;
    use std::error::Error;
    use std::fmt;
    use std::num::ParseIntError;

    #[derive(Debug)]
    pub enum ConfigError {
        Parse(ParseIntError),
        Missing(String),
        Context {
            msg: String,
            source: Box<ConfigError>,
        },
    }

    /// One layer only: the cause is reached through `Error::source`.
    impl fmt::Display for ConfigError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                ConfigError::Parse(_) => f.write_str("invalid number"),
                ConfigError::Missing(key) => write!(f, "{key} is missing"),
                ConfigError::Context { msg, .. } => f.write_str(msg),
            }
        }
    }

    impl Error for ConfigError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            todo!("link each variant to its cause, if it has one")
        }
    }

    impl From<ParseIntError> for ConfigError {
        fn from(e: ParseIntError) -> Self {
            ConfigError::Parse(e)
        }
    }

    /// The whole chain on one line: `"outer: inner: root"`.
    pub fn report(e: &dyn Error) -> String {
        let _ = e;
        todo!("walk the source() chain")
    }

    pub trait Context<T> {
        /// On `Result`: wrap the error in `ConfigError::Context`.
        /// On `Option`: turn `None` into `ConfigError::Missing(msg)`.
        fn context(self, msg: &str) -> Result<T, ConfigError>;
    }

    impl<T, E: Into<ConfigError>> Context<T> for Result<T, E> {
        fn context(self, msg: &str) -> Result<T, ConfigError> {
            let _ = (self.map(|_| ()).map_err(Into::into), msg);
            todo!("wrap the converted error in ConfigError::Context")
        }
    }

    impl<T> Context<T> for Option<T> {
        fn context(self, msg: &str) -> Result<T, ConfigError> {
            let _ = (self, msg);
            todo!("None becomes ConfigError::Missing")
        }
    }

    /// The config loader from the README (given): uses `.context()` and plain `?`.
    pub fn size(cfg: &HashMap<&str, &str>) -> Result<(u32, u32), ConfigError> {
        let w = cfg.get("width").context("width")?;
        let w: u32 = w.parse().context("reading width")?;
        let h: u32 = cfg.get("height").context("height")?.parse()?;
        Ok((w, h))
    }
}

/// Exercise 4: a sealed codec with a sealed hook.
pub mod ex4 {
    pub mod codec {
        mod private {
            pub trait Sealed {}
            pub struct Token;
        }

        /// A text codec. This trait is sealed: only `Upper`, `Rot13` and boxes of
        /// codecs implement it, and `encode_raw` can only be called from this module.
        ///
        /// Outside code cannot add a codec (E0277: `Reverse: Sealed` is not satisfied;
        /// it also cannot write `encode_raw`, E0046, because it cannot name the token type):
        ///
        /// ```compile_fail
        /// use patterns_10_extension::exercises::ex4::codec::Codec;
        /// struct Reverse;
        /// impl Codec for Reverse {
        ///     fn name(&self) -> &'static str { "reverse" }
        /// }
        /// ```
        ///
        /// nor call the raw hook (the token type cannot be named):
        ///
        /// ```compile_fail
        /// use patterns_10_extension::exercises::ex4::codec::{self, Codec};
        /// let s = codec::Upper.encode_raw("hi", codec::private::Token);
        /// ```
        ///
        /// but it can use every codec:
        ///
        /// ```
        /// use patterns_10_extension::exercises::ex4::codec;
        /// let _all: fn() -> Vec<Box<dyn codec::Codec>> = codec::all;
        /// ```
        pub trait Codec: private::Sealed {
            fn name(&self) -> &'static str;
            fn encode_raw(&self, input: &str, _: private::Token) -> String;
        }

        pub struct Upper;
        pub struct Rot13;

        impl private::Sealed for Upper {}
        impl private::Sealed for Rot13 {}
        impl<C: Codec + ?Sized> private::Sealed for Box<C> {}

        impl Codec for Upper {
            fn name(&self) -> &'static str {
                "upper"
            }
            fn encode_raw(&self, input: &str, _: private::Token) -> String {
                let _ = input;
                todo!()
            }
        }

        impl Codec for Rot13 {
            fn name(&self) -> &'static str {
                "rot13"
            }
            fn encode_raw(&self, input: &str, _: private::Token) -> String {
                let _ = input;
                todo!("rotate ASCII letters by 13, keep everything else")
            }
        }

        // Forwarding impl: only this module can write it, because it names Token.
        impl<C: Codec + ?Sized> Codec for Box<C> {
            fn name(&self) -> &'static str {
                todo!("forward to the boxed codec")
            }
            fn encode_raw(&self, input: &str, t: private::Token) -> String {
                let _ = (input, t);
                todo!("forward to the boxed codec")
            }
        }

        /// The only way to encode from outside: `"<name>:<encoded>"`.
        pub fn encode<C: Codec + ?Sized>(c: &C, input: &str) -> String {
            let _ = (c, input);
            todo!()
        }

        /// Every codec, boxed: `[Upper, Rot13]`.
        pub fn all() -> Vec<Box<dyn Codec>> {
            todo!()
        }
    }
}
