use maelstrom_concord::maelstrom::Unit;
use maelstrom_concord::maelstrom::crlcore::constants::Direction;
use maelstrom_concord::maelstrom::crlcore::routing_gauge::{
    RoutingGauge, RoutingGaugeDiagnostic, RoutingGaugeError,
};
use maelstrom_concord::maelstrom::crlcore::routing_layer_gauge::{
    LayerGaugeKind, RoutingLayerGauge, RoutingLayerGaugeParams,
};

type Spec = (&'static str, Direction, LayerGaugeKind, Unit);

const H: Direction = Direction::Horizontal;
const V: Direction = Direction::Vertical;

fn layer_gauge(spec: Spec) -> RoutingLayerGauge {
    let (layer, direction, kind, pitch) = spec;
    RoutingLayerGauge::new(
        layer,
        None,
        &RoutingLayerGaugeParams {
            direction,
            kind,
            depth: 0,
            density: 0.5,
            offset: pitch / 2,
            pitch,
            wire_width: pitch / 4,
            pwire_width: pitch / 3,
            via_width: pitch / 5,
            obstacle_dw: 1,
        },
    )
}

fn stack(specs: &[Spec]) -> RoutingGauge {
    let mut gauge = RoutingGauge::new("test");
    for spec in specs {
        let diagnostics = gauge
            .add_layer_gauge(layer_gauge(*spec), Some("VIA"))
            .expect("the layer gauge is added");
        assert!(diagnostics.is_empty(), "no diagnostic for {spec:?}");
    }
    gauge
}

fn default_stack() -> RoutingGauge {
    stack(&[
        ("ALU1", V, LayerGaugeKind::PinOnly, 100),
        ("ALU2", H, LayerGaugeKind::Default, 200),
        ("ALU3", V, LayerGaugeKind::Default, 300),
        ("ALU4", H, LayerGaugeKind::PowerSupply, 400),
    ])
}

fn pitched(pitches: &[Unit]) -> RoutingGauge {
    let mut gauge = RoutingGauge::new("pitched");
    let names = ["M1", "M2", "M3", "M4", "M5"];
    for (name, pitch) in names.iter().zip(pitches) {
        gauge
            .add_layer_gauge(
                layer_gauge((*name, H, LayerGaugeKind::Default, *pitch)),
                Some("VIA"),
            )
            .expect("the layer gauge is added");
    }
    gauge
}

#[test]
fn new_gauge_is_empty_symbolic_and_super_pitched() {
    let gauge = RoutingGauge::new("sxlib");
    assert_eq!(gauge.get_name(), "sxlib", "name is stored");
    assert!(gauge.is_symbolic(), "a new gauge is symbolic");
    assert!(gauge.is_super_pitched(), "a new gauge is super pitched");
    assert_eq!(gauge.get_depth(), 0, "a new gauge has no layer");
    assert_eq!(
        gauge.get_usable_layers(),
        0,
        "a new gauge has no usable layer"
    );
    assert_eq!(
        gauge.get_first_routing_layer(),
        0,
        "routing starts at layer 0"
    );
    assert!(gauge.is_two_metals(), "fewer than three usable layers");
}

#[test]
fn nlayerdepth_is_the_maximum_size() {
    assert_eq!(
        RoutingGauge::NLAYERDEPTH,
        usize::MAX,
        "upstream marker value"
    );
}

#[test]
fn set_symbolic_replaces_the_flag() {
    let mut gauge = RoutingGauge::new("sxlib");
    gauge.set_symbolic(false);
    assert!(!gauge.is_symbolic(), "the gauge is now real");
}

#[test]
fn add_layer_gauge_stores_gauges_bottom_first() {
    let gauge = default_stack();
    let layers: Vec<&str> = gauge
        .get_layer_gauges()
        .iter()
        .map(RoutingLayerGauge::get_layer)
        .collect();
    assert_eq!(layers, ["ALU1", "ALU2", "ALU3", "ALU4"], "insertion order");
    assert_eq!(gauge.get_depth(), 4, "depth counts gauges");
}

#[test]
fn add_layer_gauge_counts_default_layers_only() {
    assert_eq!(
        default_stack().get_usable_layers(),
        2,
        "PinOnly and PowerSupply layers are not usable"
    );
}

#[test]
fn gauge_with_three_default_layers_is_not_two_metals() {
    let gauge = stack(&[
        ("M1", H, LayerGaugeKind::Default, 10),
        ("M2", V, LayerGaugeKind::Default, 10),
        ("M3", H, LayerGaugeKind::Default, 10),
    ]);
    assert!(!gauge.is_two_metals(), "three usable layers");
}

#[test]
fn add_layer_gauge_ignores_the_via_of_the_first_gauge() {
    let mut gauge = RoutingGauge::new("test");
    let diagnostics = gauge
        .add_layer_gauge(layer_gauge(("M1", H, LayerGaugeKind::Default, 10)), None)
        .expect("the layer gauge is added");
    assert!(diagnostics.is_empty(), "the first gauge needs no via");
    assert_eq!(gauge.get_contact_layer(0), None, "no via is recorded");
}

#[test]
fn add_layer_gauge_records_the_via_between_layers() {
    let gauge = default_stack();
    assert_eq!(gauge.get_contact_layer(0), Some("VIA"), "via above ALU1");
    assert_eq!(gauge.get_contact_layer(2), Some("VIA"), "via above ALU3");
}

#[test]
fn add_layer_gauge_reports_a_missing_via() {
    let mut gauge = stack(&[("M1", H, LayerGaugeKind::Default, 10)]);
    let diagnostics = gauge
        .add_layer_gauge(layer_gauge(("M2", V, LayerGaugeKind::Default, 10)), None)
        .expect("the layer gauge is added");
    assert_eq!(
        diagnostics,
        [RoutingGaugeDiagnostic::MissingViaLayer {
            lower_layer: "M1".to_owned(),
            upper_layer: "M2".to_owned(),
        }],
        "the unresolved via is reported"
    );
    assert_eq!(gauge.get_depth(), 2, "the gauge is added anyway");
    assert_eq!(gauge.get_contact_layer(0), None, "the via stays unresolved");
}

#[test]
fn add_layer_gauge_rejects_a_duplicate_layer() {
    let mut gauge = default_stack();
    let before = gauge.clone();
    let error = gauge
        .add_layer_gauge(
            layer_gauge(("ALU2", V, LayerGaugeKind::Default, 5)),
            Some("VIA"),
        )
        .expect_err("a second gauge for ALU2 is refused");
    assert_eq!(
        error,
        RoutingGaugeError::DuplicateLayerGauge {
            layer: "ALU2".to_owned(),
            gauge: "test".to_owned(),
        },
        "the duplicate is named"
    );
    assert_eq!(gauge, before, "a refused gauge leaves the stack unchanged");
}

#[test]
fn bottom_layers_move_the_first_routing_layer() {
    let gauge = stack(&[
        ("L0", H, LayerGaugeKind::BottomPowerSupply, 10),
        ("L1", V, LayerGaugeKind::Unusable, 10),
        ("L2", H, LayerGaugeKind::Default, 10),
    ]);
    assert_eq!(gauge.get_first_routing_layer(), 2, "two bottom layers");
    assert_eq!(gauge.get_usable_layers(), 1, "bottom layers are not usable");
}

#[test]
fn bottom_layer_above_a_usable_layer_is_reported_and_not_skipped() {
    let mut gauge = stack(&[("M1", H, LayerGaugeKind::Default, 10)]);
    let diagnostics = gauge
        .add_layer_gauge(
            layer_gauge(("M2", V, LayerGaugeKind::Unusable, 10)),
            Some("VIA"),
        )
        .expect("the layer gauge is added");
    assert_eq!(
        diagnostics,
        [RoutingGaugeDiagnostic::MisplacedBottomLayer {
            layer: "M2".to_owned(),
        }],
        "the misplaced layer is reported"
    );
    assert_eq!(
        gauge.get_first_routing_layer(),
        0,
        "routing still starts at 0"
    );
}

#[test]
fn bottom_type_changes_neither_counter() {
    let gauge = stack(&[("M1", H, LayerGaugeKind::Bottom, 10)]);
    assert_eq!(gauge.get_first_routing_layer(), 0, "Bottom is not skipped");
    assert_eq!(gauge.get_usable_layers(), 0, "Bottom is not usable");
}

#[test]
fn integer_pitch_ratios_keep_the_gauge_super_pitched() {
    assert!(
        pitched(&[10, 10, 10, 20]).is_super_pitched(),
        "20 is a multiple of the pitch two layers below"
    );
}

#[test]
fn fractional_pitch_ratio_clears_super_pitched() {
    assert!(
        !pitched(&[10, 10, 10, 15]).is_super_pitched(),
        "15 / 10 is not an integer"
    );
}

#[test]
fn pitch_ratio_is_not_checked_for_the_third_layer() {
    assert!(
        pitched(&[10, 10, 15]).is_super_pitched(),
        "upstream only checks from the fourth layer"
    );
}

#[test]
fn super_pitched_stays_cleared_once_lost() {
    assert!(
        !pitched(&[10, 10, 10, 15, 15]).is_super_pitched(),
        "a later integer ratio does not restore the flag"
    );
}

#[test]
fn zero_reference_pitch_keeps_the_gauge_super_pitched() {
    assert!(
        pitched(&[10, 0, 10, 10]).is_super_pitched(),
        "an infinite ratio is not a fractional one"
    );
}

#[test]
fn is_hv_follows_the_first_default_layer() {
    let gauge = default_stack();
    assert_eq!(gauge.is_hv(), Ok(true), "ALU2 is the first Default layer");
    assert_eq!(gauge.is_vh(), Ok(false), "ALU2 is not vertical");
}

#[test]
fn is_vh_follows_the_first_default_layer() {
    let gauge = stack(&[("M1", V, LayerGaugeKind::Default, 10)]);
    assert_eq!(gauge.is_vh(), Ok(true), "M1 is vertical");
    assert_eq!(gauge.is_hv(), Ok(false), "M1 is not horizontal");
}

#[test]
fn is_hv_requires_a_default_layer() {
    let gauge = stack(&[("M1", H, LayerGaugeKind::PinOnly, 10)]);
    assert_eq!(
        gauge.is_hv(),
        Err(RoutingGaugeError::MissingDefaultLayerGauge),
        "no Default layer"
    );
}

#[test]
fn is_vh_requires_a_default_layer() {
    assert_eq!(
        RoutingGauge::new("empty").is_vh(),
        Err(RoutingGaugeError::MissingDefaultLayerGauge),
        "an empty gauge has no Default layer"
    );
}

#[test]
fn first_routing_gauge_is_the_first_default_layer() {
    let gauge = default_stack();
    assert_eq!(
        gauge
            .get_first_routing_gauge()
            .map(RoutingLayerGauge::get_layer),
        Some("ALU2"),
        "PinOnly ALU1 is skipped"
    );
}

#[test]
fn first_routing_gauge_is_absent_without_a_default_layer() {
    assert_eq!(
        RoutingGauge::new("empty").get_first_routing_gauge(),
        None,
        "nothing to return"
    );
}

#[test]
fn power_supply_gauge_is_the_topmost_power_supply_layer() {
    let gauge = stack(&[
        ("M1", H, LayerGaugeKind::PowerSupply, 10),
        ("M2", V, LayerGaugeKind::PowerSupply, 10),
        ("M3", H, LayerGaugeKind::Default, 10),
    ]);
    assert_eq!(
        gauge
            .get_power_supply_gauge()
            .map(RoutingLayerGauge::get_layer),
        Some("M2"),
        "the scan starts from the top"
    );
    assert!(gauge.has_power_supply(), "a power supply layer exists");
}

#[test]
fn gauge_without_power_supply_layer_has_none() {
    let gauge = stack(&[("M1", H, LayerGaugeKind::Default, 10)]);
    assert_eq!(gauge.get_power_supply_gauge(), None, "no gauge to return");
    assert!(!gauge.has_power_supply(), "no power supply layer");
}

#[test]
fn horizontal_and_vertical_gauges_skip_the_pin_only_layer() {
    let gauge = stack(&[
        ("L0", H, LayerGaugeKind::Unusable, 10),
        ("L1", H, LayerGaugeKind::PinOnly, 20),
        ("L2", V, LayerGaugeKind::Default, 30),
        ("L3", H, LayerGaugeKind::Default, 40),
    ]);
    assert_eq!(
        gauge
            .get_horizontal_gauge()
            .map(RoutingLayerGauge::get_layer),
        Some("L3"),
        "the unusable bottom and the PinOnly layer are passed over"
    );
    assert_eq!(
        gauge.get_vertical_gauge().map(RoutingLayerGauge::get_layer),
        Some("L2"),
        "the first vertical layer"
    );
    assert_eq!(gauge.get_horizontal_pitch(), Ok(40), "pitch of L3");
    assert_eq!(gauge.get_vertical_pitch(), Ok(30), "pitch of L2");
}

#[test]
fn directional_gauge_falls_back_to_the_first_pin_only_layer() {
    let gauge = stack(&[
        ("L0", H, LayerGaugeKind::PinOnly, 10),
        ("L1", H, LayerGaugeKind::PinOnly, 20),
        ("L2", V, LayerGaugeKind::Default, 30),
    ]);
    assert_eq!(
        gauge
            .get_horizontal_gauge()
            .map(RoutingLayerGauge::get_layer),
        Some("L0"),
        "the first PinOnly layer wins"
    );
}

#[test]
fn horizontal_pitch_requires_a_horizontal_layer() {
    let gauge = stack(&[("M1", V, LayerGaugeKind::Default, 10)]);
    assert_eq!(
        gauge.get_horizontal_pitch(),
        Err(RoutingGaugeError::MissingHorizontalGauge),
        "only a vertical layer exists"
    );
    assert_eq!(gauge.get_horizontal_gauge(), None, "no horizontal gauge");
}

#[test]
fn vertical_pitch_requires_a_vertical_layer() {
    let gauge = stack(&[("M1", H, LayerGaugeKind::Default, 10)]);
    assert_eq!(
        gauge.get_vertical_pitch(),
        Err(RoutingGaugeError::MissingVerticalGauge),
        "only a horizontal layer exists"
    );
    assert_eq!(gauge.get_vertical_gauge(), None, "no vertical gauge");
}

#[test]
fn to_routing_depth_adds_the_first_routing_layer() {
    let gauge = stack(&[
        ("L0", H, LayerGaugeKind::Unusable, 10),
        ("L1", V, LayerGaugeKind::Default, 10),
    ]);
    assert_eq!(gauge.to_routing_depth(3), Ok(4), "1 + 3");
}

#[test]
fn to_routing_depth_rejects_an_overflow() {
    let gauge = stack(&[("L0", H, LayerGaugeKind::Unusable, 10)]);
    assert_eq!(
        gauge.to_routing_depth(usize::MAX),
        Err(RoutingGaugeError::ArithmeticOverflow),
        "1 + usize::MAX does not fit"
    );
}

#[test]
fn layer_lookups_by_name_find_gauge_and_depth() {
    let gauge = default_stack();
    assert_eq!(
        gauge
            .get_layer_gauge_by_layer("ALU3")
            .map(RoutingLayerGauge::get_pitch),
        Some(300),
        "gauge of ALU3"
    );
    assert_eq!(gauge.get_layer_depth("ALU3"), Some(2), "depth of ALU3");
    assert_eq!(
        gauge.get_via_depth("ALU3"),
        Some(2),
        "via depth of its bottom"
    );
}

#[test]
fn layer_lookups_by_name_miss_unknown_layers() {
    let gauge = default_stack();
    assert_eq!(gauge.get_layer_gauge_by_layer("X"), None, "no gauge");
    assert_eq!(gauge.get_layer_depth("X"), None, "no depth");
    assert_eq!(gauge.get_via_depth("X"), None, "no via depth");
    assert_eq!(gauge.get_layer_type("X"), None, "no type");
    assert_eq!(gauge.get_layer_direction("X"), None, "no direction");
}

#[test]
fn layer_type_and_direction_by_name() {
    let gauge = default_stack();
    assert_eq!(
        gauge.get_layer_type("ALU1"),
        Some(LayerGaugeKind::PinOnly),
        "ALU1 is PinOnly"
    );
    assert_eq!(
        gauge.get_layer_direction("ALU1"),
        Some(V),
        "ALU1 is vertical"
    );
}

#[test]
fn dimensions_by_name_come_from_the_layer_gauge() {
    let gauge = default_stack();
    assert_eq!(gauge.get_pitch("ALU2"), 200, "pitch");
    assert_eq!(gauge.get_offset("ALU2"), 100, "offset");
    assert_eq!(gauge.get_wire_width("ALU2"), 50, "wire width");
    assert_eq!(
        gauge.get_pwire_width("ALU2"),
        66,
        "perpendicular wire width"
    );
    assert_eq!(gauge.get_via_width("ALU2"), 40, "via width");
}

#[test]
fn dimensions_by_name_are_zero_for_unknown_layers() {
    let gauge = default_stack();
    assert_eq!(gauge.get_pitch("X"), 0, "pitch");
    assert_eq!(gauge.get_offset("X"), 0, "offset");
    assert_eq!(gauge.get_wire_width("X"), 0, "wire width");
    assert_eq!(gauge.get_pwire_width("X"), 0, "perpendicular wire width");
    assert_eq!(gauge.get_via_width("X"), 0, "via width");
}

#[test]
fn has_layer_accepts_routing_layers() {
    assert!(
        default_stack().has_layer("ALU2", None),
        "ALU2 is in the gauge"
    );
}

#[test]
fn has_layer_accepts_a_via_through_its_bottom_layer() {
    assert!(
        default_stack().has_layer("via_alu2_alu3", Some("ALU2")),
        "the via sits on ALU2"
    );
}

#[test]
fn has_layer_rejects_unknown_layers() {
    let gauge = default_stack();
    assert!(!gauge.has_layer("X", None), "X is unknown");
    assert!(
        !gauge.has_layer("via_x_y", Some("X")),
        "the via bottom is unknown"
    );
}

#[test]
fn layer_gauge_by_depth_is_bounded() {
    let gauge = default_stack();
    assert_eq!(
        gauge
            .get_layer_gauge_by_depth(1)
            .map(RoutingLayerGauge::get_layer),
        Some("ALU2"),
        "depth 1"
    );
    assert_eq!(
        gauge.get_layer_gauge_by_depth(4),
        None,
        "depth 4 is out of range"
    );
}

#[test]
fn routing_layer_by_depth_is_bounded() {
    let gauge = default_stack();
    assert_eq!(gauge.get_routing_layer(3), Some("ALU4"), "depth 3");
    assert_eq!(gauge.get_routing_layer(4), None, "depth 4 is out of range");
}

#[test]
fn contact_layer_by_depth_is_bounded() {
    let gauge = default_stack();
    assert_eq!(gauge.get_contact_layer(2), Some("VIA"), "last via");
    assert_eq!(
        gauge.get_contact_layer(3),
        None,
        "no via above the top layer"
    );
}

#[test]
fn dimensions_by_depth_come_from_the_layer_gauge() {
    let gauge = default_stack();
    assert_eq!(
        gauge.get_layer_type_at_depth(1),
        Ok(LayerGaugeKind::Default),
        "type"
    );
    assert_eq!(gauge.get_layer_direction_at_depth(1), Ok(H), "direction");
    assert_eq!(gauge.get_layer_pitch(1), Ok(200), "pitch");
    assert_eq!(gauge.get_layer_offset(1), Ok(100), "offset");
    assert_eq!(gauge.get_layer_wire_width(1), Ok(50), "wire width");
    assert_eq!(gauge.get_layer_pwire_width(1), Ok(66), "pwire width");
    assert_eq!(gauge.get_via_width_at_depth(1), Ok(40), "via width");
}

#[test]
fn dimensions_by_depth_reject_an_out_of_range_depth() {
    let gauge = default_stack();
    let expected = RoutingGaugeError::LayerGaugeDepthOutOfRange { depth: 9 };
    assert_eq!(
        gauge.get_layer_type_at_depth(9),
        Err(expected.clone()),
        "type"
    );
    assert_eq!(
        gauge.get_layer_direction_at_depth(9),
        Err(expected.clone()),
        "direction"
    );
    assert_eq!(gauge.get_layer_pitch(9), Err(expected.clone()), "pitch");
    assert_eq!(gauge.get_layer_offset(9), Err(expected.clone()), "offset");
    assert_eq!(
        gauge.get_layer_wire_width(9),
        Err(expected.clone()),
        "wire width"
    );
    assert_eq!(
        gauge.get_layer_pwire_width(9),
        Err(expected.clone()),
        "pwire width"
    );
    assert_eq!(gauge.get_via_width_at_depth(9), Err(expected), "via width");
}

#[test]
fn clone_is_an_independent_deep_copy() {
    let gauge = default_stack();
    let mut copy = gauge.clone();
    assert_eq!(copy, gauge, "the clone starts equal");
    copy.set_symbolic(false);
    copy.add_layer_gauge(
        layer_gauge(("ALU5", V, LayerGaugeKind::Default, 500)),
        Some("VIA"),
    )
    .expect("the layer gauge is added");
    assert!(gauge.is_symbolic(), "the original keeps its flag");
    assert_eq!(gauge.get_depth(), 4, "the original keeps its layers");
}

#[test]
fn check_connexity_accepts_an_empty_gauge() {
    assert!(
        RoutingGauge::new("empty").check_connexity().is_empty(),
        "nothing to check"
    );
}

#[test]
fn check_connexity_accepts_a_pin_only_bottom_layer() {
    assert!(
        default_stack().check_connexity().is_empty(),
        "only the first layer is PinOnly and every via exists"
    );
}

#[test]
fn check_connexity_reports_a_missing_via() {
    let mut gauge = stack(&[("M1", H, LayerGaugeKind::Default, 10)]);
    gauge
        .add_layer_gauge(layer_gauge(("M2", V, LayerGaugeKind::Default, 10)), None)
        .expect("the layer gauge is added");
    assert_eq!(
        gauge.check_connexity(),
        [RoutingGaugeDiagnostic::DisconnectedLayers {
            lower_layer: "M1".to_owned(),
            upper_layer: "M2".to_owned(),
        }],
        "the gap is reported"
    );
}

#[test]
fn check_connexity_reports_an_upper_pin_only_layer() {
    let gauge = stack(&[
        ("M1", H, LayerGaugeKind::Default, 10),
        ("M2", V, LayerGaugeKind::Default, 10),
        ("M3", H, LayerGaugeKind::PinOnly, 10),
    ]);
    assert_eq!(
        gauge.check_connexity(),
        [RoutingGaugeDiagnostic::PinOnlyAboveBottom {
            layer: "M3".to_owned(),
            depth: 2,
        }],
        "the PinOnly layer is reported with its depth"
    );
}

#[test]
fn check_connexity_reports_a_gap_before_a_pin_only_layer() {
    let mut gauge = stack(&[("M1", H, LayerGaugeKind::Default, 10)]);
    gauge
        .add_layer_gauge(layer_gauge(("M2", V, LayerGaugeKind::PinOnly, 10)), None)
        .expect("the layer gauge is added");
    assert_eq!(
        gauge.check_connexity(),
        [
            RoutingGaugeDiagnostic::DisconnectedLayers {
                lower_layer: "M1".to_owned(),
                upper_layer: "M2".to_owned(),
            },
            RoutingGaugeDiagnostic::PinOnlyAboveBottom {
                layer: "M2".to_owned(),
                depth: 1,
            },
        ],
        "the gap comes first, as upstream"
    );
}

#[test]
fn error_messages_are_descriptive() {
    let cases = [
        (
            RoutingGaugeError::DuplicateLayerGauge {
                layer: "ALU2".to_owned(),
                gauge: "sxlib".to_owned(),
            },
            "RoutingGauge::AddLayerGauge() :\n\n    Attempt to re-define layer gauge ALU2 in routing gauge sxlib.\n",
        ),
        (
            RoutingGaugeError::LayerGaugeDepthOutOfRange { depth: 9 },
            "RoutingGauge: no layer gauge at depth 9",
        ),
        (
            RoutingGaugeError::MissingDefaultLayerGauge,
            "RoutingGauge: no layer gauge has the Default type",
        ),
        (
            RoutingGaugeError::MissingHorizontalGauge,
            "RoutingGauge: no horizontal layer gauge",
        ),
        (
            RoutingGaugeError::MissingVerticalGauge,
            "RoutingGauge: no vertical layer gauge",
        ),
        (
            RoutingGaugeError::ArithmeticOverflow,
            "RoutingGauge: depth computation overflowed",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message, "message of {error:?}");
    }
}

#[test]
fn errors_are_std_errors_without_a_source() {
    let error: &dyn std::error::Error = &RoutingGaugeError::ArithmeticOverflow;
    assert!(
        error.source().is_none(),
        "the error has no underlying cause"
    );
}

#[test]
fn diagnostic_messages_are_descriptive() {
    let cases = [
        (
            RoutingGaugeDiagnostic::MissingViaLayer {
                lower_layer: "M1".to_owned(),
                upper_layer: "M2".to_owned(),
            },
            "RoutingGauge::addLayerGauge(): Can't find a VIA between Gauge layers M1 and M2.",
        ),
        (
            RoutingGaugeDiagnostic::MisplacedBottomLayer {
                layer: "M2".to_owned(),
            },
            "RoutingGauge::addLayerGauge(): BottomPowerSupply & Unusable must be at the bottom M2.",
        ),
        (
            RoutingGaugeDiagnostic::DisconnectedLayers {
                lower_layer: "M1".to_owned(),
                upper_layer: "M2".to_owned(),
            },
            "Gap in routing gauge: M1 and M2 are not contiguous.",
        ),
        (
            RoutingGaugeDiagnostic::PinOnlyAboveBottom {
                layer: "M3".to_owned(),
                depth: 2,
            },
            "In routing gauge: only first layer can be PinOnly.\n          (M3  at depth 2)",
        ),
    ];
    for (diagnostic, message) in cases {
        assert_eq!(diagnostic.to_string(), message, "message of {diagnostic:?}");
    }
}
