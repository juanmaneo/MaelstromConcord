//! Wirelength parity with the Coriolis FLUTE 3.1 oracle (`flute_wl`).
//!
//! The fixtures under `tests/fixtures/flute/oracle_wl_*.txt` come from
//! `tests/oracle/flute/driver.cpp` built by `tests/oracle/flute/build.sh base`.
//! Each `NET` record lists the pins and the accuracy used, followed by the
//! oracle's `WL` value. Tree records in the same files are ignored here.

use maelstrom_concord::maelstrom::Unit;
use maelstrom_concord::maelstrom::flute::{Flute, FluteError, MAXD, Options};
use maelstrom_concord::maelstrom::point::Point;

struct WlNet {
    index: usize,
    accuracy: i32,
    pins: Vec<Point>,
    oracle: Unit,
}

fn parse_wl(text: &str) -> Vec<WlNet> {
    let mut nets = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if !line.starts_with("NET ") {
            continue;
        }
        let mut header = line.split_whitespace().skip(1);
        let index: usize = header.next().unwrap().parse().unwrap();
        let accuracy: i32 = header
            .next()
            .unwrap()
            .strip_prefix("acc=")
            .unwrap()
            .parse()
            .unwrap();
        let degree: usize = header
            .next()
            .unwrap()
            .strip_prefix("d=")
            .unwrap()
            .parse()
            .unwrap();

        let pins: Vec<Point> = (0..degree)
            .map(|_| {
                let mut fields = lines
                    .next()
                    .unwrap()
                    .strip_prefix("P ")
                    .unwrap()
                    .split_whitespace()
                    .map(|f| f.parse::<Unit>().unwrap());
                Point::new(fields.next().unwrap(), fields.next().unwrap())
            })
            .collect();

        let wl_line = lines.next().unwrap();
        let oracle = wl_line
            .strip_prefix("WL ")
            .unwrap_or_else(|| panic!("expected WL record after net {index}, got {wl_line:?}"))
            .parse()
            .unwrap();
        nets.push(WlNet {
            index,
            accuracy,
            pins,
            oracle,
        });
    }
    nets
}

fn assert_matches_oracle(text: &str, options: Options) {
    let nets = parse_wl(text);
    assert!(!nets.is_empty(), "fixture has no nets");
    for net in &nets {
        let flute = Flute::embedded(Options {
            accuracy: net.accuracy,
            ..options
        })
        .unwrap();
        let wl = flute
            .wirelength(&net.pins)
            .unwrap_or_else(|e| panic!("net {}: {e}", net.index));
        assert_eq!(
            wl,
            net.oracle,
            "net {} (d={}, acc={}) pins {:?}",
            net.index,
            net.pins.len(),
            net.accuracy,
            net.pins
        );
    }
}

#[test]
fn low_degree_ties_match_oracle() {
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_low_ties.txt"),
        Options::default(),
    );
}

#[test]
fn low_degree_wide_match_oracle() {
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_low_wide.txt"),
        Options::default(),
    );
}

#[test]
fn medium_degree_ties_match_oracle() {
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_mid_ties.txt"),
        Options::default(),
    );
}

#[test]
fn medium_degree_wide_match_oracle() {
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_mid_wide.txt"),
        Options::default(),
    );
}

#[test]
fn high_degree_match_oracle() {
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_high.txt"),
        Options::default(),
    );
}

#[test]
fn duplicate_pins_without_removal_match_oracle() {
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_dup_base_low.txt"),
        Options::default(),
    );
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_dup_base_mid.txt"),
        Options::default(),
    );
}

#[test]
fn duplicate_pins_with_removal_match_oracle() {
    let options = Options {
        remove_duplicate_pin: true,
        ..Options::default()
    };
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_dup_rdp_low.txt"),
        options,
    );
    assert_matches_oracle(
        include_str!("fixtures/flute/oracle_wl_dup_rdp_mid.txt"),
        options,
    );
}

fn flute() -> Flute<'static> {
    Flute::embedded(Options::default()).unwrap()
}

#[test]
fn single_pin_has_zero_wirelength() {
    assert_eq!(flute().wirelength(&[Point::new(5, -7)]).unwrap(), 0);
}

#[test]
fn two_pins_are_manhattan_distance() {
    let pins = [Point::new(0, 0), Point::new(-3, 4)];
    assert_eq!(flute().wirelength(&pins).unwrap(), 7);
}

#[test]
fn three_pins_are_half_perimeter() {
    let pins = [Point::new(0, 0), Point::new(10, 2), Point::new(4, 9)];
    assert_eq!(flute().wirelength(&pins).unwrap(), 10 + 9);
}

#[test]
fn rejects_empty_and_oversized_nets() {
    assert!(matches!(
        flute().wirelength(&[]),
        Err(FluteError::InvalidDegree {
            degree: 0,
            min: 1,
            max: MAXD
        })
    ));
    let too_many: Vec<Point> = (0..=MAXD as Unit).map(|i| Point::new(i, 2 * i)).collect();
    assert!(matches!(
        flute().wirelength(&too_many),
        Err(FluteError::InvalidDegree { degree, .. }) if degree == MAXD + 1
    ));
}

#[test]
fn rejects_out_of_range_coordinates() {
    let pins = [Point::new(0, 0), Point::new((1 << 28) + 1, 0)];
    assert!(matches!(
        flute().wirelength(&pins),
        Err(FluteError::CoordinateOutOfRange { .. })
    ));
}

#[test]
fn rejects_zero_accuracy() {
    let err = Flute::embedded(Options {
        accuracy: 0,
        ..Options::default()
    })
    .unwrap_err();
    assert!(matches!(err, FluteError::InvalidAccuracy { accuracy: 0 }));
}
