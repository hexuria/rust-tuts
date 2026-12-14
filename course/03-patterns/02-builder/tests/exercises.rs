// Exercise 1: PizzaBuilder

mod ex1 {
    use patterns_02_builder::exercises::pizza::{Pizza, PizzaBuilder, Size};

    #[test]
    fn defaults() {
        let plain = PizzaBuilder::new(Size::Small).build();
        assert_eq!(
            plain,
            Pizza {
                size: Size::Small,
                toppings: vec![],
                extra_cheese: false
            }
        );
    }

    #[test]
    fn toppings_append_in_order_and_conditionally() {
        for hungry in [true, false] {
            let mut b = PizzaBuilder::new(Size::Large).topping("mushroom");
            if hungry {
                b = b.topping("olive");
            }
            let p = b.extra_cheese().build();
            assert_eq!(p.size, Size::Large);
            assert!(p.extra_cheese);
            if hungry {
                assert_eq!(p.toppings, ["mushroom", "olive"]);
            } else {
                assert_eq!(p.toppings, ["mushroom"]);
            }
        }
    }

    #[test]
    fn duplicate_toppings_are_kept() {
        let p = PizzaBuilder::new(Size::Small)
            .topping("basil")
            .topping("basil")
            .build();
        assert_eq!(p.toppings, ["basil", "basil"]);
        assert!(!p.extra_cheese);
    }
}

// Exercise 2: QueryBuilder

mod ex2 {
    use patterns_02_builder::exercises::query::QueryBuilder;

    #[test]
    fn no_filters_no_limit() {
        assert_eq!(QueryBuilder::new("users").build(), "SELECT * FROM users");
        assert_eq!(
            QueryBuilder::new(String::from("t")).build(),
            "SELECT * FROM t"
        );
    }

    #[test]
    fn limit_only() {
        assert_eq!(
            QueryBuilder::new("logs").limit(5).build(),
            "SELECT * FROM logs LIMIT 5"
        );
    }

    #[test]
    fn filters_from_optional_criteria_and_two_builds() {
        let name: Option<&str> = Some("ana");
        let min_age: Option<u32> = None;
        let country: Option<&str> = Some("PH");

        let mut q = QueryBuilder::new("users");
        q.filter("active = true");
        let criteria = [
            name.map(|n| format!("name = '{n}'")),
            min_age.map(|a| format!("age >= {a}")),
            country.map(|c| format!("country = '{c}'")),
        ];
        for c in criteria.into_iter().flatten() {
            q.filter(c);
        }

        let all = q.build();
        let page = q.limit(10).build();
        assert_eq!(
            all,
            "SELECT * FROM users WHERE active = true AND name = 'ana' AND country = 'PH'"
        );
        assert_eq!(page, format!("{all} LIMIT 10"));
        // build(&self) does not consume or change the builder.
        assert_eq!(q.build(), page);
    }

    #[test]
    fn last_limit_wins() {
        let mut q = QueryBuilder::new("t");
        q.filter("a = 1").limit(3).limit(7);
        assert_eq!(q.build(), "SELECT * FROM t WHERE a = 1 LIMIT 7");
    }
}

// Exercise 3: RetryPolicyBuilder

mod ex3 {
    use patterns_02_builder::exercises::retry::{PolicyError, RetryPolicy, RetryPolicyBuilder};

    #[test]
    fn defaults() {
        let d = RetryPolicyBuilder::new("default").build().unwrap();
        assert_eq!(
            d,
            RetryPolicy {
                name: "default".into(),
                max_attempts: 3,
                base_delay_ms: 100,
                max_delay_ms: 10_000,
                retry_on: vec![503],
            }
        );
    }

    #[test]
    fn setters_and_into_conversions() {
        let codes = [429, 502, 503];
        let p = RetryPolicyBuilder::new(String::from("api"))
            .max_attempts(5)
            .base_delay_ms(250)
            .max_delay_ms(2_000)
            .retry_on(codes.iter().copied())
            .build()
            .unwrap();
        assert_eq!(p.name, "api");
        assert_eq!(p.retry_on, [429, 502, 503]);
        assert_eq!(
            (p.max_attempts, p.base_delay_ms, p.max_delay_ms),
            (5, 250, 2_000)
        );

        // retry_on replaces, and accepts arrays too.
        let q = RetryPolicyBuilder::new("x")
            .retry_on([500])
            .retry_on([502, 504])
            .build()
            .unwrap();
        assert_eq!(q.retry_on, [502, 504]);
        // An explicitly empty list stays empty.
        let r = RetryPolicyBuilder::new("x").retry_on([]).build().unwrap();
        assert!(r.retry_on.is_empty());
    }

