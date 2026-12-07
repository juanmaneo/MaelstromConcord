use maelstrom_concord::concord::mbk::logical::{
    LogicalConnectorId, LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId,
    LogicalInstanceId, LogicalObject, LogicalPassiveId, LogicalPassiveKind, LogicalPassiveParams,
    LogicalPassiveType, LogicalSignalId, LogicalSignalType, LogicalTransistorGeometry,
    LogicalTransistorId, LogicalTransistorSignals, LogicalTransistorType, LogicalUserValue,
};

struct Fixture {
    database: LogicalDatabase,
    figure: LogicalFigureId,
    signal: LogicalSignalId,
    connector: LogicalConnectorId,
    instance: LogicalInstanceId,
    transistor: LogicalTransistorId,
    passive: LogicalPassiveId,
}

impl Fixture {
    // Ordered figure, signal, connector, instance, transistor, passive like `ERRORS`.
    fn objects(&self) -> [LogicalObject; 6] {
        [
            LogicalObject::Figure(self.figure),
            LogicalObject::Signal(self.signal),
            LogicalObject::Connector(self.connector),
            LogicalObject::Instance(self.instance),
            LogicalObject::Transistor(self.transistor),
            LogicalObject::Passive(self.passive),
        ]
    }
}

fn fixture() -> Fixture {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let signal = database
        .create_signal(figure, 1, &["s1"], LogicalSignalType::Internal)
        .expect("the signal should be created");
    let connector = database
        .create_connector(figure, "c1", Some(signal), LogicalDirection::Input)
        .expect("the connector should be created");
    let instance = database
        .create_instance(figure, model, "i1", &[])
        .expect("the instance should be created");
    let transistor = database
        .create_transistor(
            figure,
            "m1",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid: signal,
                source: signal,
                drain: signal,
                bulk: None,
            },
        )
        .expect("the transistor should be created");
    let passive = database
        .create_passive(
            figure,
            "c2",
            LogicalPassiveParams {
                kind: LogicalPassiveKind::Capacitor,
                passive_type: LogicalPassiveType::Mim,
                value: 1.0,
                first: signal,
                second: signal,
            },
        )
        .expect("the capacitor should be created");
    Fixture {
        database,
        figure,
        signal,
        connector,
        instance,
        transistor,
        passive,
    }
}

const ERRORS: [LogicalError; 6] = [
    LogicalError::InvalidFigure,
    LogicalError::InvalidSignal,
    LogicalError::InvalidConnector,
    LogicalError::InvalidInstance,
    LogicalError::InvalidTransistor,
    LogicalError::InvalidPassive,
];

#[test]
fn integer_value_round_trips_on_every_object_kind() {
    let mut fixture = fixture();
    for object in fixture.objects() {
        fixture
            .database
            .set_user_value(object, 7, LogicalUserValue::Integer(42))
            .expect("the value should be stored");
        assert_eq!(
            fixture
                .database
                .get_user_value(object, 7)
                .expect("the value should be readable"),
            Some(&LogicalUserValue::Integer(42)),
            "{object:?} should return the stored integer"
        );
    }
}

#[test]
fn text_value_round_trips() {
    let mut fixture = fixture();
    let [object, ..] = fixture.objects();
    fixture
        .database
        .set_user_value(object, 1, LogicalUserValue::Text("note".to_owned()))
        .expect("the value should be stored");
    assert_eq!(
        fixture
            .database
            .get_user_value(object, 1)
            .expect("the value should be readable"),
        Some(&LogicalUserValue::Text("note".to_owned())),
        "the text should be returned"
    );
}

#[test]
fn names_value_round_trips() {
    let mut fixture = fixture();
    let [object, ..] = fixture.objects();
    let names = LogicalUserValue::Names(vec!["a".to_owned(), "b".to_owned()]);
    fixture
        .database
        .set_user_value(object, 1, names.clone())
        .expect("the value should be stored");
    assert_eq!(
        fixture
            .database
            .get_user_value(object, 1)
            .expect("the value should be readable"),
        Some(&names),
        "the name list should be returned"
    );
}

#[test]
fn missing_key_reads_as_none() {
    let fixture = fixture();
    let [object, ..] = fixture.objects();
    assert_eq!(
        fixture
            .database
            .get_user_value(object, 99)
            .expect("the lookup should succeed"),
        None,
        "an unset key should have no value"
    );
}

