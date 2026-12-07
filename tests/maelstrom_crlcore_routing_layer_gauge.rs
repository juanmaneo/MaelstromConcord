use maelstrom_concord::maelstrom::Unit;
use maelstrom_concord::maelstrom::crlcore::constants::{Direction, LayerGaugeType, RoundingMode};
use maelstrom_concord::maelstrom::crlcore::routing_layer_gauge::{
    LayerGaugeKind, RoutingLayerGauge, RoutingLayerGaugeError, RoutingLayerGaugeParams,
    perpendicular,
};

fn params(offset: Unit, pitch: Unit) -> RoutingLayerGaugeParams {
    RoutingLayerGaugeParams {
        direction: Direction::Horizontal,
        kind: LayerGaugeKind::Default,
        depth: 1,
        density: 0.5,
        offset,
        pitch,
        wire_width: 7,
        pwire_width: 0,
        via_width: 9,
        obstacle_dw: 3,
    }
}

fn gauge(offset: Unit, pitch: Unit) -> RoutingLayerGauge {
    RoutingLayerGauge::new("METAL2", Some("blockage.METAL2"), &params(offset, pitch))
}

fn index(gauge: &RoutingLayerGauge, position: Unit, mode: RoundingMode) -> i64 {
    gauge
        .get_track_index(0, 1000, position, mode)
        .expect("the track index is computed")
}

#[test]
fn new_stores_layer_names() {
    let layer_gauge = gauge(0, 10);
    assert_eq!(layer_gauge.get_layer(), "METAL2", "layer name is stored");
    assert_eq!(
        layer_gauge.get_blockage_layer(),
        Some("blockage.METAL2"),
        "blockage layer name is stored"
    );
}

#[test]
fn new_accepts_a_missing_blockage_layer() {
    let layer_gauge = RoutingLayerGauge::new("METAL2", None, &params(0, 10));
    assert_eq!(
        layer_gauge.get_blockage_layer(),
        None,
        "no blockage layer is recorded"
    );
}

#[test]
fn new_stores_numeric_parameters() {
    let layer_gauge = gauge(4, 10);
    assert_eq!(layer_gauge.get_depth(), 1, "depth is stored");
    assert_eq!(
        layer_gauge.get_direction(),
        Direction::Horizontal,
        "direction is stored"
    );
    assert_eq!(
        layer_gauge.get_type(),
        LayerGaugeKind::Default,
        "type is stored"
    );
    assert!(
        (layer_gauge.get_density() - 0.5).abs() < f64::EPSILON,
        "density is stored"
    );
    assert_eq!(layer_gauge.get_offset(), 4, "offset is stored");
    assert_eq!(layer_gauge.get_pitch(), 10, "pitch is stored");
    assert_eq!(layer_gauge.get_wire_width(), 7, "wire width is stored");
    assert_eq!(layer_gauge.get_via_width(), 9, "via width is stored");
    assert_eq!(layer_gauge.get_obstacle_dw(), 3, "obstacle dw is stored");
}

#[test]
fn horizontal_gauge_is_not_vertical() {
    let layer_gauge = gauge(0, 10);
    assert!(layer_gauge.is_horizontal(), "direction is horizontal");
    assert!(!layer_gauge.is_vertical(), "direction is not vertical");
}

#[test]
fn vertical_gauge_is_not_horizontal() {
    let mut vertical = params(0, 10);
    vertical.direction = Direction::Vertical;
    let layer_gauge = RoutingLayerGauge::new("METAL3", None, &vertical);
    assert!(layer_gauge.is_vertical(), "direction is vertical");
    assert!(!layer_gauge.is_horizontal(), "direction is not horizontal");
}

#[test]
fn half_values_shift_right_by_one_bit() {
    let mut odd = params(0, 11);
    odd.wire_width = 7;
    odd.via_width = 9;
    let layer_gauge = RoutingLayerGauge::new("METAL2", None, &odd);
    assert_eq!(layer_gauge.get_half_pitch(), 5, "half pitch rounds down");
    assert_eq!(
        layer_gauge.get_half_wire_width(),
        3,
        "half wire width rounds down"
    );
    assert_eq!(
        layer_gauge.get_half_via_width(),
        4,
        "half via width rounds down"
    );
}

