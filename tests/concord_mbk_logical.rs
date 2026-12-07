use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalError, LogicalSignalType, try_direction,
    try_signal_type,
};

#[test]
fn logical_database_default_and_error_display_are_complete() {
    let mut database = LogicalDatabase::default();
    assert!(database.create_figure("default").is_ok());

    let errors = [
        (LogicalError::EmptyName, "logical MBK names cannot be empty"),
        (
            LogicalError::DuplicateFigure,
            "logical figure name already exists",
        ),
        (
            LogicalError::DuplicateSignalIndex,
            "logical signal index already exists",
        ),
        (
            LogicalError::InvalidSignalIndex,
            "logical signal index must be positive",
        ),
        (
            LogicalError::DuplicateConnector,
            "logical connector name already exists",
        ),
        (
            LogicalError::DuplicateInstance,
            "logical instance name already exists",
        ),
        (
            LogicalError::RecursiveInstance,
            "a logical figure cannot instantiate itself",
        ),
        (
            LogicalError::ConnectorCountMismatch,
            "instance mapping count differs from model connector count",
        ),
        (
            LogicalError::InvalidFigure,
            "logical figure handle is foreign or stale",
        ),
        (
            LogicalError::InvalidSignal,
            "logical signal handle is foreign or stale",
        ),
        (
            LogicalError::InvalidConnector,
            "logical connector handle is foreign or stale",
        ),
        (
            LogicalError::InvalidInstance,
            "logical instance handle is foreign or stale",
        ),
        (
            LogicalError::InvalidSignalType,
            "logical signal type is unsupported",
        ),
        (
            LogicalError::InvalidDirection,
            "logical connector direction is unsupported",
        ),
    ];
    for (error, message) in errors {
        assert_eq!(error.to_string(), message);
        let _: &dyn std::error::Error = &error;
    }
}

#[test]
fn logical_enum_codes_match_alliance_headers() {
    let signal_types = [
        (LogicalSignalType::Internal, 'I'),
        (LogicalSignalType::External, 'E'),
    ];
    for (signal_type, code) in signal_types {
        assert_eq!(signal_type.code(), code);
        assert_eq!(LogicalSignalType::from_code(code), Some(signal_type));
        assert_eq!(try_signal_type(code), Ok(signal_type));
    }
    assert_eq!(LogicalSignalType::from_code('?'), None);
    assert_eq!(try_signal_type('?'), Err(LogicalError::InvalidSignalType));

    let directions = [
        (LogicalDirection::Input, 'I', true, false),
        (LogicalDirection::Output, 'O', false, true),
        (LogicalDirection::Unknown, 'X', false, false),
        (LogicalDirection::InOut, 'B', true, true),
        (LogicalDirection::Tristate, 'Z', false, true),
        (LogicalDirection::Transceiver, 'T', true, true),
        (LogicalDirection::Transceiver2, 'P', true, true),
        (LogicalDirection::Transceiver3, 'R', true, true),
        (LogicalDirection::Transceiver4, 'L', true, true),
    ];
    for (direction, code, receives, drives) in directions {
        assert_eq!(direction.code(), code);
        assert_eq!(LogicalDirection::from_code(code), Some(direction));
        assert_eq!(try_direction(code), Ok(direction));
        assert_eq!(direction.is_receiving(), receives);
        assert_eq!(direction.is_driving(), drives);
    }
    assert_eq!(LogicalDirection::from_code('?'), None);
    assert_eq!(try_direction('?'), Err(LogicalError::InvalidDirection));
}

#[test]
fn logical_figures_signals_and_connectors_keep_scoped_handles() {
    let mut database = LogicalDatabase::new();
    let figure_id = database
        .create_figure("Top")
        .expect("logical figure should be created");
    let signal_id = database
        .create_signal(
            figure_id,
            7,
            &["Data", "DATA_ALIAS"],
            LogicalSignalType::External,
        )
        .expect("logical signal should be created");
    let connector_id = database
        .create_connector(figure_id, "Input", Some(signal_id), LogicalDirection::Input)
        .expect("logical connector should be created");

    assert_eq!(database.get_figure_by_name("TOP"), Some(figure_id));
    assert_eq!(
        database
            .get_figure(figure_id)
            .expect("figure handle should resolve")
            .get_name(),
        "top"
    );
    let signal = database
        .get_signal(signal_id)
        .expect("signal handle should resolve");
    assert_eq!(signal.get_index(), 7);
    assert_eq!(
        signal
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        &["data".to_owned(), "data_alias".to_owned()]
    );
    assert_eq!(signal.get_type(), LogicalSignalType::External);
    assert_eq!(
        database.get_signal_by_index(figure_id, 7),
        Ok(Some(signal_id))
    );
    assert_eq!(database.get_signal_by_index(figure_id, 8), Ok(None));

    let connector = database
        .get_connector(connector_id)
        .expect("connector handle should resolve");
    assert_eq!(connector.get_name(), "input");
    assert_eq!(connector.get_signal(), Some(signal_id));
    assert_eq!(connector.get_direction(), LogicalDirection::Input);
    assert_eq!(
        database.get_connector_by_name(figure_id, "INPUT"),
        Ok(Some(connector_id))
    );
    assert_eq!(
        database.get_connector_by_name(figure_id, "missing"),
        Ok(None)
    );
}

