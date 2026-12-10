use maelstrom_concord::concord::mbk::logical::{
    LogicalConnectorId, LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId,
    LogicalFigureMode, LogicalSignalId, LogicalSignalType, try_figure_mode,
};
use maelstrom_concord::concord::mbk::util::namealloc;

fn database_with_figure(name: &str) -> (LogicalDatabase, LogicalFigureId) {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure(name)
        .expect("the figure should be created");
    (database, figure)
}

fn stale_figure(database: &mut LogicalDatabase, name: &str) -> LogicalFigureId {
    let figure = database
        .create_figure(name)
        .expect("the doomed figure should be created");
    assert!(
        database.delete_figure(name),
        "the doomed figure should be deleted"
    );
    figure
}

fn foreign_figure() -> LogicalFigureId {
    LogicalDatabase::new()
        .create_figure("foreign")
        .expect("the foreign figure should be created")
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

fn connector(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    name: &str,
) -> LogicalConnectorId {
    database
        .create_connector(figure, name, None, LogicalDirection::Input)
        .expect("the connector should be created")
}

fn connector_names(database: &LogicalDatabase, figure: LogicalFigureId) -> Vec<String> {
    database
        .get_figure(figure)
        .expect("the figure should exist")
        .get_connector_ids()
        .into_iter()
        .map(|id| {
            database
                .get_connector(id)
                .expect("the listed connector should exist")
                .get_name()
                .to_owned()
        })
        .collect()
}

fn connectors_in_traversal_order(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    names: &[&str],
) {
    for name in names.iter().rev().copied() {
        connector(database, figure, name);
    }
}

fn connector_order_error(names: &[&str]) -> LogicalError {
    let (mut database, figure) = database_with_figure("connector-order");
    connectors_in_traversal_order(&mut database, figure, names);
    database
        .check_connector_order(figure)
        .expect_err("the connector order should be rejected")
}

#[test]
fn new_error_variants_have_messages() {
    let errors = [
        (
            LogicalError::InvalidTransistor,
            "logical transistor handle is foreign or stale",
        ),
        (
            LogicalError::InvalidPassive,
            "logical passive element handle is foreign or stale",
        ),
        (
            LogicalError::ConnectorMismatch,
            "flattened model connector has no instance terminal",
        ),
        (
            LogicalError::InvalidPassiveType,
            "logical passive element type is unsupported for its kind",
        ),
        (
            LogicalError::InvalidSignalSize,
            "logical signal block size must be positive",
        ),
        (
            LogicalError::SignalBlocksAllocated,
            "logical signal block size cannot change after signals were added",
        ),
        (
            LogicalError::InvalidMode,
            "logical figure mode is unsupported",
        ),
        (
            LogicalError::DuplicateConnectorRadical,
            "logical connector radical is used more than once",
        ),
        (
            LogicalError::InvalidConnectorVectorIndex,
            "logical connector vector index must contain only ASCII digits",
        ),
        (
            LogicalError::ConnectorVectorIndexOverflow,
            "logical connector vector index exceeds the supported integer range",
        ),
        (
            LogicalError::NonContiguousConnectorVector,
            "logical connector vector radical is not contiguous",
        ),
        (
            LogicalError::InvalidConnectorVectorOrder,
            "logical connector vector indices do not follow a constant unit step",
        ),
    ];
    for (error, message) in errors {
        assert_eq!(error.to_string(), message, "{error:?} should be described");
    }
}

#[test]
fn figure_modes_convert_to_and_from_alliance_codes() {
    assert_eq!(
        LogicalFigureMode::from_code('A'),
        Some(LogicalFigureMode::All)
    );
    assert_eq!(
        LogicalFigureMode::from_code('P'),
        Some(LogicalFigureMode::Interface)
    );
    assert_eq!(LogicalFigureMode::from_code('Z'), None, "Z is not a mode");
    assert_eq!(LogicalFigureMode::All.code(), 'A', "All should be A");
    assert_eq!(
        LogicalFigureMode::Interface.code(),
        'P',
        "Interface should be P"
    );
    assert_eq!(
        try_figure_mode('P').expect("P should be accepted"),
        LogicalFigureMode::Interface
    );
    assert_eq!(
        try_figure_mode('Q').expect_err("Q should be rejected"),
        LogicalError::InvalidMode
    );
}

#[test]
fn set_figure_mode_updates_the_mode() {
    let (mut database, figure) = database_with_figure("mode");
    database
        .set_figure_mode(figure, LogicalFigureMode::Interface)
        .expect("the mode should change");
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_mode(),
        LogicalFigureMode::Interface
    );
}