    #[test]
    fn errors() {
        assert_eq!(
            RetryPolicyBuilder::new("").build(),
            Err(PolicyError::EmptyName)
        );
        assert_eq!(
            RetryPolicyBuilder::new("  ").build(),
            Err(PolicyError::EmptyName)
        );
        assert_eq!(
            RetryPolicyBuilder::new("x").max_attempts(0).build(),
            Err(PolicyError::ZeroAttempts)
        );
        // Effective values: explicit base vs default max, and the other way round.
        assert_eq!(
            RetryPolicyBuilder::new("x").base_delay_ms(20_000).build(),
            Err(PolicyError::DelayOrder {
                base: 20_000,
                max: 10_000
            })
        );
        assert_eq!(
            RetryPolicyBuilder::new("x").max_delay_ms(10).build(),
            Err(PolicyError::DelayOrder { base: 100, max: 10 })
        );
        // Equal delays are fine.
        assert!(
            RetryPolicyBuilder::new("x")
                .base_delay_ms(500)
                .max_delay_ms(500)
                .build()
                .is_ok()
        );
    }

    #[test]
    fn check_order() {
        // Empty name is reported before the other problems.
        assert_eq!(
            RetryPolicyBuilder::new(" ")
                .max_attempts(0)
                .max_delay_ms(1)
                .build(),
            Err(PolicyError::EmptyName)
        );
        // Zero attempts before delay order.
        assert_eq!(
            RetryPolicyBuilder::new("x")
                .max_attempts(0)
                .max_delay_ms(1)
                .build(),
            Err(PolicyError::ZeroAttempts)
        );
    }

    #[test]
    fn display_and_error_trait() {
        assert_eq!(
            PolicyError::EmptyName.to_string(),
            "policy name must not be empty"
        );
        assert_eq!(
            PolicyError::ZeroAttempts.to_string(),
            "max_attempts must be at least 1"
        );
        let e = RetryPolicyBuilder::new("x")
            .base_delay_ms(20_000)
            .build()
            .unwrap_err();
        assert_eq!(
            e.to_string(),
            "base delay 20000ms exceeds max delay 10000ms"
        );

        // Box<dyn Error> works thanks to the Error impl.
        let boxed: Result<RetryPolicy, Box<dyn std::error::Error>> = RetryPolicyBuilder::new("x")
            .max_delay_ms(10)
            .build()
            .map_err(Into::into);
        assert_eq!(
            boxed.unwrap_err().to_string(),
            "base delay 100ms exceeds max delay 10ms"
        );
    }

    #[test]
    fn builder_is_clone_for_reuse() {
        let base = RetryPolicyBuilder::new("svc").max_attempts(4);
        let fast = base.clone().base_delay_ms(10).build().unwrap();
        let slow = base.base_delay_ms(1_000).build().unwrap();
        assert_eq!((fast.max_attempts, fast.base_delay_ms), (4, 10));
        assert_eq!((slow.max_attempts, slow.base_delay_ms), (4, 1_000));
    }
}

// Exercise 4: OrderFixture

mod ex4 {
    use patterns_02_builder::exercises::fixture::{Order, OrderFixture, needs_invoice};

    #[test]
    fn defaults() {
        let mut f = OrderFixture::new();
        let small = f.build();
        assert_eq!(
            small,
            Order {
                id: 1,
                customer: "test-customer".into(),
                items: vec![("widget".into(), 500)],
                paid: false,
                total_cents: 500,
            }
        );
        assert!(!needs_invoice(&small));
        assert_eq!(OrderFixture::default().build().id, 1);
    }

    #[test]
    fn configured_orders_get_fresh_ids() {
        let mut f = OrderFixture::new();
        let _ = f.build();

        let big = f
            .customer("acme")
            .item("gear", 700)
            .item("bolt", 300)
            .build();
        assert_eq!((big.id, big.total_cents), (2, 1000));
        assert_eq!(big.customer, "acme");
        assert_eq!(
            big.items,
            vec![("gear".to_string(), 700), ("bolt".to_string(), 300)]
        );
        assert!(needs_invoice(&big));

        let batch: Vec<Order> = (0..3).map(|_| f.build()).collect();
        assert_eq!(batch.iter().map(|o| o.id).collect::<Vec<_>>(), [3, 4, 5]);
        assert!(batch.iter().all(|o| o.items == big.items));

        let settled = f.paid(true).build();
        assert_eq!(settled.id, 6);
        assert!(!needs_invoice(&settled));
    }

    #[test]
    fn needs_invoice_boundaries() {
        let order = |paid, total_cents| Order {
            id: 1,
            customer: "c".into(),
            items: vec![],
            paid,
            total_cents,
        };
        assert!(needs_invoice(&order(false, 1000)));
        assert!(!needs_invoice(&order(false, 999)));
        assert!(!needs_invoice(&order(true, 5000)));
    }

    #[test]
    fn independent_fixtures_count_separately() {
        let mut a = OrderFixture::new();
        let mut b = OrderFixture::new();
        assert_eq!(a.build().id, 1);
        assert_eq!(a.build().id, 2);
        assert_eq!(b.build().id, 1);
    }
}
