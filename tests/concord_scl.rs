use std::ffi::c_long;
use std::sync::Arc;

use maelstrom_concord::concord::mbk::util::namealloc;
use maelstrom_concord::concord::scl::*;

#[test]
fn layout_constants_match_upstream_values() {
    assert_eq!(
        [
            SCP_BOX_MIN_DX,
            SCP_BOX_CON_BASE_Y,
            SCP_BOX_CON_STEP_Y,
            SCP_BOX_CON_X,
            SCP_BOX_STEP_Y,
            SCP_CON_STEP_Y,
            SCP_CELL_MIN_DX,
            SCP_PRIMARY_CON_DX,
            SCP_PRIMARY_CON_DY,
            SCP_CON_DY,
            SCP_CLUSTER_ROUTE_STEP_X,
        ],
        [8, 2, 4, 0, 5, 3, 2, 3, 2, 2, 2],
        "SCL placement constants should preserve the installed header values"
    );
}

#[test]
fn source_type_and_property_identifiers_match_upstream_values() {
    assert_eq!(
        (
            [SCH_FROM_LOFIG, SCH_FROM_BEFIG],
            [SCH_NET_TYPE, SCH_BOX_TYPE],
            [SCH_ROOT_CON_BOX, SCH_ROOT_CON_FIG],
            [
                SCH_SOURCE_LOSIG,
                SCH_SOURCE_LOINS,
                SCH_SOURCE_LOCON,
                SCH_SOURCE_LOFIG,
                SCH_SOURCE_LOTRS,
                SCH_SOURCE_BEPOR,
                SCH_SOURCE_BEAUX,
                SCH_SOURCE_BEREG,
                SCH_SOURCE_BEBUX,
                SCH_SOURCE_BEBUS,
                SCH_SOURCE_BEOUT,
                SCH_SOURCE_BEFIG,
            ],
        ),
        (
            [1, 2],
            [0x9000_0020, 0x9000_0200],
            [1, 2],
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
        ),
        "SCL source codes and user-property identifiers should retain the C header values"
    );
}

#[test]
fn box_masks_match_upstream_bits() {
    assert_eq!(
        [
            SCH_BOX_TAGED,
            SCH_BOX_CLUSTERED,
            SCH_BOX_CLUSTER,
            SCH_BOX_CLUSTER_NET,
            SCH_BOX_TRANSPARENCE,
            SCH_BOX_RETAGED,
            SCH_BOX_PLACED,
        ],
        [
            c_long::from(0x0001),
            c_long::from(0x0002),
            c_long::from(0x0004),
            c_long::from(0x0008),
            c_long::from(0x0010),
            c_long::from(0x0020),
            c_long::from(0x0040),
        ],
        "SCL box masks should preserve their C long bit assignments"
    );
}

#[test]
fn connector_masks_match_upstream_field_widths_and_values() {
    assert_eq!(
        (
            [
                SCH_CON_IN,
                SCH_CON_OUT,
                SCH_CON_VEC,
                SCH_CON_EXTERNAL,
                SCH_CON_INTERNAL,
                SCH_CON_VEC_FIRST,
                SCH_CON_VEC_LAST,
            ],
            [SCH_CON_TAGED, SCH_CON_PLACED],
            [SCH_NET_CANAL, SCH_NET_MAXDIR, SCH_NET_MINDIR],
        ),
        (
            [1_u16, 2, 4, 8, 16, 32, 64],
            [c_long::from(0x0100), c_long::from(0x0200)],
            [c_long::from(0x0f), c_long::from(0x20), c_long::from(0x10)],
        ),
        "SCL connector type and long flag masks should preserve their separate fields"
    );
}

#[test]
fn box_flag_helpers_set_test_and_clear_every_upstream_bit() {
    let mut flags = SchBoxFlags::empty();
    flags.set_tagged();
    flags.set_clustered();
    flags.set_cluster();
    flags.set_cluster_net();
    flags.set_transparent();
    flags.set_retagged();
    flags.set_placed();
    let all_flags = flags.bits();
    let states_after_set = [
        flags.is_tagged(),
        flags.is_clustered(),
        flags.is_cluster(),
        flags.is_cluster_net(),
        flags.is_transparent(),
        flags.is_retagged(),
        flags.is_placed(),
    ];

    flags.clear_tagged();
    flags.clear_clustered();
    flags.clear_cluster();
    flags.clear_cluster_net();
    flags.clear_transparent();
    flags.clear_retagged();
    flags.clear_placed();

    assert_eq!(
        (all_flags, states_after_set, flags.bits()),
        (
            SCH_BOX_TAGED
                | SCH_BOX_CLUSTERED
                | SCH_BOX_CLUSTER
                | SCH_BOX_CLUSTER_NET
                | SCH_BOX_TRANSPARENCE
                | SCH_BOX_RETAGED
                | SCH_BOX_PLACED,
            [true, true, true, true, true, true, true],
            c_long::from(0),
        ),
        "box flag helpers should operate on each independent upstream mask"
    );
}

