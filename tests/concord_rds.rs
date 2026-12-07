use maelstrom_concord::concord::rds::{
    ALL_LAYER_COUNT, DELETED_FLAG, END_EQUI_FLAG, EQUI_FLAG, FIGURE_RECTANGLE_FLAG, RdsError,
    RdsGrid, RdsLayer, RdsRectangle, RdsTransform,
};

#[test]
fn layer_codes_round_trip_the_complete_upstream_table() {
    for code in 0..ALL_LAYER_COUNT {
        let layer = RdsLayer::from_code(code).expect("every declared RDS layer code should exist");
        assert_eq!(layer.code(), code, "RDS layer codes should round-trip");
    }
    assert_eq!(RdsLayer::from_code(ALL_LAYER_COUNT), None);
    assert_eq!(ALL_LAYER_COUNT, 72);
}

#[test]
fn transform_codes_round_trip_all_eight_upstream_symmetries() {
    for code in 0..8 {
        let transform =
            RdsTransform::from_code(code).expect("every declared RDS symmetry code should exist");
        assert_eq!(
            transform.code(),
            code,
            "RDS symmetry codes should round-trip"
        );
    }
    assert_eq!(RdsTransform::from_code(8), None);
}

#[test]
fn symmetry_composition_matches_the_complete_upstream_table() {
    let expected_codes = [
        [0, 1, 2, 3, 4, 5, 6, 7],
        [1, 2, 3, 0, 7, 4, 5, 6],
        [2, 3, 0, 1, 6, 7, 4, 5],
        [3, 0, 1, 2, 5, 6, 7, 4],
        [4, 5, 6, 7, 0, 1, 2, 3],
        [5, 6, 7, 4, 3, 0, 1, 2],
        [6, 7, 4, 5, 2, 3, 0, 1],
        [7, 4, 5, 6, 1, 2, 3, 0],
    ];

    let transforms = [
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
    ];

    for (current_index, current) in transforms.iter().copied().enumerate() {
        for (next_index, next) in transforms.iter().copied().enumerate() {
            let expected_code = expected_codes[current_index][next_index];
            let expected = RdsTransform::from_code(expected_code)
                .expect("every upstream composition should produce a symmetry");
            assert_eq!(
                current.then(next),
                expected,
                "symmetry composition should match the upstream table entry"
            );
        }
    }
}

#[test]
fn applyrdssym_matches_upstream_rectangle_formulas_and_preserves_metadata() {
    let rectangle = RdsRectangle::new(RdsLayer::Alu1, 2, 3, 5, 7, Some("metal"));
    let cases = [
        (RdsTransform::Identity, (12, 23, 5, 7)),
        (RdsTransform::RotatePositive, (0, 22, 7, 5)),
        (RdsTransform::MirrorXY, (3, 10, 5, 7)),
        (RdsTransform::RotateNegative, (13, 13, 7, 5)),
        (RdsTransform::MirrorX, (3, 23, 5, 7)),
        (RdsTransform::MirrorRotateNegative, (0, 13, 7, 5)),
        (RdsTransform::MirrorY, (12, 10, 5, 7)),
        (RdsTransform::MirrorRotatePositive, (13, 22, 7, 5)),
    ];

    for (transform, expected) in cases {
        let actual = transform
            .apply(rectangle.clone(), 10, 20)
            .expect("ordinary coordinates should transform without overflow");
        assert_eq!(
            (actual.x(), actual.y(), actual.width(), actual.height()),
            expected,
            "RDS symmetry should match its source formula"
        );
        assert_eq!(actual.layer(), RdsLayer::Alu1);
        assert_eq!(actual.name(), Some("metal"));
    }
}