#[test]
fn half_values_of_negative_numbers_round_toward_minus_infinity() {
    let mut negative = params(0, -3);
    negative.wire_width = -3;
    negative.via_width = -3;
    let layer_gauge = RoutingLayerGauge::new("METAL2", None, &negative);
    assert_eq!(
        layer_gauge.get_half_pitch(),
        -2,
        "arithmetic shift of the pitch"
    );
    assert_eq!(
        layer_gauge.get_half_wire_width(),
        -2,
        "arithmetic shift of the wire width"
    );
    assert_eq!(
        layer_gauge.get_half_via_width(),
        -2,
        "arithmetic shift of the via width"
    );
}

#[test]
fn pwire_width_falls_back_to_the_wire_width_when_zero() {
    let layer_gauge = gauge(0, 10);
    assert_eq!(
        layer_gauge.get_pwire_width(),
        7,
        "zero means same as wire width"
    );
}

#[test]
fn set_pwire_width_overrides_the_fallback() {
    let mut layer_gauge = gauge(0, 10);
    layer_gauge.set_pwire_width(12);
    assert_eq!(
        layer_gauge.get_pwire_width(),
        12,
        "explicit value is returned"
    );
}

#[test]
fn set_type_replaces_the_layer_role() {
    let mut layer_gauge = gauge(0, 10);
    layer_gauge.set_type(LayerGaugeKind::PinOnly);
    assert_eq!(
        layer_gauge.get_type(),
        LayerGaugeKind::PinOnly,
        "type is replaced"
    );
}

#[test]
fn layer_gauge_kind_values_match_the_constant_module() {
    let values = [
        (LayerGaugeKind::Bottom, 8),
        (LayerGaugeKind::Unusable, 16),
        (LayerGaugeKind::PowerSupply, 32),
        (LayerGaugeKind::PinOnly, 64),
        (LayerGaugeKind::Default, 128),
        (LayerGaugeKind::BottomPowerSupply, 256),
    ];
    for (kind, value) in values {
        assert_eq!(kind.value(), value, "value of {kind:?}");
        assert_eq!(
            LayerGaugeKind::try_from(value),
            Ok(kind),
            "round trip of {kind:?}"
        );
    }
}

#[test]
fn layer_gauge_kind_converts_from_exported_constants() {
    assert_eq!(
        LayerGaugeKind::from(LayerGaugeType::PinOnly),
        LayerGaugeKind::PinOnly,
        "PinOnly maps to PinOnly"
    );
    assert_eq!(
        LayerGaugeKind::from(LayerGaugeType::Default),
        LayerGaugeKind::Default,
        "Default maps to Default"
    );
}

#[test]
fn layer_gauge_kind_rejects_unknown_values() {
    assert_eq!(
        LayerGaugeKind::try_from(3),
        Err(RoutingLayerGaugeError::UnknownLayerGaugeType { value: 3 }),
        "3 is not a layer gauge type"
    );
}

#[test]
fn perpendicular_swaps_the_direction() {
    assert_eq!(
        perpendicular(Direction::Horizontal),
        Direction::Vertical,
        "horizontal becomes vertical"
    );
    assert_eq!(
        perpendicular(Direction::Vertical),
        Direction::Horizontal,
        "vertical becomes horizontal"
    );
}

#[test]
fn divide_splits_a_positive_dividend() {
    assert_eq!(
        gauge(0, 10).divide(37).expect("the division is computed"),
        (3, 7),
        "37 = 3 * 10 + 7"
    );
}

#[test]
fn divide_subtracts_the_offset_first() {
    assert_eq!(
        gauge(5, 10).divide(37).expect("the division is computed"),
        (3, 2),
        "37 - 5 = 3 * 10 + 2"
    );
}

#[test]
fn divide_decrements_the_quotient_below_the_offset() {
    assert_eq!(
        gauge(0, 10).divide(-3).expect("the division is computed"),
        (-1, -3),
        "the modulo keeps its sign and the quotient is decremented"
    );
}

#[test]
fn divide_decrements_the_quotient_of_a_negative_exact_multiple() {
    assert_eq!(
        gauge(0, 10).divide(-10).expect("the division is computed"),
        (-2, 0),
        "upstream quirk: -10 gives quotient -2 and modulo 0"
    );
}

#[test]
fn divide_rejects_a_zero_pitch() {
    assert_eq!(
        gauge(0, 0).divide(10),
        Err(RoutingLayerGaugeError::ZeroPitch),
        "division by a zero pitch is refused"
    );
}

#[test]
fn divide_rejects_a_quotient_that_overflows() {
    assert_eq!(
        gauge(0, 1).divide(Unit::MIN),
        Err(RoutingLayerGaugeError::ArithmeticOverflow),
        "i64::MIN - 1 does not fit"
    );
}