#[test]
fn connector_type_helpers_set_test_and_clear_every_upstream_bit() {
    let mut connector_type = SchConnectorType::empty();
    connector_type.set_input();
    connector_type.set_output();
    connector_type.set_vector();
    connector_type.set_external();
    connector_type.set_internal();
    connector_type.set_vector_first();
    connector_type.set_vector_last();
    let all_flags = connector_type.bits();
    let states_after_set = [
        connector_type.is_input(),
        connector_type.is_output(),
        connector_type.is_vector(),
        connector_type.is_external(),
        connector_type.is_internal(),
        connector_type.is_vector_first(),
        connector_type.is_vector_last(),
    ];

    connector_type.clear_input();
    connector_type.clear_output();
    connector_type.clear_vector();
    connector_type.clear_external();
    connector_type.clear_internal();
    connector_type.clear_vector_first();
    connector_type.clear_vector_last();

    assert_eq!(
        (all_flags, states_after_set, connector_type.bits()),
        (
            [
                SCH_CON_IN,
                SCH_CON_OUT,
                SCH_CON_VEC,
                SCH_CON_EXTERNAL,
                SCH_CON_INTERNAL,
                SCH_CON_VEC_FIRST,
                SCH_CON_VEC_LAST
            ]
            .into_iter()
            .fold(0_u16, |combined, flag| combined | flag),
            [true, true, true, true, true, true, true],
            0_u16
        ),
        "connector type helpers should operate on the unsigned-short type field"
    );
}

#[test]
fn empty_connector_flags_start_with_no_bits_set() {
    let flags = SchConnectorFlags::empty();

    assert_eq!(
        flags.bits(),
        c_long::from(0),
        "empty connector flags should start with no bits set"
    );
}

#[test]
fn connector_flag_helpers_preserve_other_bits() {
    let mut flags = SchConnectorFlags::from_bits(c_long::from(0x4000));
    flags.set_tagged();
    flags.set_placed();
    let both_set = (flags.is_tagged(), flags.is_placed());
    flags.clear_tagged();
    flags.clear_placed();

    assert_eq!(
        (both_set, flags.is_tagged(), flags.is_placed(), flags.bits()),
        ((true, true), false, false, c_long::from(0x4000)),
        "connector flag operations should preserve unrelated C long bits"
    );
}

#[test]
fn net_flags_manage_canal_and_direction_bits_independently() {
    let mut flags = SchNetFlags::empty();
    flags.set_canal();
    flags.set_max_output();
    flags.set_min_output();
    let direction_type = flags.direction_type();
    let canal_set = flags.has_canal();
    flags.clear_canal();
    flags.clear_direction();

    assert_eq!(
        (
            canal_set,
            direction_type,
            flags.has_canal(),
            flags.direction_type(),
            flags.bits(),
        ),
        (
            true,
            SCH_NET_MAXDIR | SCH_NET_MINDIR,
            false,
            c_long::from(0),
            c_long::from(0),
        ),
        "net flag helpers should set, inspect, and clear canal and direction masks"
    );
}

#[test]
fn wrapping_existing_flags_preserves_unknown_bits() {
    let box_flags = SchBoxFlags::from_bits(c_long::from(0x4000));
    let connector_type = SchConnectorType::from_bits(0x8000);
    let net_flags = SchNetFlags::from_bits(c_long::from(0x8000));

    assert_eq!(
        (box_flags.bits(), connector_type.bits(), net_flags.bits()),
        (c_long::from(0x4000), 0x8000, c_long::from(0x8000)),
        "typed SCL wrappers should preserve unknown bits from existing C records"
    );
}

#[test]
fn vector_name_interns_radical_and_parses_index() {
    let (radical, index) = get_vector_name("VDD 3")
        .expect("index should be in range")
        .expect("space-separated vector name");

    assert_eq!((&*radical, index), ("vdd", 3));
    assert!(Arc::ptr_eq(&radical, &namealloc("vdd")));
}

#[test]
fn vector_name_index_follows_atoi_semantics() {
    let cases = [
        ("bus 12x", "bus", 12),
        ("bus abc", "bus", 0),
        ("bus   -4", "bus", -4),
        ("bus +5", "bus", 5),
        ("bus\t 7", "bus\t", 7),
        ("a 1 2", "a", 1),
    ];

    for (vector, expected_radical, expected_index) in cases {
        let (radical, index) = get_vector_name(vector)
            .expect("index should be in range")
            .expect("vector name has a space");
        assert_eq!(
            (&*radical, index),
            (expected_radical, expected_index),
            "vector name {vector:?} should split like getschvectorname"
        );
    }
}

#[test]
fn vector_name_without_space_is_rejected() {
    assert!(
        get_vector_name("VDD")
            .expect("missing separator is not an error")
            .is_none(),
        "a name without a space should not be a vector"
    );
}

#[test]
fn vector_name_index_outside_c_int_range_is_rejected() {
    assert!(
        matches!(
            get_vector_name("bus 2147483648"),
            Err(VectorNameError::IndexOutOfRange { .. })
        ),
        "an index beyond the C int range should be rejected as IndexOutOfRange"
    );
}
