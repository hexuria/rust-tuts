use basics_01_variables::exercises::*;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// Exercise 1

#[test]
fn ex1_mut_version() {
    assert!(close(celsius_to_fahrenheit_mut(21.5), 70.7));
    assert!(close(celsius_to_fahrenheit_mut(0.0), 32.0));
    assert!(close(celsius_to_fahrenheit_mut(100.0), 212.0));
    assert!(close(celsius_to_fahrenheit_mut(-40.0), -40.0));
}

#[test]
fn ex1_shadow_version() {
    assert!(close(celsius_to_fahrenheit_shadow(21.5), 70.7));
    assert!(close(celsius_to_fahrenheit_shadow(0.0), 32.0));
    assert!(close(celsius_to_fahrenheit_shadow(100.0), 212.0));
    assert!(close(celsius_to_fahrenheit_shadow(-40.0), -40.0));
}

// Exercise 2

#[test]
fn ex2_valid_ports() {
    assert_eq!(port_from(" 3000 "), 3000);
    assert_eq!(port_from("3000"), 3000);
    assert_eq!(port_from("\t443\n"), 443);
    assert_eq!(port_from("0"), 0);
    assert_eq!(port_from("65535"), 65535);
}

#[test]
fn ex2_invalid_ports_fall_back() {
    assert_eq!(port_from("http"), 8080);
    assert_eq!(port_from("70000"), 8080); // overflows u16
    assert_eq!(port_from("65536"), 8080);
    assert_eq!(port_from("-1"), 8080);
    assert_eq!(port_from(""), 8080);
    assert_eq!(port_from("   "), 8080);
    assert_eq!(port_from("30 00"), 8080);
}

// Exercise 3

#[test]
fn ex3_min_max() {
    assert_eq!(min_max(&[4, -2, 9, 0]), (-2, 9));
    assert_eq!(min_max(&[7]), (7, 7));
    assert_eq!(min_max(&[3, 3, 3]), (3, 3));
    assert_eq!(min_max(&[-5, -1, -9]), (-9, -1));
    assert_eq!(min_max(&[i32::MAX, i32::MIN]), (i32::MIN, i32::MAX));
}

#[test]
fn ex3_range_label() {
    assert_eq!(range_label(&[4, -2, 9, 0]), "-2..=9");
    assert_eq!(range_label(&[1]), "1..=1");
}

#[test]
fn ex3_sensor_and_value() {
    let r = Reading {
        sensor: "t1",
        value: 21.5,
        unit: "C",
    };
    assert_eq!(sensor_and_value(r), ("t1", 21.5));
}

// Exercise 4
//
// The counter is global, so every check that touches it lives in this one
// test (tests run in parallel threads).

#[test]
fn ex4_retry_with_global_counter() {
    assert_eq!(MAX_RETRIES, 3);
    assert_eq!(total_requests(), 0);

    // On a fresh counter, the third attempt is the first success.
    assert_eq!(send_with_retries(), (true, 3));
    assert_eq!(total_requests(), 3);

    // send() succeeds on calls 3, 6, 9, ... overall.
    assert!(!send()); // call 4
    assert!(!send()); // call 5
    assert!(send()); // call 6
    assert_eq!(total_requests(), 6);

    // Call 7 fails, call 8 fails, call 9 succeeds: 3 attempts again.
    assert_eq!(send_with_retries(), (true, 3));

    // Call 10 fails, then 11 fails, then 12 succeeds on the last allowed try.
    assert!(!send()); // call 10
    assert_eq!(send_with_retries(), (true, 2)); // calls 11, 12
    assert_eq!(total_requests(), 12);
}
