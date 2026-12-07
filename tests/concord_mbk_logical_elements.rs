use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId, LogicalPassiveKind,
    LogicalPassiveParams, LogicalPassiveTerminal, LogicalPassiveType, LogicalSignalId,
    LogicalSignalType, LogicalTransistorGeometry, LogicalTransistorSignals,
    LogicalTransistorTerminal, LogicalTransistorType,
};

fn database_with_figure() -> (LogicalDatabase, LogicalFigureId) {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    (database, figure)
}

fn signal(database: &mut LogicalDatabase, figure: LogicalFigureId, index: i64) -> LogicalSignalId {
    database
        .create_signal(
            figure,
            index,
            &[format!("s{index}").as_str()],
            LogicalSignalType::Internal,
        )
        .expect("the signal should be created")
}

fn transistor_signals(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
) -> LogicalTransistorSignals {
    LogicalTransistorSignals {
        grid: signal(database, figure, 1),
        source: signal(database, figure, 2),
        drain: signal(database, figure, 3),
        bulk: Some(signal(database, figure, 4)),
    }
}

fn passive_params(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    kind: LogicalPassiveKind,
) -> LogicalPassiveParams {
    LogicalPassiveParams {
        kind,
        passive_type: LogicalPassiveType::Mim,
        value: 2.5,
        first: signal(database, figure, 1),
        second: signal(database, figure, 2),
    }
}

fn stale_figure(database: &mut LogicalDatabase) -> LogicalFigureId {
    let figure = database
        .create_figure("doomed")
        .expect("the doomed figure should be created");
    assert!(
        database.delete_figure("doomed"),
        "the doomed figure should be deleted"
    );
    figure
}

fn foreign_figure() -> LogicalFigureId {
    LogicalDatabase::new()
        .create_figure("foreign")
        .expect("the foreign figure should be created")
}

#[test]
fn transistor_type_constants_have_alliance_bits() {
    assert_eq!(
        (
            LogicalTransistorType::N.bits(),
            LogicalTransistorType::P.bits(),
            LogicalTransistorType::FAST.bits(),
            LogicalTransistorType::HVIO.bits(),
        ),
        (0, 1, 2, 8),
        "the type constants should keep the mlo.h bit values"
    );
}

#[test]
fn transistor_type_new_combines_properties() {
    let kind = LogicalTransistorType::new(true, true, true);
    assert_eq!(
        kind,
        LogicalTransistorType::P | LogicalTransistorType::FAST | LogicalTransistorType::HVIO,
        "new should set one bit per property"
    );
}

#[test]
fn transistor_type_new_without_properties_is_slow_n() {
    let kind = LogicalTransistorType::new(false, false, false);
    assert_eq!(
        kind,
        LogicalTransistorType::N,
        "no property should give the plain N type"
    );
}

#[test]
fn transistor_type_predicates_follow_bits() {
    let kind = LogicalTransistorType::P | LogicalTransistorType::HVIO;
    assert_eq!(
        (
            kind.is_p(),
            kind.is_n(),
            kind.is_fast(),
            kind.is_slow(),
            kind.is_hvio()
        ),
        (true, false, false, true, true),
        "P|HVIO should be a slow high-voltage P transistor"
    );
}

#[test]
fn transistor_type_predicates_for_fast_n() {
    let kind = LogicalTransistorType::N | LogicalTransistorType::FAST;
    assert_eq!(
        (kind.is_p(), kind.is_n(), kind.is_fast(), kind.is_slow()),
        (false, true, true, false),
        "N|FAST should be a fast N transistor"
    );
}

#[test]
fn transistor_type_from_bits_accepts_defined_bits() {
    assert_eq!(
        LogicalTransistorType::from_bits(11),
        Some(LogicalTransistorType::new(true, true, true)),
        "bits 1, 2 and 8 should be accepted"
    );
}

#[test]
fn transistor_type_from_bits_rejects_undefined_bits() {
    assert_eq!(
        LogicalTransistorType::from_bits(4),
        None,
        "bit 4 is not defined and should be rejected"
    );
}

#[test]
fn transistor_terminals_have_alliance_names() {
    let names = [
        LogicalTransistorTerminal::Grid,
        LogicalTransistorTerminal::Drain,
        LogicalTransistorTerminal::Source,
        LogicalTransistorTerminal::Bulk,
    ]
    .map(LogicalTransistorTerminal::connector_name);
    assert_eq!(
        names,
        ["grid", "drain", "source", "bulk"],
        "addlotrs creates grid, drain, source and bulk connectors"
    );
}