#[test]
fn track_number_counts_tracks_on_both_bounds() {
    assert_eq!(
        gauge(0, 10)
            .get_track_number(0, 100)
            .expect("the count is computed"),
        10,
        "tracks at 0..=90, the stop bound is exclusive"
    );
}

#[test]
fn track_number_skips_a_track_below_an_off_track_start() {
    assert_eq!(
        gauge(0, 10)
            .get_track_number(5, 100)
            .expect("the count is computed"),
        9,
        "tracks at 10..=90"
    );
}

#[test]
fn track_number_counts_an_off_track_stop() {
    assert_eq!(
        gauge(0, 10)
            .get_track_number(5, 95)
            .expect("the count is computed"),
        9,
        "tracks at 10..=90"
    );
}

#[test]
fn track_number_is_zero_between_two_tracks() {
    assert_eq!(
        gauge(0, 10)
            .get_track_number(1, 2)
            .expect("the count is computed"),
        0,
        "no track in between"
    );
}

#[test]
fn track_number_rejects_a_reversed_interval() {
    assert_eq!(
        gauge(0, 10).get_track_number(20, 10),
        Err(RoutingLayerGaugeError::InvalidInterval {
            start: 20,
            stop: 10
        }),
        "start must not exceed stop"
    );
}

#[test]
fn track_number_rejects_a_zero_pitch() {
    assert_eq!(
        gauge(0, 0).get_track_number(0, 10),
        Err(RoutingLayerGaugeError::ZeroPitch),
        "a zero pitch cannot be divided by"
    );
}

#[test]
fn track_number_rejects_a_start_whose_quotient_overflows() {
    assert_eq!(
        gauge(0, 1).get_track_number(Unit::MIN, 0),
        Err(RoutingLayerGaugeError::ArithmeticOverflow),
        "the start quotient does not fit"
    );
}

#[test]
fn track_number_rejects_a_stop_whose_quotient_overflows() {
    assert_eq!(
        gauge(Unit::MIN, 1).get_track_number(-1, 0),
        Err(RoutingLayerGaugeError::ArithmeticOverflow),
        "0 - i64::MIN does not fit once divided by 1"
    );
}

#[test]
fn track_number_rejects_a_count_beyond_u32() {
    assert_eq!(
        gauge(0, 1).get_track_number(0, 5_000_000_000),
        Err(RoutingLayerGaugeError::TrackCountOverflow),
        "five billion tracks do not fit in a u32"
    );
}

#[test]
fn track_index_exact_accepts_a_track_position() {
    assert_eq!(
        index(&gauge(0, 10), 30, RoundingMode::Exact),
        3,
        "30 is on track 3"
    );
}

#[test]
fn track_index_exact_rejects_an_off_track_position() {
    assert_eq!(
        gauge(0, 10).get_track_index(0, 1000, 33, RoundingMode::Exact),
        Err(RoutingLayerGaugeError::InexactTrackPosition {
            layer: "METAL2".to_owned(),
            position: 33,
        }),
        "33 is between two tracks"
    );
}

#[test]
fn track_index_is_relative_to_the_start() {
    assert_eq!(
        gauge(0, 10)
            .get_track_index(100, 1000, 130, RoundingMode::Exact)
            .expect("the track index is computed"),
        3,
        "130 is the third track from 100"
    );
}

#[test]
fn track_index_inferior_rounds_down() {
    assert_eq!(
        index(&gauge(0, 10), 39, RoundingMode::Inferior),
        3,
        "39 rounds to track 3"
    );
}

#[test]
fn track_index_superior_rounds_up_off_track() {
    assert_eq!(
        index(&gauge(0, 10), 31, RoundingMode::Superior),
        4,
        "31 rounds to track 4"
    );
}

#[test]
fn track_index_superior_keeps_an_on_track_position() {
    assert_eq!(
        index(&gauge(0, 10), 30, RoundingMode::Superior),
        3,
        "30 stays on track 3"
    );
}

#[test]
fn track_index_nearest_rounds_up_past_the_half_pitch() {
    assert_eq!(
        index(&gauge(0, 10), 36, RoundingMode::Nearest),
        4,
        "a modulo of 6 exceeds half the pitch"
    );
}

#[test]
fn track_index_nearest_rounds_down_at_the_half_pitch() {
    assert_eq!(
        index(&gauge(0, 10), 35, RoundingMode::Nearest),
        3,
        "a modulo of 5 does not exceed half the pitch"
    );
}