#[test]
fn keys_are_independent() {
    let mut fixture = fixture();
    let [object, ..] = fixture.objects();
    fixture
        .database
        .set_user_value(object, 1, LogicalUserValue::Integer(1))
        .expect("the first value should be stored");
    fixture
        .database
        .set_user_value(object, 2, LogicalUserValue::Integer(2))
        .expect("the second value should be stored");
    assert_eq!(
        fixture
            .database
            .get_user_value(object, 1)
            .expect("the value should be readable"),
        Some(&LogicalUserValue::Integer(1)),
        "storing key 2 should not change key 1"
    );
}

#[test]
fn set_returns_replaced_value() {
    let mut fixture = fixture();
    let [object, ..] = fixture.objects();
    fixture
        .database
        .set_user_value(object, 1, LogicalUserValue::Integer(1))
        .expect("the first value should be stored");
    assert_eq!(
        fixture
            .database
            .set_user_value(object, 1, LogicalUserValue::Integer(2))
            .expect("the second value should be stored"),
        Some(LogicalUserValue::Integer(1)),
        "the previous value should be returned"
    );
}

#[test]
fn first_set_returns_no_previous_value() {
    let mut fixture = fixture();
    let [object, ..] = fixture.objects();
    assert_eq!(
        fixture
            .database
            .set_user_value(object, 1, LogicalUserValue::Integer(1))
            .expect("the value should be stored"),
        None,
        "nothing should be replaced by the first store"
    );
}

#[test]
fn remove_returns_and_clears_value() {
    let mut fixture = fixture();
    let [object, ..] = fixture.objects();
    fixture
        .database
        .set_user_value(object, 1, LogicalUserValue::Integer(5))
        .expect("the value should be stored");
    let removed = fixture
        .database
        .remove_user_value(object, 1)
        .expect("the value should be removed");
    let after = fixture
        .database
        .get_user_value(object, 1)
        .expect("the lookup should succeed");
    assert_eq!(
        (removed, after),
        (Some(LogicalUserValue::Integer(5)), None),
        "removal should return the value and clear the key"
    );
}

#[test]
fn deleted_objects_reject_user_values() {
    let mut fixture = fixture();
    let objects = fixture.objects();
    let (transistor, passive) = (fixture.transistor, fixture.passive);
    assert!(
        fixture
            .database
            .delete_connector(fixture.figure, "c1")
            .expect("the connector should be deleted"),
        "the connector should have existed"
    );
    assert!(
        fixture
            .database
            .delete_instance(fixture.figure, "i1")
            .expect("the instance should be deleted"),
        "the instance should have existed"
    );
    assert!(
        fixture
            .database
            .delete_transistor(transistor)
            .expect("the transistor should be deleted"),
        "the transistor should have existed"
    );
    assert!(
        fixture
            .database
            .delete_passive(passive)
            .expect("the passive should be deleted"),
        "the passive should have existed"
    );
    assert!(
        fixture
            .database
            .delete_signal(fixture.figure, 1)
            .expect("the signal should be deleted"),
        "the signal should have existed"
    );
    assert!(
        fixture.database.delete_figure("top"),
        "the figure should have existed"
    );
    let outcomes = objects.map(|object| {
        (
            fixture
                .database
                .set_user_value(object, 1, LogicalUserValue::Integer(1))
                .expect_err("set should fail on a deleted object"),
            fixture
                .database
                .get_user_value(object, 1)
                .expect_err("get should fail on a deleted object"),
            fixture
                .database
                .remove_user_value(object, 1)
                .expect_err("remove should fail on a deleted object"),
        )
    });
    assert_eq!(
        outcomes,
        ERRORS.map(|error| (error, error, error)),
        "every deleted object kind should report its own invalid-handle error"
    );
}

#[test]
fn foreign_handles_are_rejected() {
    let fixture = fixture();
    let mut foreign = LogicalDatabase::new();
    let results = fixture
        .objects()
        .map(|object| foreign.set_user_value(object, 1, LogicalUserValue::Integer(1)));
    assert_eq!(
        results.map(|result| result.expect_err("a foreign handle should be rejected")),
        ERRORS,
        "every object kind should reject handles of another database"
    );
}