#[test]
fn create_transistor_stores_attributes() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let geometry = LogicalTransistorGeometry {
        x: 1,
        y: 2,
        width: 3,
        length: 4,
        ps: 5,
        pd: 6,
        xs: 7,
        xd: 8,
    };
    let id = database
        .create_transistor(figure, "M1", LogicalTransistorType::P, geometry, signals)
        .expect("the transistor should be created");
    let transistor = database
        .get_transistor(id)
        .expect("the transistor should be readable");
    assert_eq!(
        (
            transistor.get_name(),
            transistor.get_type(),
            transistor.get_geometry(),
            transistor.get_signals()
        ),
        ("m1", LogicalTransistorType::P, geometry, signals),
        "the transistor should keep its canonical name, type, geometry and signals"
    );
}

#[test]
fn transistor_get_signal_returns_each_connector() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let id = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the transistor should be created");
    let transistor = database
        .get_transistor(id)
        .expect("the transistor should be readable");
    assert_eq!(
        (
            transistor.get_signal(LogicalTransistorTerminal::Grid),
            transistor.get_signal(LogicalTransistorTerminal::Drain),
            transistor.get_signal(LogicalTransistorTerminal::Source),
            transistor.get_signal(LogicalTransistorTerminal::Bulk),
        ),
        (
            Some(signals.grid),
            Some(signals.drain),
            Some(signals.source),
            signals.bulk
        ),
        "each terminal should return its signal"
    );
}

#[test]
fn transistor_without_bulk_has_no_bulk_signal() {
    let (mut database, figure) = database_with_figure();
    let mut signals = transistor_signals(&mut database, figure);
    signals.bulk = None;
    let id = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the transistor without bulk should be created");
    let transistor = database
        .get_transistor(id)
        .expect("the transistor should be readable");
    assert_eq!(
        transistor.get_signal(LogicalTransistorTerminal::Bulk),
        None,
        "an unconnected bulk should read as None"
    );
}

#[test]
fn transistor_lookup_is_case_insensitive_and_newest_first() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let mut created = Vec::new();
    for _ in 0..2 {
        created.push(
            database
                .create_transistor(
                    figure,
                    "Dup",
                    LogicalTransistorType::N,
                    LogicalTransistorGeometry::default(),
                    signals,
                )
                .expect("a duplicate transistor name should be accepted"),
        );
    }
    assert_eq!(
        database
            .get_transistor_by_name(figure, "DUP")
            .expect("the lookup should succeed"),
        created.last().copied(),
        "the newest transistor should win"
    );
}

#[test]
fn transistor_lookup_of_unknown_name_is_none() {
    let (database, figure) = database_with_figure();
    assert_eq!(
        database
            .get_transistor_by_name(figure, "missing")
            .expect("the lookup should succeed"),
        None,
        "an unknown name should not be found"
    );
}

#[test]
fn transistor_lookup_in_stale_figure_fails() {
    let mut database = LogicalDatabase::new();
    let figure = stale_figure(&mut database);
    assert_eq!(
        database
            .get_transistor_by_name(figure, "m1")
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure,
        "a deleted figure should be invalid"
    );
}

#[test]
fn transistor_ids_are_newest_first() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let first = database
        .create_transistor(
            figure,
            "a",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the first transistor should be created");
    let second = database
        .create_transistor(
            figure,
            "b",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the second transistor should be created");
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_transistor_ids(),
        vec![second, first],
        "the list should start with the newest transistor"
    );
}

#[test]
fn create_transistor_rejects_empty_name() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    assert_eq!(
        database
            .create_transistor(
                figure,
                "",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals
            )
            .expect_err("an empty name should be rejected"),
        LogicalError::EmptyName,
        "transistors need a name"
    );
}

#[test]
fn create_transistor_rejects_stale_figure() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let stale = stale_figure(&mut database);
    assert_eq!(
        database
            .create_transistor(
                stale,
                "m1",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals
            )
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure,
        "a deleted figure should be invalid"
    );
}

#[test]
fn create_transistor_rejects_foreign_figure() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    assert_eq!(
        database
            .create_transistor(
                foreign_figure(),
                "m1",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals
            )
            .expect_err("a foreign figure should be rejected"),
        LogicalError::InvalidFigure,
        "a figure of another database should be invalid"
    );
}