#[test]
fn logical_database_rejects_duplicate_invalid_and_foreign_objects() {
    let mut database = LogicalDatabase::new();
    assert_eq!(database.create_figure(""), Err(LogicalError::EmptyName));
    let figure_id = database
        .create_figure("cell")
        .expect("logical figure should be created");
    assert_eq!(
        database.create_figure("CELL"),
        Err(LogicalError::DuplicateFigure)
    );
    assert_eq!(
        database.create_signal(figure_id, 0, &[], LogicalSignalType::Internal),
        Err(LogicalError::InvalidSignalIndex)
    );
    assert_eq!(
        database.create_signal(figure_id, -1, &[], LogicalSignalType::Internal),
        Err(LogicalError::InvalidSignalIndex)
    );
    assert_eq!(
        database.create_signal(figure_id, 1, &[""], LogicalSignalType::Internal),
        Err(LogicalError::EmptyName)
    );

    let signal_id = database
        .create_signal(figure_id, 1, &["net"], LogicalSignalType::Internal)
        .expect("logical signal should be created");
    assert_eq!(
        database.create_signal(figure_id, 1, &[], LogicalSignalType::Internal),
        Err(LogicalError::DuplicateSignalIndex)
    );
    let connector_id = database
        .create_connector(figure_id, "port", None, LogicalDirection::Unknown)
        .expect("connector without a signal should be allowed");
    assert_eq!(
        database.create_connector(figure_id, "PORT", None, LogicalDirection::Input),
        Err(LogicalError::DuplicateConnector)
    );
    assert_eq!(
        database.create_connector(figure_id, "", Some(signal_id), LogicalDirection::Input),
        Err(LogicalError::EmptyName)
    );

    let mut other_database = LogicalDatabase::new();
    let other_figure_id = other_database
        .create_figure("other")
        .expect("second logical figure should be created");
    let other_signal_id = other_database
        .create_signal(
            other_figure_id,
            1,
            &["foreign"],
            LogicalSignalType::Internal,
        )
        .expect("foreign database signal should be created");
    assert_eq!(
        database.get_figure(other_figure_id),
        Err(LogicalError::InvalidFigure)
    );
    assert_eq!(
        database.create_signal(other_figure_id, 2, &[], LogicalSignalType::Internal),
        Err(LogicalError::InvalidFigure)
    );
    let bad_connector_id = database
        .create_connector(figure_id, "bad", Some(signal_id), LogicalDirection::Input)
        .expect("connector with a signal should be created");
    assert_eq!(
        database
            .get_connector(bad_connector_id)
            .expect("connector should resolve")
            .get_name(),
        "bad"
    );
    assert_eq!(
        database.create_connector(other_figure_id, "bad", None, LogicalDirection::Input),
        Err(LogicalError::InvalidFigure)
    );
    assert_eq!(
        database.create_connector(
            figure_id,
            "foreign-database",
            Some(other_signal_id),
            LogicalDirection::Input
        ),
        Err(LogicalError::InvalidSignal),
        "connector creation should reject a signal handle from another database"
    );
    assert_eq!(
        database.get_signal_by_index(other_figure_id, 1),
        Err(LogicalError::InvalidFigure),
        "signal lookup should reject a foreign figure handle"
    );
    assert_eq!(
        database.get_connector_by_name(other_figure_id, "bad"),
        Err(LogicalError::InvalidFigure),
        "connector lookup should reject a foreign figure handle"
    );
    assert_eq!(
        database.get_instance_by_name(other_figure_id, "bad"),
        Err(LogicalError::InvalidFigure),
        "instance lookup should reject a foreign figure handle"
    );
    assert_eq!(
        other_database.get_signal(signal_id),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(
        other_database.get_connector(connector_id),
        Err(LogicalError::InvalidConnector)
    );

    assert!(
        database.delete_figure("CELL"),
        "deleting a figure should invalidate its handles"
    );
    assert!(
        !database.delete_figure("cell"),
        "deleting a missing figure should report no change"
    );
    assert_eq!(
        database.get_figure(figure_id),
        Err(LogicalError::InvalidFigure)
    );
    assert_eq!(
        database.get_signal(signal_id),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(
        database.get_connector(connector_id),
        Err(LogicalError::InvalidConnector)
    );
}

#[test]
fn logical_instances_map_model_connectors_in_alliance_order() {
    let mut database = LogicalDatabase::new();
    let model_id = database
        .create_figure("model")
        .expect("model figure should be created");
    let top_id = database
        .create_figure("top")
        .expect("top figure should be created");
    database
        .create_connector(model_id, "first", None, LogicalDirection::Input)
        .expect("first model connector should be created");
    database
        .create_connector(model_id, "second", None, LogicalDirection::Output)
        .expect("second model connector should be created");
    let first_signal = database
        .create_signal(top_id, 1, &["a"], LogicalSignalType::Internal)
        .expect("first top signal should be created");
    let second_signal = database
        .create_signal(top_id, 2, &["b"], LogicalSignalType::Internal)
        .expect("second top signal should be created");
    let instance_id = database
        .create_instance(top_id, model_id, "u1", &[first_signal, second_signal])
        .expect("logical instance should be created");
    let instance = database
        .get_instance(instance_id)
        .expect("instance handle should resolve");
    assert_eq!(instance.get_name(), "u1");
    assert_eq!(instance.get_model(), model_id);
    assert_eq!(instance.get_terminals().len(), 2);
    assert_eq!(instance.get_terminals()[0].get_connector_name(), "second");
    assert_eq!(instance.get_terminals()[0].get_signal(), first_signal);
    assert_eq!(instance.get_terminals()[1].get_connector_name(), "first");
    assert_eq!(instance.get_terminals()[1].get_signal(), second_signal);
    assert_eq!(
        database.get_instance_by_name(top_id, "U1"),
        Ok(Some(instance_id))
    );

    let star_a = database
        .create_instance(top_id, model_id, "*", &[first_signal, second_signal])
        .expect("Alliance permits anonymous instance names");
    let star_b = database
        .create_instance(top_id, model_id, "*", &[first_signal, second_signal])
        .expect("Alliance permits repeated anonymous names");
    assert_ne!(star_a, star_b);
    assert_eq!(database.get_instance_by_name(top_id, "*"), Ok(Some(star_b)));
}

#[test]
fn logical_instances_reject_bad_models_mappings_and_handles() {
    let mut database = LogicalDatabase::new();
    let model_id = database
        .create_figure("model")
        .expect("model should be created");
    let top_id = database
        .create_figure("top")
        .expect("top should be created");
    database
        .create_connector(model_id, "pin", None, LogicalDirection::Input)
        .expect("model pin should be created");
    let signal_id = database
        .create_signal(top_id, 1, &["net"], LogicalSignalType::Internal)
        .expect("top signal should be created");
    assert_eq!(
        database.create_instance(top_id, model_id, "", &[signal_id]),
        Err(LogicalError::EmptyName)
    );
    assert_eq!(
        database.create_instance(top_id, model_id, "u1", &[]),
        Err(LogicalError::ConnectorCountMismatch)
    );
    assert_eq!(
        database.create_instance(top_id, top_id, "u1", &[signal_id]),
        Err(LogicalError::RecursiveInstance)
    );
    let instance_id = database
        .create_instance(top_id, model_id, "u1", &[signal_id])
        .expect("instance should be created");
    assert_eq!(
        database.create_instance(top_id, model_id, "U1", &[signal_id]),
        Err(LogicalError::DuplicateInstance)
    );
    let mut other_database = LogicalDatabase::new();
    let other_model = other_database
        .create_figure("other-model")
        .expect("other model should be created");
    let other_target = other_database
        .create_figure("other-target")
        .expect("other target should be created");
    let foreign_database_signal = other_database
        .create_signal(other_model, 1, &["foreign"], LogicalSignalType::Internal)
        .expect("foreign database signal should be created");
    assert_eq!(
        database.create_instance(top_id, model_id, "u3", &[foreign_database_signal]),
        Err(LogicalError::InvalidSignal),
        "instance creation should reject a signal handle from another database"
    );
    assert_eq!(
        database.create_instance(other_target, model_id, "u3", &[signal_id]),
        Err(LogicalError::InvalidFigure),
        "instance creation should reject a foreign target figure"
    );

    let foreign_signal = database
        .create_signal(model_id, 2, &["foreign"], LogicalSignalType::Internal)
        .expect("model signal should be created");
    assert_eq!(
        database.create_instance(top_id, model_id, "u2", &[foreign_signal]),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(
        database.create_connector(
            top_id,
            "foreign",
            Some(foreign_signal),
            LogicalDirection::Input
        ),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(database.get_instance_by_name(top_id, "missing"), Ok(None));

    assert_eq!(
        database.create_instance(top_id, other_model, "u2", &[signal_id]),
        Err(LogicalError::InvalidFigure)
    );
    assert_eq!(
        other_database.get_instance(instance_id),
        Err(LogicalError::InvalidInstance)
    );
    assert!(
        database.delete_figure("top"),
        "deleting the instance owner should invalidate instance handles"
    );
    assert_eq!(
        database.get_instance(instance_id),
        Err(LogicalError::InvalidInstance)
    );
}