#[test]
fn set_figure_mode_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("mode");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .set_figure_mode(stale, LogicalFigureMode::All)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn set_signal_size_changes_an_empty_figure() {
    let (mut database, figure) = database_with_figure("size");
    database
        .set_signal_size(figure, 16)
        .expect("an empty figure accepts a size");
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_signal_size(),
        16
    );
}

#[test]
fn set_signal_size_rejects_zero() {
    let (mut database, figure) = database_with_figure("size");
    assert_eq!(
        database
            .set_signal_size(figure, 0)
            .expect_err("zero should be rejected"),
        LogicalError::InvalidSignalSize
    );
}

#[test]
fn set_signal_size_rejects_figures_that_had_signals() {
    let (mut database, figure) = database_with_figure("size");
    signal(&mut database, figure, 1);
    assert_eq!(
        database
            .set_signal_size(figure, 16)
            .expect_err("a figure with signals should be rejected"),
        LogicalError::SignalBlocksAllocated
    );
}

#[test]
fn set_signal_size_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("size");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .set_signal_size(stale, 16)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn model_figures_use_their_own_namespace() {
    let (mut database, figure) = database_with_figure("shared");
    let model = database
        .create_model_figure("SHARED")
        .expect("a model may reuse a figure name");
    assert_ne!(model, figure, "model and figure handles should differ");
    assert_eq!(
        database.get_model_figure("shared"),
        Some(model),
        "the model should be found case-insensitively"
    );
    assert_eq!(
        database.get_figure_by_name("shared"),
        Some(figure),
        "the main list should be unaffected"
    );
}

#[test]
fn model_figures_reject_empty_and_repeated_names() {
    let mut database = LogicalDatabase::new();
    database
        .create_model_figure("model")
        .expect("the model should be created");
    assert_eq!(
        database
            .create_model_figure("")
            .expect_err("an empty name should be rejected"),
        LogicalError::EmptyName
    );
    assert_eq!(
        database
            .create_model_figure("MODEL")
            .expect_err("a repeated name should be rejected"),
        LogicalError::DuplicateFigure
    );
}

#[test]
fn free_model_figures_invalidates_models_only() {
    let (mut database, figure) = database_with_figure("kept");
    let model = database
        .create_model_figure("temp")
        .expect("the model should be created");
    database.free_model_figures();
    assert_eq!(
        database.get_model_figure("temp"),
        None,
        "the model list should be empty"
    );
    assert_eq!(
        database
            .get_figure(model)
            .expect_err("the freed model handle should be stale"),
        LogicalError::InvalidFigure
    );
    assert!(
        database.get_figure(figure).is_ok(),
        "the main list should survive"
    );
    database
        .create_model_figure("temp")
        .expect("the name should be reusable after freeing");
}

#[test]
fn delete_signal_removes_it_from_every_lookup() {
    let (mut database, figure) = database_with_figure("sig");
    let first = signal(&mut database, figure, 1);
    let second = signal(&mut database, figure, 2);
    assert!(
        database
            .delete_signal(figure, 1)
            .expect("the deletion should run"),
        "an existing signal should be deleted"
    );
    assert_eq!(
        database
            .get_signal(first)
            .expect_err("the handle should be stale"),
        LogicalError::InvalidSignal
    );
    assert_eq!(
        database
            .get_signal_by_index(figure, 1)
            .expect("the lookup should run"),
        None,
        "the index should be free"
    );
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_signal_ids(),
        vec![second],
        "only the surviving signal should be listed"
    );
    signal(&mut database, figure, 1);
}

