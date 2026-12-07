use maelstrom_concord::maelstrom::crlcore::constants::{Direction, LayerGaugeType, RoundingMode};

#[test]
fn direction_values_match_the_constant_module() {
    assert_eq!(Direction::Horizontal.value(), 1);
    assert_eq!(Direction::Vertical.value(), 2);
}

#[test]
fn layer_gauge_type_values_match_the_constant_module() {
    assert_eq!(LayerGaugeType::PinOnly.value(), 64);
    assert_eq!(LayerGaugeType::Default.value(), 128);
}

#[test]
fn rounding_mode_values_match_the_constant_module() {
    assert_eq!(RoundingMode::Superior.value(), 1024);
    assert_eq!(RoundingMode::Inferior.value(), 2048);
    assert_eq!(RoundingMode::Nearest.value(), 4096);
    assert_eq!(RoundingMode::Exact.value(), 8192);
}
