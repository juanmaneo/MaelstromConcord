use maelstrom_concord::concord::genpat::TimeUnit;

#[test]
fn genpat_time_units_match_alliance_names_codes_and_factor_vectors() {
    let cases = [
        (TimeUnit::Virtual, "vu", 0, [0.0, 0.0, 0.0, 0.0, 0.0]),
        (
            TimeUnit::Femtosecond,
            "fs",
            1,
            [1.0, 1.0e3, 1.0e6, 1.0e9, 1.0e12],
        ),
        (
            TimeUnit::Picosecond,
            "ps",
            2,
            [1.0e-3, 1.0, 1.0e3, 1.0e6, 1.0e9],
        ),
        (
            TimeUnit::Nanosecond,
            "ns",
            3,
            [1.0e-6, 1.0e-3, 1.0, 1.0e3, 1.0e6],
        ),
        (
            TimeUnit::Microsecond,
            "us",
            4,
            [1.0e-9, 1.0e-6, 1.0e-3, 1.0, 1.0e3],
        ),
        (
            TimeUnit::Millisecond,
            "ms",
            5,
            [1.0e-12, 1.0e-9, 1.0e-6, 1.0e-3, 1.0],
        ),
    ];

    for (unit, name, code, expected_factors) in cases {
        assert_eq!(unit.code(), code);
        assert_eq!(TimeUnit::from_code(code), Some(unit));
        assert_eq!(TimeUnit::from_name(name), Some(unit));

        let factors = unit.factors();
        assert_eq!(
            [
                factors.femtoseconds,
                factors.picoseconds,
                factors.nanoseconds,
                factors.microseconds,
                factors.milliseconds,
            ],
            expected_factors
        );
    }

    assert_eq!(TimeUnit::from_name(""), Some(TimeUnit::Virtual));
}

#[test]
fn genpat_time_units_reject_unknown_names_and_codes() {
    for name in ["VU", "FS", "ns ", "seconds", " "] {
        assert_eq!(TimeUnit::from_name(name), None);
    }

    for code in [-1, 6, 7, i32::MAX] {
        assert_eq!(TimeUnit::from_code(code), None);
    }
}
