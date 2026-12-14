use basics_07_structs_enums::exercises::*;

// Exercise 1
#[test]
fn ex1_boiling_and_freezing() {
    assert_eq!(Celsius(100.0).to_fahrenheit(), Fahrenheit(212.0));
    assert_eq!(Celsius(0.0).to_fahrenheit(), Fahrenheit(32.0));
    assert_eq!(Fahrenheit(32.0).to_celsius(), Celsius(0.0));
    assert_eq!(Fahrenheit(212.0).to_celsius(), Celsius(100.0));
}

#[test]
fn ex1_minus_forty_is_the_same() {
    assert_eq!(Celsius(-40.0).to_fahrenheit(), Fahrenheit(-40.0));
}

#[test]
fn ex1_debug_output() {
    assert_eq!(
        format!("{:?}", Celsius(100.0).to_fahrenheit()),
        "Fahrenheit(212.0)"
    );
}

#[test]
fn ex1_round_trip() {
    let c = Celsius(37.5);
    let back = c.to_fahrenheit().to_celsius();
    assert!((back.0 - c.0).abs() < 1e-9);
}

// Exercise 2
#[test]
fn ex2_cycle() {
    assert_eq!(Light::Red.next(), Light::Green);
    assert_eq!(Light::Green.next(), Light::Yellow);
    assert_eq!(Light::Yellow.next(), Light::Red);
}

#[test]
fn ex2_seconds() {
    assert_eq!(Light::Red.seconds(), 30);
    assert_eq!(Light::Green.seconds(), 25);
    assert_eq!(Light::Yellow.seconds(), 5);
}

#[test]
fn ex2_four_steps_from_red() {
    let mut l = Light::Red;
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.push(format!("{:?}({})", l, l.seconds()));
        l = l.next();
    }
    assert_eq!(seen.join(" "), "Red(30) Green(25) Yellow(5) Red(30)");
}

// Exercise 3
#[test]
fn ex3_go_all_spellings() {
    for (input, dir) in [
        ("go n", Direction::North),
        ("go north", Direction::North),
        ("go s", Direction::South),
        ("go south", Direction::South),
        ("go e", Direction::East),
        ("go east", Direction::East),
        ("go w", Direction::West),
        ("go west", Direction::West),
    ] {
        assert_eq!(parse(input), Some(Command::Go(dir)), "input {input:?}");
    }
}

#[test]
fn ex3_take() {
    assert_eq!(
        parse("take rusty key"),
        Some(Command::Take("rusty key".into()))
    );
    assert_eq!(parse("take lamp"), Some(Command::Take("lamp".into())));
    assert_eq!(
        parse("  take   old    map "),
        Some(Command::Take("old map".into()))
    );
}

#[test]
fn ex3_look_and_quit() {
    assert_eq!(parse("look"), Some(Command::Look));
    assert_eq!(parse("l"), Some(Command::Look));
    assert_eq!(parse("quit"), Some(Command::Quit));
    assert_eq!(parse("q"), Some(Command::Quit));
}

#[test]
fn ex3_rejects() {
    for input in [
        "take",
        "go up",
        "dance",
        "",
        "go",
        "go north now",
        "look around",
        "q now",
    ] {
        assert_eq!(parse(input), None, "input {input:?}");
    }
}

// Exercise 4
fn cart(items: &[&str]) -> Order {
    Order::Cart {
        items: items.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn ex4_happy_path() {
    let o = cart(&["book"]).pay("pay_1").unwrap();
    assert_eq!(
        o,
        Order::Paid {
            items: vec!["book".into()],
            payment_id: "pay_1".into()
        }
    );
    let o = o.ship("TRK9").unwrap();
    assert_eq!(o.tracking(), Some("TRK9"));
    assert_eq!(
        o,
        Order::Shipped {
            items: vec!["book".into()],
            tracking: "TRK9".into()
        }
    );
}

#[test]
fn ex4_empty_cart_cannot_be_paid() {
    assert_eq!(cart(&[]).pay("p"), Err(cart(&[])));
}

#[test]
fn ex4_only_paid_orders_ship() {
    assert_eq!(cart(&["a"]).ship("T"), Err(cart(&["a"])));
    assert_eq!(Order::Cancelled.ship("T"), Err(Order::Cancelled));
    let shipped = cart(&["a"]).pay("p").unwrap().ship("T1").unwrap();
    assert_eq!(shipped.clone().ship("T2"), Err(shipped));
}

#[test]
fn ex4_cancel_rules() {
    assert_eq!(cart(&["a"]).cancel(), Ok(Order::Cancelled));
    assert_eq!(cart(&[]).cancel(), Ok(Order::Cancelled));
    let paid = cart(&["a"]).pay("p").unwrap();
    assert_eq!(paid.cancel(), Ok(Order::Cancelled));
    let shipped = cart(&["a"]).pay("p").unwrap().ship("T").unwrap();
    assert_eq!(shipped.clone().cancel(), Err(shipped));
    assert_eq!(Order::Cancelled.cancel(), Err(Order::Cancelled));
}

#[test]
fn ex4_paying_twice_is_rejected() {
    let paid = cart(&["a"]).pay("p1").unwrap();
    assert_eq!(paid.clone().pay("p2"), Err(paid));
}

#[test]
fn ex4_tracking_only_when_shipped() {
    assert_eq!(cart(&["a"]).tracking(), None);
    assert_eq!(cart(&["a"]).pay("p").unwrap().tracking(), None);
    assert_eq!(Order::Cancelled.tracking(), None);
}