#[test]
fn delete_signal_reports_missing_indexes() {
    let (mut database, figure) = database_with_figure("sig");
    assert!(
        !database
            .delete_signal(figure, 9)
            .expect("the deletion should run"),
        "a missing signal is not deleted"
    );
}

#[test]
fn delete_signal_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("sig");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .delete_signal(stale, 1)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn delete_connector_removes_it_from_every_lookup() {
    let (mut database, figure) = database_with_figure("con");
    let first = connector(&mut database, figure, "a");
    connector(&mut database, figure, "b");
    assert!(
        database
            .delete_connector(figure, "A")
            .expect("the deletion should run"),
        "an existing connector should be deleted"
    );
    assert_eq!(
        database
            .get_connector(first)
            .expect_err("the handle should be stale"),
        LogicalError::InvalidConnector
    );
    assert_eq!(
        database
            .get_connector_by_name(figure, "a")
            .expect("the lookup should run"),
        None,
        "the name should be free"
    );
    assert_eq!(connector_names(&database, figure), ["b"]);
}

#[test]
fn delete_connector_reports_missing_names() {
    let (mut database, figure) = database_with_figure("con");
    assert!(
        !database
            .delete_connector(figure, "none")
            .expect("the deletion should run"),
        "a missing connector is not deleted"
    );
}

#[test]
fn delete_connector_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("con");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .delete_connector(stale, "a")
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

fn figure_with_instances(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    model: LogicalFigureId,
    names: &[&str],
) {
    for name in names {
        database
            .create_instance(figure, model, name, &[])
            .expect("the instance should be created");
    }
}

#[test]
fn delete_instance_keeps_the_model_while_another_instance_uses_it() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["u1", "u2"]);
    let first = database
        .get_instance_by_name(figure, "u1")
        .expect("the lookup should run")
        .expect("u1 should exist");
    assert!(
        database
            .delete_instance(figure, "U1")
            .expect("the deletion should run"),
        "an existing instance should be deleted"
    );
    assert_eq!(
        database
            .get_instance(first)
            .expect_err("the handle should be stale"),
        LogicalError::InvalidInstance
    );
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_model_names(),
        [namealloc("leaf")],
        "the model is still instantiated by u2"
    );
}

#[test]
fn delete_instance_drops_the_last_use_of_a_model() {
    let (mut database, figure) = database_with_figure("top");
    let leaf = database
        .create_figure("leaf")
        .expect("the model should be created");
    let other = database
        .create_figure("other")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, leaf, &["u1"]);
    figure_with_instances(&mut database, figure, other, &["u2"]);
    database
        .delete_instance(figure, "u1")
        .expect("the deletion should run");
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_model_names(),
        [namealloc("other")],
        "only the unused model should leave the list"
    );
}

#[test]
fn delete_instance_reports_missing_names() {
    let (mut database, figure) = database_with_figure("top");
    assert!(
        !database
            .delete_instance(figure, "none")
            .expect("the deletion should run"),
        "a missing instance is not deleted"
    );
}

#[test]
fn delete_instance_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("top");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .delete_instance(stale, "u1")
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn delete_instance_falls_back_to_the_older_star_instance() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["*", "*"]);
    let ids = database
        .get_figure(figure)
        .expect("the figure should exist")
        .get_instance_ids();
    let (newest, oldest) = (ids[0], ids[1]);
    assert_eq!(
        database
            .get_instance_by_name(figure, "*")
            .expect("the lookup should run"),
        Some(newest),
        "the newest star instance is found first"
    );
    database
        .delete_instance(figure, "*")
        .expect("the first deletion should run");
    assert_eq!(
        database
            .get_instance_by_name(figure, "*")
            .expect("the lookup should run"),
        Some(oldest),
        "the older star instance becomes visible"
    );
    database
        .delete_instance(figure, "*")
        .expect("the second deletion should run");
    assert_eq!(
        database
            .get_instance_by_name(figure, "*")
            .expect("the lookup should run"),
        None,
        "no star instance remains"
    );
}

