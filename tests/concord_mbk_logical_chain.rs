use maelstrom_concord::concord::mbk::logical::{
    LogicalConnectorId, LogicalConnectorRef, LogicalDatabase, LogicalDirection, LogicalError,
    LogicalFigureId, LogicalFigureMode, LogicalInstanceId, LogicalPassiveId, LogicalPassiveKind,
    LogicalPassiveParams, LogicalPassiveTerminal, LogicalPassiveType, LogicalSignalId,
    LogicalSignalType, LogicalTransistorGeometry, LogicalTransistorId, LogicalTransistorSignals,
    LogicalTransistorTerminal, LogicalTransistorType,
};

struct Fixture {
    database: LogicalDatabase,
    figure: LogicalFigureId,
    first: LogicalSignalId,
    second: LogicalSignalId,
    connector: LogicalConnectorId,
    instance: LogicalInstanceId,
    transistor: LogicalTransistorId,
    capacitor: LogicalPassiveId,
    resistor: LogicalPassiveId,
    inductor: LogicalPassiveId,
}

fn passive(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    kind: LogicalPassiveKind,
    ends: (LogicalSignalId, LogicalSignalId),
) -> LogicalPassiveId {
    database
        .create_passive(
            figure,
            "p",
            LogicalPassiveParams {
                kind,
                passive_type: LogicalPassiveType::Mim,
                value: 1.0,
                first: ends.0,
                second: ends.1,
            },
        )
        .expect("the passive element should be created")
}

// The first signal carries the figure connector, instance terminal 0, the transistor
// grid and drain, the capacitor's first end, and both inductor ends; the second signal
// carries the rest.
fn fixture() -> Fixture {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    for name in ["a", "b"] {
        database
            .create_connector(model, name, None, LogicalDirection::Input)
            .expect("the model connector should be created");
    }
    let first = database
        .create_signal(figure, 1, &["s1"], LogicalSignalType::Internal)
        .expect("the first signal should be created");
    let second = database
        .create_signal(figure, 2, &["s2"], LogicalSignalType::Internal)
        .expect("the second signal should be created");
    let connector = database
        .create_connector(figure, "c1", Some(first), LogicalDirection::Input)
        .expect("the connector should be created");
    database
        .create_connector(figure, "c2", None, LogicalDirection::Input)
        .expect("the unconnected connector should be created");
    let instance = database
        .create_instance(figure, model, "i1", &[first, second])
        .expect("the instance should be created");
    let transistor = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid: first,
                source: second,
                drain: first,
                bulk: None,
            },
        )
        .expect("the transistor should be created");
    let capacitor = passive(
        &mut database,
        figure,
        LogicalPassiveKind::Capacitor,
        (first, second),
    );
    let resistor = passive(
        &mut database,
        figure,
        LogicalPassiveKind::Resistor,
        (second, second),
    );
    let inductor = passive(
        &mut database,
        figure,
        LogicalPassiveKind::Inductor,
        (first, first),
    );
    Fixture {
        database,
        figure,
        first,
        second,
        connector,
        instance,
        transistor,
        capacitor,
        resistor,
        inductor,
    }
}

fn transistor_ref(fixture: &Fixture, terminal: LogicalTransistorTerminal) -> LogicalConnectorRef {
    LogicalConnectorRef::Transistor {
        transistor: fixture.transistor,
        terminal,
    }
}

fn passive_ref(passive: LogicalPassiveId, terminal: LogicalPassiveTerminal) -> LogicalConnectorRef {
    LogicalConnectorRef::Passive { passive, terminal }
}

#[test]
fn first_signal_chain_is_reverse_scan_order() {
    let fixture = fixture();
    let chains = fixture
        .database
        .build_signal_chains(fixture.figure)
        .expect("the chains should be built");
    assert_eq!(
        chains.get(fixture.first),
        [
            passive_ref(fixture.inductor, LogicalPassiveTerminal::Second),
            passive_ref(fixture.inductor, LogicalPassiveTerminal::First),
            passive_ref(fixture.capacitor, LogicalPassiveTerminal::First),
            transistor_ref(&fixture, LogicalTransistorTerminal::Drain),
            transistor_ref(&fixture, LogicalTransistorTerminal::Grid),
            LogicalConnectorRef::Instance {
                instance: fixture.instance,
                terminal: 0
            },
            LogicalConnectorRef::Figure(fixture.connector),
        ],
        "figure, instance, transistor and analog connectors should be listed in reverse scan order"
    );
}