#[test]
fn symmetry_transformation_reports_coordinate_overflow() {
    let x_overflow = RdsRectangle::new(RdsLayer::Poly, i64::MAX, 0, 1, 0, None);
    assert_eq!(
        RdsTransform::Identity.apply(x_overflow, 1, 0),
        Err(RdsError::CoordinateOverflow),
        "overflowing transformed X origins should be reported"
    );

    let y_overflow = RdsRectangle::new(RdsLayer::Poly, 0, i64::MAX, 0, 1, None);
    assert_eq!(
        RdsTransform::Identity.apply(y_overflow, 0, 1),
        Err(RdsError::CoordinateOverflow),
        "overflowing transformed Y origins should be reported"
    );
}

#[test]
fn errors_have_actionable_display_messages() {
    assert_eq!(
        RdsError::CoordinateOverflow.to_string(),
        "RDS coordinate arithmetic overflowed"
    );
    assert_eq!(
        RdsError::InvalidPhysicalGrid.to_string(),
        "RDS physical grid must be positive"
    );
}

#[test]
fn rectangle_flags_can_be_toggled_without_clobbering_other_bits() {
    let mut rectangle = RdsRectangle::new(RdsLayer::Poly, -1, 2, -3, 4, None);
    assert_eq!(
        (
            rectangle.x(),
            rectangle.y(),
            rectangle.width(),
            rectangle.height()
        ),
        (-1, 2, -3, 4)
    );
    assert_eq!(rectangle.name(), None);
    assert_eq!(rectangle.flags(), 0);

    rectangle.set_equivalence(true);
    rectangle.set_end_equivalence(true);
    rectangle.set_deleted(true);
    rectangle.set_figure_rectangle(true);
    assert_eq!(
        rectangle.flags(),
        EQUI_FLAG | END_EQUI_FLAG | DELETED_FLAG | FIGURE_RECTANGLE_FLAG
    );
    assert!(rectangle.is_equivalence());
    assert!(rectangle.is_end_equivalence());
    assert!(rectangle.is_deleted());
    assert!(rectangle.is_figure_rectangle());

    rectangle.set_end_equivalence(false);
    rectangle.set_figure_rectangle(false);
    assert!(!rectangle.is_end_equivalence());
    assert!(!rectangle.is_figure_rectangle());
    assert!(rectangle.is_equivalence());
    assert!(rectangle.is_deleted());
}

#[test]
fn physical_grid_alignment_and_rounding_match_rfm_macros() {
    let grid = RdsGrid::new(10).expect("positive grid size should be accepted");
    assert_eq!(grid.units(), 10);
    assert!(grid.is_aligned(-20));
    assert!(!grid.is_aligned(-21));
    assert_eq!(grid.round_high(14), Ok(10));
    assert_eq!(grid.round_high(15), Ok(20));
    assert_eq!(grid.round_high(-19), Ok(-10));
    assert_eq!(grid.round_high(-21), Ok(-20));
    assert_eq!(grid.round_low(19), Ok(10));
    assert_eq!(grid.round_low(20), Ok(20));
    assert_eq!(grid.round_low(-14), Ok(-10));
    assert_eq!(grid.round_low(-15), Ok(-20));
}

#[test]
fn physical_grid_rejects_zero_and_negative_sizes() {
    assert_eq!(RdsGrid::new(0), Err(RdsError::InvalidPhysicalGrid));
    assert_eq!(RdsGrid::new(-1), Err(RdsError::InvalidPhysicalGrid));
}

#[test]
fn physical_grid_rounding_reports_intermediate_and_result_overflow() {
    let grid = RdsGrid::new(i64::MAX).expect("positive grid size should be accepted");
    assert_eq!(grid.round_high(i64::MAX), Err(RdsError::CoordinateOverflow));
    assert_eq!(grid.round_low(i64::MIN), Err(RdsError::CoordinateOverflow));
    let unit_grid = RdsGrid::new(1).expect("unit grid should be accepted");
    assert_eq!(unit_grid.round_high(i64::MAX), Ok(i64::MAX));
    assert_eq!(unit_grid.round_low(i64::MIN), Ok(i64::MIN));
}