#[test]
fn rename_figure_moves_the_name() {
    let (mut database, figure) = database_with_figure("old");
    database
        .rename_figure(figure, "NEW")
        .expect("the rename should work");
    assert_eq!(database.get_figure_by_name("old"), None, "old name is free");
    assert_eq!(database.get_figure_by_name("new"), Some(figure));
    assert_eq!(
        database
            .get_figure(figure)
            .expect("the figure should exist")
            .get_name(),
        "new"
    );
}

#[test]
fn rename_figure_rejects_repeated_and_empty_names() {
    let (mut database, figure) = database_with_figure("one");
    database
        .create_figure("two")
        .expect("the second figure should be created");
    assert_eq!(
        database
            .rename_figure(figure, "two")
            .expect_err("a taken name should be rejected"),
        LogicalError::DuplicateFigure
    );
    assert_eq!(
        database
            .rename_figure(figure, "ONE")
            .expect_err("the current name counts as taken"),
        LogicalError::DuplicateFigure
    );
    assert_eq!(
        database
            .rename_figure(figure, "")
            .expect_err("an empty name should be rejected"),
        LogicalError::EmptyName
    );
}

#[test]
fn rename_figure_rejects_model_list_figures() {
    let mut database = LogicalDatabase::new();
    let model = database
        .create_model_figure("model")
        .expect("the model should be created");
    assert_eq!(
        database
            .rename_figure(model, "other")
            .expect_err("model figures are not in the main list"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn rename_figure_rejects_stale_and_foreign_figures() {
    let (mut database, _) = database_with_figure("one");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .rename_figure(stale, "x")
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
    assert_eq!(
        database
            .rename_figure(foreign_figure(), "x")
            .expect_err("a foreign figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn rename_connector_keeps_position_and_updates_lookup() {
    let (mut database, figure) = database_with_figure("con");
    connector(&mut database, figure, "a");
    let middle = connector(&mut database, figure, "b");
    connector(&mut database, figure, "c");
    database
        .rename_connector(middle, "Z")
        .expect("the rename should work");
    assert_eq!(
        connector_names(&database, figure),
        ["c", "z", "a"],
        "the renamed connector keeps its slot"
    );
    assert_eq!(
        database
            .get_connector_by_name(figure, "z")
            .expect("the lookup should run"),
        Some(middle)
    );
    assert_eq!(
        database
            .get_connector_by_name(figure, "b")
            .expect("the lookup should run"),
        None,
        "the old name is free"
    );
}

#[test]
fn rename_connector_rejects_repeated_and_empty_names() {
    let (mut database, figure) = database_with_figure("con");
    let first = connector(&mut database, figure, "a");
    connector(&mut database, figure, "b");
    assert_eq!(
        database
            .rename_connector(first, "B")
            .expect_err("a taken name should be rejected"),
        LogicalError::DuplicateConnector
    );
    assert_eq!(
        database
            .rename_connector(first, "a")
            .expect_err("the current name counts as taken"),
        LogicalError::DuplicateConnector
    );
    assert_eq!(
        database
            .rename_connector(first, "")
            .expect_err("an empty name should be rejected"),
        LogicalError::EmptyName
    );
}

#[test]
fn rename_connector_rejects_deleted_connectors() {
    let (mut database, figure) = database_with_figure("con");
    let first = connector(&mut database, figure, "a");
    database
        .delete_connector(figure, "a")
        .expect("the deletion should run");
    assert_eq!(
        database
            .rename_connector(first, "b")
            .expect_err("a deleted connector should be rejected"),
        LogicalError::InvalidConnector
    );
}

#[test]
fn rename_connector_rejects_stale_figures_and_foreign_handles() {
    let (mut database, figure) = database_with_figure("con");
    let first = connector(&mut database, figure, "a");
    let mut other = LogicalDatabase::new();
    assert_eq!(
        other
            .rename_connector(first, "b")
            .expect_err("a foreign connector should be rejected"),
        LogicalError::InvalidConnector
    );
    assert!(
        database.delete_figure("con"),
        "the figure should be deleted"
    );
    assert_eq!(
        database
            .rename_connector(first, "b")
            .expect_err("a connector of a deleted figure should be rejected"),
        LogicalError::InvalidConnector
    );
}

#[test]
fn rename_instance_updates_lookup() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["u1"]);
    let id = database
        .get_instance_by_name(figure, "u1")
        .expect("the lookup should run")
        .expect("u1 should exist");
    database
        .rename_instance(id, "U9")
        .expect("the rename should work");
    assert_eq!(
        database
            .get_instance_by_name(figure, "u9")
            .expect("the lookup should run"),
        Some(id)
    );
    assert_eq!(
        database
            .get_instance_by_name(figure, "u1")
            .expect("the lookup should run"),
        None,
        "the old name is free"
    );
    assert_eq!(
        database
            .get_instance(id)
            .expect("the instance should exist")
            .get_name(),
        "u9"
    );
}

#[test]
fn rename_instance_allows_the_star_name_to_repeat() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["*", "u1", "u2"]);
    let u1 = database
        .get_instance_by_name(figure, "u1")
        .expect("the lookup should run")
        .expect("u1 should exist");
    let u2 = database
        .get_instance_by_name(figure, "u2")
        .expect("the lookup should run")
        .expect("u2 should exist");
    database.rename_instance(u1, "*").expect("star may repeat");
    database
        .rename_instance(u2, "*")
        .expect("star may repeat again");
    assert_eq!(
        database
            .get_instance_by_name(figure, "*")
            .expect("the lookup should run"),
        Some(u2),
        "the newest star instance wins"
    );
}

#[test]
fn rename_instance_away_from_star_keeps_the_remaining_star() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["*", "*"]);
    let ids = database
        .get_figure(figure)
        .expect("the figure should exist")
        .get_instance_ids();
    database
        .rename_instance(ids[0], "named")
        .expect("the rename should work");
    assert_eq!(
        database
            .get_instance_by_name(figure, "*")
            .expect("the lookup should run"),
        Some(ids[1]),
        "the older star instance stays reachable"
    );
}

