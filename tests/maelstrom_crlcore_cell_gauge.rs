use maelstrom_concord::maelstrom::crlcore::cell_gauge::{CellGauge, CellGaugeError};

fn gauge() -> CellGauge {
    CellGauge::new("sxlib", "ALU2", 5, 50, 5).expect("a gauge with a name is created")
}

#[test]
fn new_rejects_an_empty_name() {
    assert_eq!(
        CellGauge::new("", "ALU2", 5, 50, 5),
        Err(CellGaugeError::EmptyName),
        "an empty name must be refused"
    );
}

#[test]
fn empty_name_error_displays_the_upstream_message() {
    assert_eq!(
        CellGaugeError::EmptyName.to_string(),
        "CellGauge::create() : Empty name.",
        "the message must match upstream"
    );
}

#[test]
fn empty_name_error_is_a_std_error() {
    let error: &dyn std::error::Error = &CellGaugeError::EmptyName;
    assert!(
        error.source().is_none(),
        "the error has no underlying cause"
    );
}

#[test]
fn new_stores_names_and_dimensions() {
    let cell_gauge = gauge();
    assert_eq!(cell_gauge.get_name(), "sxlib", "name must be stored");
    assert_eq!(
        cell_gauge.get_pin_layer_name(),
        "ALU2",
        "pin layer must be stored"
    );
    assert_eq!(cell_gauge.get_pitch(), 5, "pitch must be stored");
    assert_eq!(
        cell_gauge.get_slice_height(),
        50,
        "slice height must be stored"
    );
    assert_eq!(cell_gauge.get_slice_step(), 5, "slice step must be stored");
}

#[test]
fn new_gauge_has_no_flags_and_is_not_a_pad() {
    let cell_gauge = gauge();
    assert_eq!(
        cell_gauge.get_flags(),
        CellGauge::NO_FLAGS,
        "a new gauge has no flag"
    );
    assert!(!cell_gauge.is_pad(), "a new gauge is not a pad gauge");
}

#[test]
fn set_flags_marks_the_gauge_as_pad() {
    let mut cell_gauge = gauge();
    cell_gauge.set_flags(CellGauge::PAD);
    assert!(cell_gauge.is_pad(), "the Pad flag must make it a pad gauge");
}

#[test]
fn set_flags_keeps_previously_set_bits() {
    let mut cell_gauge = gauge();
    cell_gauge.set_flags(CellGauge::PAD);
    cell_gauge.set_flags(4);
    assert_eq!(cell_gauge.get_flags(), 5, "flags are OR-ed together");
}

#[test]
fn reset_flags_clears_only_the_given_bits() {
    let mut cell_gauge = gauge();
    cell_gauge.set_flags(5);
    cell_gauge.reset_flags(CellGauge::PAD);
    assert_eq!(cell_gauge.get_flags(), 4, "only the Pad bit is cleared");
    assert!(!cell_gauge.is_pad(), "the gauge is no longer a pad gauge");
}

#[test]
fn setters_replace_dimensions() {
    let mut cell_gauge = gauge();
    cell_gauge.set_pitch(10);
    cell_gauge.set_slice_height(100);
    cell_gauge.set_slice_step(20);
    assert_eq!(cell_gauge.get_pitch(), 10, "pitch must be replaced");
    assert_eq!(
        cell_gauge.get_slice_height(),
        100,
        "slice height must be replaced"
    );
    assert_eq!(
        cell_gauge.get_slice_step(),
        20,
        "slice step must be replaced"
    );
}

#[test]
fn clone_is_an_independent_copy() {
    let mut cell_gauge = gauge();
    cell_gauge.set_flags(CellGauge::PAD);
    let mut copy = cell_gauge.clone();
    assert_eq!(copy, cell_gauge, "the clone starts equal, flags included");
    copy.set_pitch(99);
    assert_eq!(
        cell_gauge.get_pitch(),
        5,
        "changing the clone leaves the original"
    );
}
