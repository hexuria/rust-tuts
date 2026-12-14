// Overview section 12: Testing and documentation (exercise solution: a table-driven test)

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_years() {
        let cases = [(2024, true), (2023, false), (1900, false), (2000, true)];
        for (year, expected) in cases {
            assert_eq!(is_leap(year), expected, "is_leap({year})");
        }
    }
}

fn main() {
    for year in [2024, 2023, 1900, 2000] {
        println!("{year}: {}", is_leap(year));
    }
}

// expect-stdout:
// 2024: true
// 2023: false
// 1900: false
// 2000: true