#[test]
fn second_signal_chain_lists_remaining_connectors() {
    let fixture = fixture();
    let chains = fixture
        .database
        .build_signal_chains(fixture.figure)
        .expect("the chains should be built");
    assert_eq!(
        chains.get(fixture.second),
        [
            passive_ref(fixture.resistor, LogicalPassiveTerminal::Second),
            passive_ref(fixture.resistor, LogicalPassiveTerminal::First),
            passive_ref(fixture.capacitor, LogicalPassiveTerminal::Second),
            transistor_ref(&fixture, LogicalTransistorTerminal::Source),
            LogicalConnectorRef::Instance {
                instance: fixture.instance,
                terminal: 1
            },
        ],
        "the second signal should list its instance, transistor and analog connectors"
    );
}

#[test]
fn signal_without_connectors_has_empty_chain() {
    let mut fixture = fixture();
    let lonely = fixture
        .database
        .create_signal(fixture.figure, 3, &["s3"], LogicalSignalType::Internal)
        .expect("the third signal should be created");
    let chains = fixture
        .database
        .build_signal_chains(fixture.figure)
        .expect("the chains should be built");
    assert!(
        chains.get(lonely).is_empty(),
        "a signal nothing is attached to should have no chain"
    );
}

#[test]
fn bulk_connector_joins_chain_when_connected() {
    let mut fixture = fixture();
    let figure = fixture.figure;
    let bulk_signal = fixture.second;
    let transistor = fixture
        .database
        .create_transistor(
            figure,
            "m2",
            LogicalTransistorType::P,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid: fixture.first,
                source: fixture.first,
                drain: fixture.first,
                bulk: Some(bulk_signal),
            },
        )
        .expect("the transistor should be created");
    let chains = fixture
        .database
        .build_signal_chains(figure)
        .expect("the chains should be built");
    assert_eq!(
        chains
            .get(bulk_signal)
            .iter()
            .filter(|reference| {
                **reference
                    == LogicalConnectorRef::Transistor {
                        transistor,
                        terminal: LogicalTransistorTerminal::Bulk,
                    }
            })
            .count(),
        1,
        "a connected bulk should appear once in its signal's chain"
    );
}

#[test]
fn interface_mode_has_no_chains() {
    let mut fixture = fixture();
    fixture
        .database
        .set_figure_mode(fixture.figure, LogicalFigureMode::Interface)
        .expect("the mode should be set");
    let chains = fixture
        .database
        .build_signal_chains(fixture.figure)
        .expect("the chains should be built");
    assert!(
        chains.get(fixture.first).is_empty(),
        "an interface-mode figure has no body to chain"
    );
}

#[test]
fn deleted_elements_leave_chains() {
    let mut fixture = fixture();
    assert!(
        fixture
            .database
            .delete_transistor(fixture.transistor)
            .expect("the transistor should be deleted"),
        "the transistor should have existed"
    );
    let chains = fixture
        .database
        .build_signal_chains(fixture.figure)
        .expect("the chains should be built");
    assert!(
        chains
            .get(fixture.first)
            .iter()
            .chain(chains.get(fixture.second))
            .all(|reference| !matches!(reference, LogicalConnectorRef::Transistor { .. })),
        "a deleted transistor should no longer appear in any chain"
    );
}

#[test]
fn stale_figure_is_rejected() {
    let mut fixture = fixture();
    assert!(
        fixture.database.delete_figure("top"),
        "the figure should have existed"
    );
    assert_eq!(
        fixture
            .database
            .build_signal_chains(fixture.figure)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure,
        "a deleted figure should be invalid"
    );
}

#[test]
fn chains_are_comparable_and_cloneable() {
    let fixture = fixture();
    let chains = fixture
        .database
        .build_signal_chains(fixture.figure)
        .expect("the chains should be built");
    assert_eq!(
        chains.clone(),
        chains,
        "a clone should equal the original chains"
    );
}
