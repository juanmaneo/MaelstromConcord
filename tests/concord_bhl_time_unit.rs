use maelstrom_concord::concord::beh::{BehFigure, TIME_FS, TIME_MS, TIME_NS, TIME_PS, TIME_US};
use maelstrom_concord::concord::bhl::{TimeUnitError, time_unit};

#[test]
fn time_unit_maps_all_alliance_units() {
    let mut figure = BehFigure::new("figure");
    assert_eq!(time_unit(&figure), Ok("ps"));
    for (code, expected) in [
        (TIME_FS, "fs"),
        (TIME_PS, "ps"),
        (TIME_NS, "ns"),
        (TIME_US, "us"),
        (TIME_MS, "ms"),
    ] {
        figure.time_unit = code;
        figure.time_step = 42;
        figure.error_flag = true;
        assert_eq!(time_unit(&figure), Ok(expected));
    }
}

#[test]
fn unknown_time_units_return_the_code() {
    let mut figure = BehFigure::new("figure");
    for code in [0, 6, u8::MAX] {
        figure.time_unit = code;
        assert_eq!(time_unit(&figure), Err(TimeUnitError { code }));
    }
    assert!(TimeUnitError { code: 6 }.to_string().contains('6'));
}