#[test]
fn create_transistor_rejects_signal_of_other_figure() {
    let (mut database, figure) = database_with_figure();
    let other = database
        .create_figure("other")
        .expect("the other figure should be created");
    let mut signals = transistor_signals(&mut database, figure);
    signals.drain = signal(&mut database, other, 1);
    assert_eq!(
        database
            .create_transistor(
                figure,
                "m1",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals
            )
            .expect_err("a signal of another figure should be rejected"),
        LogicalError::InvalidSignal,
        "signals must belong to the transistor's figure"
    );
}

#[test]
fn create_transistor_rejects_foreign_signal() {
    let (mut database, figure) = database_with_figure();
    let mut foreign = LogicalDatabase::new();
    let foreign_figure_id = foreign
        .create_figure("top")
        .expect("the foreign figure should be created");
    let mut signals = transistor_signals(&mut database, figure);
    signals.bulk = Some(signal(&mut foreign, foreign_figure_id, 1));
    assert_eq!(
        database
            .create_transistor(
                figure,
                "m1",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals
            )
            .expect_err("a foreign signal should be rejected"),
        LogicalError::InvalidSignal,
        "signals of another database should be invalid"
    );
}

#[test]
fn create_transistor_rejects_deleted_signal() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    assert!(
        database
            .delete_signal(figure, 4)
            .expect("the signal should be deleted"),
        "the bulk signal should exist"
    );
    assert_eq!(
        database
            .create_transistor(
                figure,
                "m1",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals
            )
            .expect_err("a deleted signal should be rejected"),
        LogicalError::InvalidSignal,
        "a deleted signal should be invalid"
    );
}

#[test]
fn get_transistor_rejects_deleted_handle() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let id = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the transistor should be created");
    assert!(
        database
            .delete_transistor(id)
            .expect("the transistor should be deleted"),
        "the transistor should have existed"
    );
    assert_eq!(
        database
            .get_transistor(id)
            .expect_err("a deleted transistor should be rejected"),
        LogicalError::InvalidTransistor,
        "a deleted transistor handle should be invalid"
    );
}

#[test]
fn passive_connector_type_codes_follow_alliance() {
    let codes = [
        LogicalPassiveKind::Capacitor,
        LogicalPassiveKind::Resistor,
        LogicalPassiveKind::Inductor,
    ]
    .map(LogicalPassiveKind::connector_type_code);
    assert_eq!(
        codes,
        ['P', 'R', 'L'],
        "capacitors, resistors and inductors use P, R and L"
    );
}

#[test]
fn passive_terminals_have_alliance_names() {
    let names = [
        LogicalPassiveKind::Capacitor,
        LogicalPassiveKind::Resistor,
        LogicalPassiveKind::Inductor,
    ]
    .map(|kind| {
        [
            LogicalPassiveTerminal::First.connector_name(kind),
            LogicalPassiveTerminal::Second.connector_name(kind),
        ]
    });
    assert_eq!(
        names,
        [["tplate", "bplate"], ["rcon1", "rcon2"], ["scon1", "scon2"]],
        "each kind has its own pair of connector names"
    );
}

#[test]
fn passive_type_codes_round_trip() {
    assert_eq!(
        (
            LogicalPassiveType::from_code(0),
            LogicalPassiveType::from_code(1),
            LogicalPassiveType::Mim.code(),
            LogicalPassiveType::PolyNWell.code(),
        ),
        (
            Some(LogicalPassiveType::Mim),
            Some(LogicalPassiveType::PolyNWell),
            0,
            1
        ),
        "codes 0 and 1 should map to MIM and Poly-NWell"
    );
}

#[test]
fn passive_type_rejects_unknown_code() {
    assert_eq!(
        LogicalPassiveType::from_code(2),
        None,
        "code 2 should not be a passive type"
    );
}

#[test]
fn create_passive_stores_attributes_for_each_kind() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let mut seen = Vec::new();
    for kind in [
        LogicalPassiveKind::Capacitor,
        LogicalPassiveKind::Resistor,
        LogicalPassiveKind::Inductor,
    ] {
        let id = database
            .create_passive(figure, "X1", LogicalPassiveParams { kind, ..params })
            .expect("the element should be created");
        let passive = database
            .get_passive(id)
            .expect("the element should be readable");
        seen.push((passive.get_name().to_owned(), passive.get_kind()));
    }
    assert_eq!(
        seen,
        vec![
            ("x1".to_owned(), LogicalPassiveKind::Capacitor),
            ("x1".to_owned(), LogicalPassiveKind::Resistor),
            ("x1".to_owned(), LogicalPassiveKind::Inductor),
        ],
        "all three kinds should keep their canonical name and kind"
    );
}

