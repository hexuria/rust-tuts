//! Tests for the extension and sealed traits lesson exercises.
//! `cargo test -p patterns-10-extension` runs them against your `src/exercises.rs`;
//! add `--features solutions` to run them against `src/solutions.rs`.

// These tests call the methods on a `Vec` on purpose.
#[allow(clippy::useless_vec)]
mod ex1 {
    use patterns_10_extension::exercises::ex1::SliceExt;

    #[test]
    fn works_on_vec() {
        let v = vec![10, 20, 30, 40];
        assert_eq!(v.second(), Some(&20));
        assert_eq!(v.count_where(|&x| x > 15), 3);
    }

    #[test]
    fn works_on_arrays() {
        let arr = ["a", "bb", "ccc"];
        assert_eq!(arr.second(), Some(&"bb"));
        assert_eq!(arr.count_where(|s| s.len() >= 2), 2);
    }

    #[test]
    fn works_on_slices_and_short_inputs() {
        let empty: &[u8] = &[];
        assert_eq!(empty.second(), None);
        assert_eq!(empty.count_where(|_| true), 0);
        let v = vec![1, 2, 3];
        assert_eq!(v[..1].second(), None);
        assert_eq!(v[1..].second(), Some(&3));
        assert_eq!(v[..].count_where(|_| false), 0);
    }

    #[test]
    fn works_on_strings_without_copying() {
        let names = vec![String::from("ann"), String::from("bob")];
        let second: Option<&String> = names.second();
        assert!(std::ptr::eq(second.unwrap(), &names[1]));
        assert_eq!(names.count_where(|s| s.starts_with('a')), 1);
    }
}

mod ex2 {
    use patterns_10_extension::exercises::ex2::PairsExt;
    use std::cell::Cell;

    #[test]
    fn readme_example_drops_leftover() {
        let v: Vec<(i32, i32)> = (1..=5).pairs().collect();
        assert_eq!(v, [(1, 2), (3, 4)]);
        let even: Vec<(i32, i32)> = (1..=4).pairs().collect();
        assert_eq!(even, [(1, 2), (3, 4)]);
    }

    #[test]
    fn chains_with_std_adapters() {
        let sums: Vec<i32> = [1, 2, 3, 4]
            .into_iter()
            .pairs()
            .map(|(a, b)| a + b)
            .collect();
        assert_eq!(sums, [3, 7]);
        let n = (0..100).filter(|x| x % 2 == 0).pairs().take(3).count();
        assert_eq!(n, 3);
    }

    #[test]
    fn works_on_boxed_dyn_iterator() {
        let boxed: Box<dyn Iterator<Item = char>> = Box::new("abcd".chars());
        let words: Vec<String> = boxed.pairs().map(|(a, b)| format!("{a}{b}")).collect();
        assert_eq!(words, ["ab", "cd"]);
    }

    #[test]
    fn empty_and_single() {
        assert_eq!(std::iter::empty::<u8>().pairs().next(), None);
        assert_eq!(std::iter::once(1).pairs().next(), None);
    }

    #[test]
    fn is_lazy() {
        let pulled = Cell::new(0);
        let src = (1..=6).inspect(|_| pulled.set(pulled.get() + 1));
        let mut p = src.pairs();
        assert_eq!(pulled.get(), 0, "pairs() must not consume anything");
        assert_eq!(p.next(), Some((1, 2)));
        assert_eq!(pulled.get(), 2, "one pair pulls exactly two items");
    }
}

mod ex3 {
    use patterns_10_extension::exercises::ex3::*;
    use std::collections::HashMap;
    use std::error::Error;

    #[test]
    fn loader_success() {
        let ok = HashMap::from([("width", "80"), ("height", "24")]);
        assert_eq!(size(&ok).unwrap(), (80, 24));
    }

    #[test]
    fn result_context_wraps_the_converted_error() {
        let bad_w = HashMap::from([("width", "8O"), ("height", "24")]);
        let e = size(&bad_w).unwrap_err();
        assert!(matches!(&e, ConfigError::Context { msg, source }
            if msg == "reading width" && matches!(**source, ConfigError::Parse(_))));
        assert_eq!(
            report(&e),
            "reading width: invalid number: invalid digit found in string"
        );
    }

    #[test]
    fn option_context_is_missing() {
        let no_h = HashMap::from([("width", "80")]);
        let e = size(&no_h).unwrap_err();
        assert!(matches!(&e, ConfigError::Missing(k) if k == "height"));
        assert!(e.source().is_none());
        assert_eq!(report(&e), "height is missing");
    }

    #[test]
    fn plain_question_mark_still_works() {
        let bad_h = HashMap::from([("width", "80"), ("height", "")]);
        let e = size(&bad_h).unwrap_err();
        assert!(matches!(e, ConfigError::Parse(_)));
        assert_eq!(
            report(&e),
            "invalid number: cannot parse integer from empty string"
        );
    }

    #[test]
    fn contexts_nest() {
        let nested: Result<(), ConfigError> = Err(ConfigError::Missing("x".into()));
        let e = nested.context("inner").context("outer").unwrap_err();
        assert_eq!(report(&e), "outer: inner: x is missing");
        assert_eq!(e.to_string(), "outer", "Display shows one layer only");
    }

    #[test]
    fn ok_and_some_pass_through() {
        assert_eq!(Ok::<u8, ConfigError>(7).context("unused").unwrap(), 7);
        assert_eq!(Some("v").context("unused").unwrap(), "v");
        let parsed: Result<u8, _> = "300".parse::<u8>();
        let e = parsed.context("reading byte").unwrap_err();
        assert_eq!(
            report(&e),
            "reading byte: invalid number: number too large to fit in target type"
        );
    }
}

mod ex4 {
    use patterns_10_extension::exercises::ex4::codec::{self, Codec};

    #[test]
    fn encode_prefixes_the_name() {
        assert_eq!(codec::encode(&codec::Upper, "hi"), "upper:HI");
        assert_eq!(
            codec::encode(&codec::Rot13, "Hello, World"),
            "rot13:Uryyb, Jbeyq"
        );
        assert_eq!(codec::encode(&codec::Rot13, ""), "rot13:");
    }

    #[test]
    fn rot13_wraps_and_is_its_own_inverse() {
        assert_eq!(
            codec::encode(&codec::Rot13, "xyz XYZ 123"),
            "rot13:klm KLM 123"
        );
        let once = codec::encode(&codec::Rot13, "Round trip!");
        let twice = codec::encode(&codec::Rot13, once.strip_prefix("rot13:").unwrap());
        assert_eq!(twice, "rot13:Round trip!");
    }

    #[test]
    fn all_lists_every_codec() {
        let names: Vec<&str> = codec::all().iter().map(|c| c.name()).collect();
        assert_eq!(names, ["upper", "rot13"]);
    }

    #[test]
    fn boxes_are_codecs() {
        for c in codec::all() {
            // `c` is a Box<dyn Codec>, passed to encode directly.
            let out = codec::encode(&c, "abc");
            assert!(out == "upper:ABC" || out == "rot13:nop", "{out}");
        }
        let boxed = Box::new(codec::Rot13);
        assert_eq!(boxed.name(), "rot13");
        assert_eq!(codec::encode(&boxed, "nop"), "rot13:abc");
    }
}
