use maelstrom_concord::maelstrom::crlcore::cell_gauge::CellGauge;
use maelstrom_concord::maelstrom::crlcore::cell_gauge_registry::{
    CellGaugeMap, CellGaugeSelectionDiagnostic,
};

fn gauge(name: &str) -> CellGauge {
    CellGauge::new(name, "ALU2", 5, 50, 5).expect("a gauge with a name is created")
}

#[test]
fn add_cell_gauge_registers_a_gauge_for_name_lookup() {
    let mut registry = CellGaugeMap::new();
    let cell_gauge = gauge("sxlib");

    registry
        .add_cell_gauge(cell_gauge.clone())
        .expect("a new name is registered");

    assert_eq!(
        registry.get_cell_gauge(Some("sxlib")),
        Some(&cell_gauge),
        "the registered gauge is found by its name"
    );
}

#[test]
fn get_cell_gauge_returns_none_for_a_miss_or_missing_default() {
    let mut registry = CellGaugeMap::new();
    assert!(registry.get_cell_gauge(None).is_none());
    assert!(registry.get_cell_gauge(Some("")).is_none());
    assert!(registry.get_cell_gauge(Some("missing")).is_none());

    registry
        .add_cell_gauge(gauge("sxlib"))
        .expect("a new name is registered");

    assert!(registry.get_cell_gauge(Some("missing")).is_none());
}

#[test]
fn first_registered_gauge_is_default_and_empty_name_selects_it() {
    let mut registry = CellGaugeMap::new();
    let first = gauge("sxlib");
    let mut second = gauge("stdcell");
    second.set_pitch(10);

    registry
        .add_cell_gauge(first.clone())
        .expect("a new name is registered");
    assert_eq!(registry.get_cell_gauge(None), Some(&first));
    assert_eq!(registry.get_cell_gauge(Some("")), Some(&first));

    registry
        .add_cell_gauge(second.clone())
        .expect("a second distinct name is registered");

    assert_eq!(
        registry.get_cell_gauge(None),
        Some(&first),
        "later additions do not replace the default"
    );
    assert_eq!(registry.get_cell_gauge(Some("stdcell")), Some(&second));
}

#[test]
fn maps_keep_independent_registry_and_default_state() {
    let mut first = CellGaugeMap::new();
    let mut second = CellGaugeMap::new();
    let first_gauge = gauge("sxlib");
    let second_gauge = gauge("stdcell");

    first
        .add_cell_gauge(first_gauge.clone())
        .expect("a new name is registered");
    second
        .add_cell_gauge(second_gauge.clone())
        .expect("a new name is registered");

    assert_eq!(first.get_cell_gauge(None), Some(&first_gauge));
    assert_eq!(second.get_cell_gauge(None), Some(&second_gauge));
    assert!(first.get_cell_gauge(Some("stdcell")).is_none());
    assert!(second.get_cell_gauge(Some("sxlib")).is_none());
}

#[test]
fn duplicate_name_is_rejected_without_replacing_the_existing_gauge() {
    let mut registry = CellGaugeMap::new();
    let existing = gauge("sxlib");
    let mut duplicate = gauge("sxlib");
    duplicate.set_pitch(10);
    let rejected_value = duplicate.clone();

    registry
        .add_cell_gauge(existing.clone())
        .expect("a new name is registered");
    let rejected = registry
        .add_cell_gauge(duplicate)
        .expect_err("upstream ignores a duplicate name");

    assert_eq!(rejected, rejected_value, "Rust returns the incoming value");
    assert_eq!(
        registry.get_cell_gauge(Some("sxlib")),
        Some(&existing),
        "the original registration remains unchanged"
    );
    assert_eq!(registry.get_cell_gauge(None), Some(&existing));
}

#[test]
fn set_cell_gauge_selects_and_returns_a_valid_name() {
    let mut registry = CellGaugeMap::new();
    let first = gauge("sxlib");
    let selected = gauge("stdcell");
    registry
        .add_cell_gauge(first)
        .expect("first gauge is added");
    registry
        .add_cell_gauge(selected.clone())
        .expect("second gauge is added");

    let outcome = registry.set_cell_gauge(Some("stdcell"));

    assert_eq!(outcome.gauge, Some(&selected));
    assert_eq!(outcome.diagnostic, None);
    assert_eq!(registry.get_cell_gauge(None), Some(&selected));
}

#[test]
fn set_cell_gauge_with_empty_or_omitted_name_keeps_current_default() {
    let mut registry = CellGaugeMap::new();
    let current = gauge("sxlib");
    registry
        .add_cell_gauge(current.clone())
        .expect("first gauge is added");

    let empty = registry.set_cell_gauge(Some(""));
    assert_eq!(empty.gauge, Some(&current));
    assert_eq!(empty.diagnostic, None);

    let omitted = registry.set_cell_gauge(None);
    assert_eq!(omitted.gauge, Some(&current));
    assert_eq!(omitted.diagnostic, None);
    assert_eq!(registry.get_cell_gauge(None), Some(&current));
}

#[test]
fn set_cell_gauge_miss_returns_the_previous_default_and_diagnostic() {
    let mut registry = CellGaugeMap::new();
    let first = gauge("sxlib");
    let current = gauge("stdcell");
    registry
        .add_cell_gauge(first)
        .expect("first gauge is added");
    registry
        .add_cell_gauge(current.clone())
        .expect("second gauge is added");
    registry.set_cell_gauge(Some("stdcell"));

    let outcome = registry.set_cell_gauge(Some("missing"));

    assert_eq!(outcome.gauge, Some(&current));
    assert_eq!(
        outcome.diagnostic,
        Some(CellGaugeSelectionDiagnostic::MissingName {
            name: "missing".to_owned(),
        })
    );
    assert_eq!(registry.get_cell_gauge(None), Some(&current));
}

#[test]
fn set_cell_gauge_with_no_default_returns_none_and_empty_name_diagnostic() {
    let mut registry = CellGaugeMap::new();

    let outcome = registry.set_cell_gauge(None);

    assert_eq!(outcome.gauge, None);
    assert_eq!(
        outcome.diagnostic,
        Some(CellGaugeSelectionDiagnostic::MissingName {
            name: String::new(),
        })
    );
    assert_eq!(registry.get_cell_gauge(None), None);
}