#[test]
fn passive_get_signal_returns_each_terminal() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let id = database
        .create_passive(figure, "c1", params)
        .expect("the capacitor should be created");
    let passive = database
        .get_passive(id)
        .expect("the capacitor should be readable");
    assert_eq!(
        (
            passive.get_signal(LogicalPassiveTerminal::First),
            passive.get_signal(LogicalPassiveTerminal::Second),
            passive.get_value()
        ),
        (params.first, params.second, 2.5),
        "terminals and value should be stored"
    );
}

#[test]
fn poly_nwell_capacitor_is_accepted() {
    let (mut database, figure) = database_with_figure();
    let mut params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    params.passive_type = LogicalPassiveType::PolyNWell;
    let id = database
        .create_passive(figure, "c1", params)
        .expect("a Poly-NWell capacitor should be created");
    assert_eq!(
        database
            .get_passive(id)
            .expect("the capacitor should be readable")
            .get_type(),
        LogicalPassiveType::PolyNWell,
        "the Poly-NWell type should be kept"
    );
}

#[test]
fn poly_nwell_resistor_is_rejected() {
    let (mut database, figure) = database_with_figure();
    let mut params = passive_params(&mut database, figure, LogicalPassiveKind::Resistor);
    params.passive_type = LogicalPassiveType::PolyNWell;
    assert_eq!(
        database
            .create_passive(figure, "r1", params)
            .expect_err("a Poly-NWell resistor should be rejected"),
        LogicalError::InvalidPassiveType,
        "only capacitors may be Poly-NWell"
    );
}

#[test]
fn poly_nwell_inductor_is_rejected() {
    let (mut database, figure) = database_with_figure();
    let mut params = passive_params(&mut database, figure, LogicalPassiveKind::Inductor);
    params.passive_type = LogicalPassiveType::PolyNWell;
    assert_eq!(
        database
            .create_passive(figure, "l1", params)
            .expect_err("a Poly-NWell inductor should be rejected"),
        LogicalError::InvalidPassiveType,
        "only capacitors may be Poly-NWell"
    );
}

#[test]
fn create_passive_rejects_empty_name() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    assert_eq!(
        database
            .create_passive(figure, "", params)
            .expect_err("an empty name should be rejected"),
        LogicalError::EmptyName,
        "passives need a name"
    );
}

#[test]
fn create_passive_rejects_stale_figure() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let stale = stale_figure(&mut database);
    assert_eq!(
        database
            .create_passive(stale, "c1", params)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure,
        "a deleted figure should be invalid"
    );
}

#[test]
fn create_passive_rejects_signal_of_other_figure() {
    let (mut database, figure) = database_with_figure();
    let other = database
        .create_figure("other")
        .expect("the other figure should be created");
    let mut params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    params.second = signal(&mut database, other, 1);
    assert_eq!(
        database
            .create_passive(figure, "c1", params)
            .expect_err("a signal of another figure should be rejected"),
        LogicalError::InvalidSignal,
        "signals must belong to the element's figure"
    );
}

#[test]
fn passive_lookup_distinguishes_kinds() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let capacitor = database
        .create_passive(figure, "n1", params)
        .expect("the capacitor should be created");
    let resistor_params = LogicalPassiveParams {
        kind: LogicalPassiveKind::Resistor,
        ..params
    };
    let resistor = database
        .create_passive(figure, "n1", resistor_params)
        .expect("the resistor should be created");
    assert_eq!(
        (
            database
                .get_passive_by_name(figure, LogicalPassiveKind::Capacitor, "N1")
                .expect("the lookup should succeed"),
            database
                .get_passive_by_name(figure, LogicalPassiveKind::Resistor, "n1")
                .expect("the lookup should succeed"),
            database
                .get_passive_by_name(figure, LogicalPassiveKind::Inductor, "n1")
                .expect("the lookup should succeed"),
        ),
        (Some(capacitor), Some(resistor), None),
        "each kind should have its own name space"
    );
}

#[test]
fn passive_lookup_in_foreign_figure_fails() {
    let (database, _) = database_with_figure();
    assert_eq!(
        database
            .get_passive_by_name(foreign_figure(), LogicalPassiveKind::Capacitor, "c1")
            .expect_err("a foreign figure should be rejected"),
        LogicalError::InvalidFigure,
        "a figure of another database should be invalid"
    );
}