#[test]
fn rename_instance_rejects_repeated_and_empty_names() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["u1", "u2"]);
    let u1 = database
        .get_instance_by_name(figure, "u1")
        .expect("the lookup should run")
        .expect("u1 should exist");
    assert_eq!(
        database
            .rename_instance(u1, "u2")
            .expect_err("a taken name should be rejected"),
        LogicalError::DuplicateInstance
    );
    assert_eq!(
        database
            .rename_instance(u1, "")
            .expect_err("an empty name should be rejected"),
        LogicalError::EmptyName
    );
}

#[test]
fn rename_instance_rejects_deleted_instances_stale_figures_and_foreign_handles() {
    let (mut database, figure) = database_with_figure("top");
    let model = database
        .create_figure("leaf")
        .expect("the model should be created");
    figure_with_instances(&mut database, figure, model, &["u1"]);
    let u1 = database
        .get_instance_by_name(figure, "u1")
        .expect("the lookup should run")
        .expect("u1 should exist");
    assert_eq!(
        LogicalDatabase::new()
            .rename_instance(u1, "x")
            .expect_err("a foreign instance should be rejected"),
        LogicalError::InvalidInstance
    );
    database
        .delete_instance(figure, "u1")
        .expect("the deletion should run");
    assert_eq!(
        database
            .rename_instance(u1, "x")
            .expect_err("a deleted instance should be rejected"),
        LogicalError::InvalidInstance
    );
    assert!(
        database.delete_figure("top"),
        "the figure should be deleted"
    );
    assert_eq!(
        database
            .rename_instance(u1, "x")
            .expect_err("an instance of a deleted figure should be rejected"),
        LogicalError::InvalidInstance
    );
}

