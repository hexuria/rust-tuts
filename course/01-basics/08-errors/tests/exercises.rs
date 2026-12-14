use basics_08_errors::exercises::*;
use std::error::Error;

// Exercise 1
#[test]
fn ex1_three_words() {
    assert_eq!(middle_name("John Ronald Tolkien"), Some("Ronald"));
    assert_eq!(middle_name("  a   b\tc  "), Some("b"));
}

#[test]
fn ex1_wrong_word_count() {
    assert_eq!(middle_name("Ada Lovelace"), None);
    assert_eq!(middle_name("a b c d"), None);
    assert_eq!(middle_name("Cher"), None);
    assert_eq!(middle_name(""), None);
    assert_eq!(middle_name("   "), None);
}

// Exercise 2
#[test]
fn ex2_ok() {
    assert_eq!(parse_kv(" retries = 3 "), Ok(("retries".to_string(), 3)));
    assert_eq!(parse_kv("x=-7"), Ok(("x".to_string(), -7)));
}

#[test]
fn ex2_splits_at_first_equals() {
    // "a=b=1": key "a", value "b=1", which is not a number
    assert!(parse_kv("a=b=1").is_err());
}

#[test]
fn ex2_errors() {
    for line in [
        "retries",
        "",
        "= 3",
        "   =3",
        "retries=",
        "retries=x",
        "n=99999999999",
    ] {
        let err = parse_kv(line).unwrap_err();
        assert!(!err.is_empty(), "empty message for {line:?}");
    }
}

#[test]
fn ex2_bad_value_names_the_key() {
    let err = parse_kv("retries=x").unwrap_err();
    assert!(
        err.contains("retries"),
        "message {err:?} should name the key"
    );
}

// Exercise 3
#[test]
fn ex3_ok() {
    assert_eq!(parse_rgb("#ff8000").unwrap(), (255, 128, 0));
    assert_eq!(parse_rgb("#000000").unwrap(), (0, 0, 0));
    assert_eq!(parse_rgb("#FFffFF").unwrap(), (255, 255, 255));
}

#[test]
fn ex3_missing_hash() {
    assert!(matches!(parse_rgb("ff8000"), Err(ColorError::MissingHash)));
    assert!(matches!(parse_rgb(""), Err(ColorError::MissingHash)));
}

#[test]
fn ex3_wrong_length() {
    assert!(matches!(parse_rgb("#fff"), Err(ColorError::WrongLength(3))));
    assert!(matches!(
        parse_rgb("#ff80001"),
        Err(ColorError::WrongLength(7))
    ));
    assert!(matches!(parse_rgb("#"), Err(ColorError::WrongLength(0))));
}

#[test]
fn ex3_non_ascii_does_not_panic() {
    // 6 bytes but 3 chars: must be rejected before slicing
    assert!(matches!(parse_rgb("#ééé"), Err(ColorError::WrongLength(3))));
}

#[test]
fn ex3_bad_hex_has_a_source() {
    let err = parse_rgb("#gg0000").unwrap_err();
    assert!(matches!(err, ColorError::BadHex(_)));
    assert_eq!(
        err.source().map(|s| s.to_string()),
        Some("invalid digit found in string".to_string())
    );
}

#[test]
fn ex3_display_and_sources() {
    let wrong = ColorError::WrongLength(3);
    assert!(wrong.to_string().contains('3'));
    assert!(wrong.source().is_none());
    assert!(!ColorError::MissingHash.to_string().is_empty());
    assert!(ColorError::MissingHash.source().is_none());
}

#[test]
fn ex3_from_parse_int_error() {
    let e = u8::from_str_radix("zz", 16).unwrap_err();
    assert!(matches!(ColorError::from(e), ColorError::BadHex(_)));
}

// Exercise 4
#[test]
fn ex4_sums() {
    assert_eq!(sum_lines("1\n2\n\n3\n").unwrap(), 6);
    assert_eq!(sum_lines("10\n20").unwrap(), 30);
    assert_eq!(sum_lines("  5 \n\t\n-2").unwrap(), 3);
    assert_eq!(sum_lines("").unwrap(), 0);
}

#[test]
fn ex4_reports_the_line_number() {
    let err = sum_lines("1\ntwo\n3").unwrap_err().to_string();
    assert_eq!(err, "line 2: invalid digit found in string");
}

#[test]
fn ex4_blank_lines_count_for_numbering() {
    let err = sum_lines("1\n\n\nx").unwrap_err().to_string();
    assert!(err.starts_with("line 4:"), "got {err:?}");
}

#[test]
fn ex4_first_bad_line_wins() {
    let err = sum_lines("x\ny").unwrap_err().to_string();
    assert!(err.starts_with("line 1:"), "got {err:?}");
}