#[test]
fn passive_ids_are_newest_first_per_kind() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let first = database
        .create_passive(figure, "a", params)
        .expect("the first capacitor should be created");
    let resistor = database
        .create_passive(
            figure,
            "r",
            LogicalPassiveParams {
                kind: LogicalPassiveKind::Resistor,
                ..params
            },
        )
        .expect("the resistor should be created");
    let second = database
        .create_passive(figure, "b", params)
        .expect("the second capacitor should be created");
    let figure_ref = database
        .get_figure(figure)
        .expect("the figure should exist");
    assert_eq!(
        (
            figure_ref.get_passive_ids(LogicalPassiveKind::Capacitor),
            figure_ref.get_passive_ids(LogicalPassiveKind::Resistor),
        ),
        (vec![second, first], vec![resistor]),
        "each kind should list its own elements, newest first"
    );
}

#[test]
fn set_passive_value_changes_value() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Resistor);
    let id = database
        .create_passive(figure, "r1", params)
        .expect("the resistor should be created");
    database
        .set_passive_value(id, 9.0)
        .expect("the value should be set");
    assert_eq!(
        database
            .get_passive(id)
            .expect("the resistor should be readable")
            .get_value(),
        9.0,
        "the new value should be stored"
    );
}

#[test]
fn set_passive_value_rejects_deleted_handle() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Resistor);
    let id = database
        .create_passive(figure, "r1", params)
        .expect("the resistor should be created");
    assert!(
        database
            .delete_passive(id)
            .expect("the resistor should be deleted"),
        "the resistor should have existed"
    );
    assert_eq!(
        database
            .set_passive_value(id, 1.0)
            .expect_err("a deleted element should be rejected"),
        LogicalError::InvalidPassive,
        "a deleted passive handle should be invalid"
    );
}

#[test]
fn get_passive_rejects_foreign_handle() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Resistor);
    let id = database
        .create_passive(figure, "r1", params)
        .expect("the resistor should be created");
    assert_eq!(
        LogicalDatabase::new()
            .get_passive(id)
            .expect_err("a foreign handle should be rejected"),
        LogicalError::InvalidPassive,
        "a handle of another database should be invalid"
    );
}

#[test]
fn direction_predicates_cover_all_directions() {
    let flags = [
        LogicalDirection::Input,
        LogicalDirection::Output,
        LogicalDirection::Unknown,
        LogicalDirection::InOut,
        LogicalDirection::Tristate,
        LogicalDirection::Transceiver,
    ]
    .map(|direction| (direction.is_receiving(), direction.is_driving()));
    assert_eq!(
        flags,
        [
            (true, false),
            (false, true),
            (false, false),
            (true, true),
            (false, true),
            (true, true)
        ],
        "I/B/T receive and O/B/Z/T drive"
    );
}

#[test]
fn delete_transistor_twice_reports_false_the_second_time() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let id = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the transistor should be created");
    database
        .delete_transistor(id)
        .expect("the first deletion should succeed");
    assert!(
        !database
            .delete_transistor(id)
            .expect("the second deletion should not fail"),
        "deleting an already deleted transistor should report false"
    );
}

#[test]
fn delete_transistor_rejects_foreign_handle() {
    let (mut database, figure) = database_with_figure();
    let signals = transistor_signals(&mut database, figure);
    let id = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            signals,
        )
        .expect("the transistor should be created");
    assert_eq!(
        LogicalDatabase::new()
            .delete_transistor(id)
            .expect_err("a foreign handle should be rejected"),
        LogicalError::InvalidTransistor,
        "a handle of another database should be invalid"
    );
}

#[test]
fn delete_passive_twice_reports_false_the_second_time() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let id = database
        .create_passive(figure, "c1", params)
        .expect("the capacitor should be created");
    database
        .delete_passive(id)
        .expect("the first deletion should succeed");
    assert!(
        !database
            .delete_passive(id)
            .expect("the second deletion should not fail"),
        "deleting an already deleted element should report false"
    );
}

#[test]
fn delete_passive_rejects_handle_of_deleted_figure() {
    let (mut database, figure) = database_with_figure();
    let params = passive_params(&mut database, figure, LogicalPassiveKind::Capacitor);
    let id = database
        .create_passive(figure, "c1", params)
        .expect("the capacitor should be created");
    assert!(
        database.delete_figure("top"),
        "the figure should have existed"
    );
    assert_eq!(
        database
            .delete_passive(id)
            .expect_err("a handle of a deleted figure should be rejected"),
        LogicalError::InvalidPassive,
        "elements of a deleted figure should be invalid"
    );
}