#[test]
fn give_signal_creates_an_unnamed_internal_signal_once() {
    let (mut database, figure) = database_with_figure("give");
    let created = database
        .give_signal(figure, 7)
        .expect("the signal should be created");
    let record = database
        .get_signal(created)
        .expect("the signal should exist");
    assert_eq!(record.get_index(), 7);
    assert!(record.get_aliases().is_empty(), "no alias is created");
    assert_eq!(record.get_type(), LogicalSignalType::Internal);
    assert_eq!(
        database
            .give_signal(figure, 7)
            .expect("the signal should be found"),
        created,
        "the existing signal is returned"
    );
}

#[test]
fn give_signal_rejects_bad_indexes_and_figures() {
    let (mut database, figure) = database_with_figure("give");
    assert_eq!(
        database
            .give_signal(figure, 0)
            .expect_err("index zero should be rejected"),
        LogicalError::InvalidSignalIndex
    );
    assert_eq!(
        database
            .give_signal(foreign_figure(), 1)
            .expect_err("a foreign figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn signal_aliases_can_be_added_and_removed() {
    let (mut database, figure) = database_with_figure("alias");
    let id = signal(&mut database, figure, 1);
    database
        .add_signal_alias(id, "Extra")
        .expect("the alias should be added");
    assert_eq!(
        database
            .get_signal(id)
            .expect("the signal should exist")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        ["extra", "s1"],
        "new aliases go first"
    );
    assert!(
        database
            .remove_signal_alias(id, "EXTRA")
            .expect("the removal should run"),
        "an existing alias is removed"
    );
    assert!(
        !database
            .remove_signal_alias(id, "extra")
            .expect("the removal should run"),
        "a missing alias is not removed"
    );
    assert_eq!(
        database
            .get_signal(id)
            .expect("the signal should exist")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        ["s1"]
    );
}

#[test]
fn signal_alias_operations_reject_empty_names_and_stale_signals() {
    let (mut database, figure) = database_with_figure("alias");
    let id = signal(&mut database, figure, 1);
    assert_eq!(
        database
            .add_signal_alias(id, "")
            .expect_err("an empty alias should be rejected"),
        LogicalError::EmptyName
    );
    database
        .delete_signal(figure, 1)
        .expect("the deletion should run");
    assert_eq!(
        database
            .add_signal_alias(id, "x")
            .expect_err("a stale signal should be rejected"),
        LogicalError::InvalidSignal
    );
    assert_eq!(
        database
            .remove_signal_alias(id, "x")
            .expect_err("a stale signal should be rejected"),
        LogicalError::InvalidSignal
    );
}

#[test]
fn set_signal_type_updates_the_classification() {
    let (mut database, figure) = database_with_figure("type");
    let id = signal(&mut database, figure, 1);
    database
        .set_signal_type(id, LogicalSignalType::External)
        .expect("the type should change");
    assert_eq!(
        database
            .get_signal(id)
            .expect("the signal should exist")
            .get_type(),
        LogicalSignalType::External
    );
    database
        .delete_signal(figure, 1)
        .expect("the deletion should run");
    assert_eq!(
        database
            .set_signal_type(id, LogicalSignalType::Internal)
            .expect_err("a stale signal should be rejected"),
        LogicalError::InvalidSignal
    );
}

#[test]
fn set_connector_signal_attaches_and_detaches() {
    let (mut database, figure) = database_with_figure("con");
    let id = connector(&mut database, figure, "a");
    let attached = signal(&mut database, figure, 1);
    database
        .set_connector_signal(id, Some(attached))
        .expect("the signal should attach");
    assert_eq!(
        database
            .get_connector(id)
            .expect("the connector should exist")
            .get_signal(),
        Some(attached)
    );
    database
        .set_connector_signal(id, None)
        .expect("the signal should detach");
    assert_eq!(
        database
            .get_connector(id)
            .expect("the connector should exist")
            .get_signal(),
        None
    );
}

#[test]
fn set_connector_signal_rejects_signals_of_other_figures() {
    let (mut database, figure) = database_with_figure("con");
    let id = connector(&mut database, figure, "a");
    let other = database
        .create_figure("other")
        .expect("the other figure should be created");
    let outsider = signal(&mut database, other, 1);
    assert_eq!(
        database
            .set_connector_signal(id, Some(outsider))
            .expect_err("a signal of another figure should be rejected"),
        LogicalError::InvalidSignal
    );
}

#[test]
fn set_connector_signal_rejects_stale_connectors() {
    let (mut database, figure) = database_with_figure("con");
    let id = connector(&mut database, figure, "a");
    database
        .delete_connector(figure, "a")
        .expect("the deletion should run");
    assert_eq!(
        database
            .set_connector_signal(id, None)
            .expect_err("a deleted connector should be rejected"),
        LogicalError::InvalidConnector
    );
}

fn named_signal(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    aliases: &[&str],
) -> LogicalSignalId {
    database
        .create_signal(figure, 5, aliases, LogicalSignalType::Internal)
        .expect("the signal should be created")
}

#[test]
fn signal_name_prefers_the_alias_with_the_fewest_separators() {
    let (mut database, figure) = database_with_figure("name");
    let id = named_signal(&mut database, figure, &["a.b.c", "d.e", "f.g"]);
    assert_eq!(
        database
            .get_signal_name(id)
            .expect("the name should resolve"),
        "d.e",
        "the first alias with the fewest separators wins"
    );
}

#[test]
fn signal_name_honours_the_database_separator() {
    let (mut database, figure) = database_with_figure("name");
    database.set_separator('_');
    let id = named_signal(&mut database, figure, &["a_b_c", "d.e.f.g"]);
    assert_eq!(
        database
            .get_signal_name(id)
            .expect("the name should resolve"),
        "d.e.f.g",
        "only the configured separator counts"
    );
}

#[test]
fn signal_name_falls_back_to_the_index() {
    let (mut database, figure) = database_with_figure("name");
    let id = named_signal(&mut database, figure, &[]);
    assert_eq!(
        database
            .get_signal_name(id)
            .expect("the name should resolve"),
        "5"
    );
}

#[test]
fn signal_name_ignores_aliases_with_a_thousand_separators() {
    let (mut database, figure) = database_with_figure("name");
    let deep = ".".repeat(1000);
    let only_deep = named_signal(&mut database, figure, &[deep.as_str()]);
    assert_eq!(
        database
            .get_signal_name(only_deep)
            .expect("the name should resolve"),
        "5",
        "the deep alias is unusable"
    );
    let mixed = database
        .create_signal(
            figure,
            6,
            &[deep.as_str(), "plain"],
            LogicalSignalType::Internal,
        )
        .expect("the signal should be created");
    assert_eq!(
        database
            .get_signal_name(mixed)
            .expect("the name should resolve"),
        "plain",
        "a usable alias still wins"
    );
}

#[test]
fn signal_name_rejects_stale_signals() {
    let (mut database, figure) = database_with_figure("name");
    let id = named_signal(&mut database, figure, &["a"]);
    database
        .delete_signal(figure, 5)
        .expect("the deletion should run");
    assert_eq!(
        database
            .get_signal_name(id)
            .expect_err("a stale signal should be rejected"),
        LogicalError::InvalidSignal
    );
}

#[test]
fn sort_connectors_lists_names_in_descending_order() {
    let (mut database, figure) = database_with_figure("sort");
    for name in ["b", "a", "c"] {
        connector(&mut database, figure, name);
    }
    database
        .sort_connectors(figure)
        .expect("the sort should run");
    assert_eq!(connector_names(&database, figure), ["c", "b", "a"]);
}

#[test]
fn sort_connectors_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("sort");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .sort_connectors(stale)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}

#[test]
fn check_connector_order_accepts_current_traversal_order_without_mutating() {
    let cases: &[&[&str]] = &[
        &["bus 0", "bus 1", "bus 2"],
        &["bus 2", "bus 1", "bus 0"],
        &["single 7"],
        &["empty ", "empty 1"],
    ];
    for names in cases {
        let (mut database, figure) = database_with_figure("connector-order");
        connectors_in_traversal_order(&mut database, figure, names);
        let before = connector_names(&database, figure);

        assert_eq!(
            before,
            names
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        );
        database
            .check_connector_order(figure)
            .expect("a valid connector traversal order should pass");
        assert_eq!(connector_names(&database, figure), before);
    }
}

#[test]
fn check_connector_order_accepts_an_empty_figure() {
    let (database, figure) = database_with_figure("empty-connector-order");
    database
        .check_connector_order(figure)
        .expect("an empty connector list should pass");
}

#[test]
fn check_connector_order_rejects_reused_scalar_radicals() {
    for names in [&["bus", "bus 0"][..], &["bus 0", "bus"][..]] {
        assert_eq!(
            connector_order_error(names),
            LogicalError::DuplicateConnectorRadical
        );
    }
}

#[test]
fn check_connector_order_rejects_noncontiguous_vector_radicals() {
    for names in [
        &["bus 0", "other 0", "bus 1"][..],
        &["bus 0", "other", "bus 1"][..],
    ] {
        assert_eq!(
            connector_order_error(names),
            LogicalError::NonContiguousConnectorVector
        );
    }
}

#[test]
fn check_connector_order_rejects_malformed_vector_suffixes() {
    assert_eq!(
        connector_order_error(&["bus 1x"]),
        LogicalError::InvalidConnectorVectorIndex
    );
}

#[test]
fn check_connector_order_rejects_non_unit_or_changing_vector_steps() {
    for names in [
        &["bus 0", "bus 2"][..],
        &["bus 0", "bus 1", "bus 3"][..],
        &["bus 3", "bus 2", "bus 0"][..],
    ] {
        assert_eq!(
            connector_order_error(names),
            LogicalError::InvalidConnectorVectorOrder
        );
    }
}

#[test]
fn check_connector_order_rejects_vector_index_overflow() {
    assert_eq!(
        connector_order_error(&["bus 2147483648"]),
        LogicalError::ConnectorVectorIndexOverflow
    );
}

#[test]
fn check_connector_order_rejects_foreign_and_stale_figures() {
    let (mut database, _) = database_with_figure("connector-order");
    let stale = stale_figure(&mut database, "stale-connector-order");
    for figure in [stale, foreign_figure()] {
        assert_eq!(
            database
                .check_connector_order(figure)
                .expect_err("an invalid figure handle should be rejected"),
            LogicalError::InvalidFigure
        );
    }
}

#[test]
fn sort_signals_lists_display_names_in_ascending_order() {
    let (mut database, figure) = database_with_figure("sort");
    for (index, alias) in [(1, "m"), (2, "z"), (3, "a")] {
        database
            .create_signal(figure, index, &[alias], LogicalSignalType::Internal)
            .expect("the signal should be created");
    }
    database.sort_signals(figure).expect("the sort should run");
    let names = database
        .get_figure(figure)
        .expect("the figure should exist")
        .get_signal_ids()
        .into_iter()
        .map(|id| {
            database
                .get_signal_name(id)
                .expect("the listed signal should exist")
        })
        .collect::<Vec<_>>();
    assert_eq!(names, ["a", "m", "z"]);
}

#[test]
fn sort_signals_rejects_stale_figures() {
    let (mut database, _) = database_with_figure("sort");
    let stale = stale_figure(&mut database, "gone");
    assert_eq!(
        database
            .sort_signals(stale)
            .expect_err("a stale figure should be rejected"),
        LogicalError::InvalidFigure
    );
}