#[test]
fn track_index_below_the_start_is_negative() {
    assert_eq!(
        index(&gauge(0, 10), -3, RoundingMode::Inferior),
        -1,
        "-3 is in the interval before track 0"
    );
}

#[test]
fn track_index_superior_below_the_start_reaches_track_zero() {
    assert_eq!(
        index(&gauge(0, 10), -3, RoundingMode::Superior),
        0,
        "-3 rounds up to track 0"
    );
}

#[test]
fn track_index_nearest_below_the_start_compares_the_signed_modulo() {
    assert_eq!(
        index(&gauge(0, 10), -3, RoundingMode::Nearest),
        -1,
        "upstream quirk: the negative modulo never exceeds half the pitch"
    );
}

#[test]
fn track_index_of_a_negative_exact_multiple_is_one_lower() {
    assert_eq!(
        index(&gauge(0, 10), -10, RoundingMode::Exact),
        -2,
        "upstream quirk: -10 is reported as track -2"
    );
}

#[test]
fn track_index_rejects_a_zero_pitch() {
    assert_eq!(
        gauge(0, 0).get_track_index(0, 10, 5, RoundingMode::Inferior),
        Err(RoutingLayerGaugeError::ZeroPitch),
        "a zero pitch cannot be divided by"
    );
}

#[test]
fn track_index_rejects_a_relative_position_that_overflows() {
    assert_eq!(
        gauge(0, 10).get_track_index(-1, 10, Unit::MAX, RoundingMode::Inferior),
        Err(RoutingLayerGaugeError::ArithmeticOverflow),
        "i64::MAX - (-1) does not fit"
    );
}

#[test]
fn track_position_adds_pitch_offset_and_start() {
    assert_eq!(
        gauge(5, 10)
            .get_track_position(100, 3)
            .expect("the position is computed"),
        135,
        "3 * 10 + 5 + 100"
    );
}

#[test]
fn track_position_accepts_a_negative_index() {
    assert_eq!(
        gauge(5, 10)
            .get_track_position(0, -2)
            .expect("the position is computed"),
        -15,
        "-2 * 10 + 5"
    );
}

#[test]
fn track_position_rejects_an_overflow() {
    assert_eq!(
        gauge(0, 10).get_track_position(0, i64::MAX),
        Err(RoutingLayerGaugeError::ArithmeticOverflow),
        "i64::MAX * 10 does not fit"
    );
}

#[test]
fn track_position_at_snaps_to_the_rounded_track() {
    assert_eq!(
        gauge(0, 10)
            .get_track_position_at(0, 1000, 36, RoundingMode::Nearest)
            .expect("the position is computed"),
        40,
        "36 snaps to the track at 40"
    );
}

#[test]
fn track_position_at_propagates_an_inexact_position() {
    assert_eq!(
        gauge(0, 10).get_track_position_at(0, 1000, 36, RoundingMode::Exact),
        Err(RoutingLayerGaugeError::InexactTrackPosition {
            layer: "METAL2".to_owned(),
            position: 36,
        }),
        "an exact snap of an off-track position fails"
    );
}

#[test]
fn error_messages_match_upstream() {
    let cases = [
        (
            RoutingLayerGaugeError::ZeroPitch,
            "RoutingLayerGauge: track pitch is zero",
        ),
        (
            RoutingLayerGaugeError::ArithmeticOverflow,
            "RoutingLayerGauge: track arithmetic overflowed",
        ),
        (
            RoutingLayerGaugeError::InvalidInterval {
                start: 20,
                stop: 10,
            },
            "RoutingLayerGauge::getTrackNumber(): Invalid interval [20,10] given for track number calculation.",
        ),
        (
            RoutingLayerGaugeError::InexactTrackPosition {
                layer: "METAL2".to_owned(),
                position: 33,
            },
            "RoutingLayerGauge::getTrackIndex(): In gauge METAL2: Track position 33 do not exactly match a track.",
        ),
        (
            RoutingLayerGaugeError::TrackCountOverflow,
            "RoutingLayerGauge: track count exceeds u32::MAX",
        ),
        (
            RoutingLayerGaugeError::UnknownLayerGaugeType { value: 3 },
            "3 is not a Constant::LayerGaugeType value",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message, "message of {error:?}");
    }
}

#[test]
fn errors_are_std_errors_without_a_source() {
    let error: &dyn std::error::Error = &RoutingLayerGaugeError::ZeroPitch;
    assert!(
        error.source().is_none(),
        "the error has no underlying cause"
    );
}
