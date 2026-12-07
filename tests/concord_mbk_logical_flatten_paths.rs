use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId, LogicalPassiveKind,
    LogicalPassiveParams, LogicalPassiveType, LogicalSignalId, LogicalSignalType,
    LogicalTransistorGeometry, LogicalTransistorSignals, LogicalTransistorType,
};
use maelstrom_concord::concord::mbk::util::namealloc;

fn figure(database: &mut LogicalDatabase, name: &str) -> LogicalFigureId {
    database
        .create_figure(name)
        .expect("the fixture figure should be created")
}

fn signal(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    index: i64,
    alias: &str,
    kind: LogicalSignalType,
) -> LogicalSignalId {
    database
        .create_signal(figure, index, &[alias], kind)
        .expect("the fixture signal should be created")
}

#[test]
fn flatten_recursive_lists_a_retained_model_once_when_two_instances_share_it() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let kept = figure(&mut database, "kept");
    let model = figure(&mut database, "model");
    database
        .create_instance(top, kept, "k1", &[])
        .expect("the first kept instance should be created");
    database
        .create_instance(top, kept, "k2", &[])
        .expect("the second kept instance should be created");
    database
        .create_instance(top, model, "m1", &[])
        .expect("the flattened instance should be created");

    database
        .flatten_figure_recursive(top, false, &["KEPT"])
        .expect("the unkept instance should flatten");

    let top_figure = database
        .get_figure(top)
        .expect("the top should remain valid");
    assert_eq!(
        top_figure.get_model_names(),
        &[namealloc("kept")],
        "a retained model shared by two instances should be listed once"
    );
    assert!(
        database
            .get_instance_by_name(top, "k2")
            .expect("the top should remain valid")
            .is_some(),
        "instances whose model is kept should survive the recursive flatten"
    );
}

#[test]
fn flatten_without_concat_accepts_child_names_that_do_not_collide() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let wrapper = figure(&mut database, "wrapper");
    let leaf = figure(&mut database, "leaf");
    database
        .create_instance(wrapper, leaf, "child", &[])
        .expect("the child instance should be created");
    database
        .create_instance(wrapper, leaf, "*", &[])
        .expect("the wildcard child instance should be created");
    database
        .create_instance(top, wrapper, "outer", &[])
        .expect("the wrapper instance should be created");

    database
        .flatten_instance(top, "outer", false)
        .expect("non-colliding child names should copy without concatenation");

    assert!(
        database
            .get_instance_by_name(top, "child")
            .expect("the top should remain valid")
            .is_some(),
        "a non-colliding child name should be copied unchanged"
    );
    assert!(
        database
            .get_instance_by_name(top, "*")
            .expect("the top should remain valid")
            .is_some(),
        "a wildcard child name should be copied without a collision check"
    );
}

#[test]
fn flatten_keeps_earlier_mappings_that_do_not_target_a_merged_signal() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let leaf = figure(&mut database, "leaf");
    let leaf_port = signal(&mut database, leaf, 1, "port", LogicalSignalType::External);
    database
        .create_connector(leaf, "p", Some(leaf_port), LogicalDirection::Input)
        .expect("the leaf connector should be created");
    let first_parent = signal(&mut database, top, 1, "first", LogicalSignalType::Internal);
    let second_parent = signal(&mut database, top, 2, "second", LogicalSignalType::Internal);
    let survivor = signal(
        &mut database,
        top,
        3,
        "survivor",
        LogicalSignalType::Internal,
    );
    let merged = signal(
        &mut database,
        model,
        1,
        "merged",
        LogicalSignalType::External,
    );
    let single = signal(
        &mut database,
        model,
        2,
        "single",
        LogicalSignalType::External,
    );
    database
        .create_connector(model, "x", Some(single), LogicalDirection::Input)
        .expect("the single connector should be created");
    database
        .create_connector(model, "y1", Some(merged), LogicalDirection::Input)
        .expect("the first merged connector should be created");
    database
        .create_connector(model, "y2", Some(merged), LogicalDirection::Input)
        .expect("the second merged connector should be created");
    database
        .create_instance(model, leaf, "child", &[single])
        .expect("the child instance should be created");
    // Terminals follow the model's connectors newest first (y2, y1, x), so this maps x to first_parent.
    database
        .create_instance(top, model, "u", &[survivor, second_parent, first_parent])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u", true)
        .expect("the model signals should flatten");

    let copied_child = database
        .get_instance_by_name(top, "u.child")
        .expect("the top should remain valid")
        .expect("the copied child should exist");
    assert_eq!(
        database
            .get_instance(copied_child)
            .expect("the copied child should resolve")
            .get_terminals()[0]
            .get_signal(),
        first_parent,
        "a mapping to a signal that no later merge removes should keep its target"
    );
}

#[test]
fn flatten_merges_model_connectors_that_share_one_parent_signal() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let parent = signal(&mut database, top, 1, "parent", LogicalSignalType::Internal);
    let model_signal = signal(&mut database, model, 1, "port", LogicalSignalType::External);
    database
        .create_connector(model, "a", Some(model_signal), LogicalDirection::Input)
        .expect("the first connector should be created");
    database
        .create_connector(model, "b", Some(model_signal), LogicalDirection::Input)
        .expect("the second connector should be created");
    database
        .create_instance(top, model, "u", &[parent, parent])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u", true)
        .expect("connectors sharing a parent signal should flatten");

    assert_eq!(
        database
            .get_figure(top)
            .expect("the top should remain valid")
            .get_signal_ids(),
        vec![parent],
        "a shared parent signal should be reused without creating a new signal"
    );
}

#[test]
fn flatten_merges_signals_while_an_internal_model_signal_is_pending() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let first_parent = signal(&mut database, top, 1, "first", LogicalSignalType::Internal);
    let survivor = signal(
        &mut database,
        top,
        2,
        "survivor",
        LogicalSignalType::Internal,
    );
    signal(&mut database, model, 1, "net", LogicalSignalType::Internal);
    let merged = signal(&mut database, model, 2, "port", LogicalSignalType::External);
    database
        .create_connector(model, "a", Some(merged), LogicalDirection::Input)
        .expect("the first connector should be created");
    database
        .create_connector(model, "b", Some(merged), LogicalDirection::Input)
        .expect("the second connector should be created");
    database
        .create_instance(top, model, "u", &[first_parent, survivor])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u", true)
        .expect("the merge should flatten while an internal signal is pending");

    assert_eq!(
        database
            .get_figure(top)
            .expect("the top should remain valid")
            .get_signal_ids()
            .len(),
        2,
        "the merged parent signal should be removed and the internal net should be added"
    );
}

#[test]
fn flatten_updates_parent_connectors_on_a_merged_signal_and_keeps_others() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let first_parent = signal(&mut database, top, 1, "first", LogicalSignalType::External);
    let survivor = signal(
        &mut database,
        top,
        2,
        "survivor",
        LogicalSignalType::External,
    );
    let model_signal = signal(&mut database, model, 1, "port", LogicalSignalType::External);
    database
        .create_connector(model, "a", Some(model_signal), LogicalDirection::Input)
        .expect("the first connector should be created");
    database
        .create_connector(model, "b", Some(model_signal), LogicalDirection::Input)
        .expect("the second connector should be created");
    database
        .create_connector(top, "pc", Some(first_parent), LogicalDirection::Input)
        .expect("the top connector should be created");
    database
        .create_connector(top, "pd", None, LogicalDirection::Input)
        .expect("the unconnected top connector should be created");
    // Terminals follow the model's connectors newest first (b, a), so this maps a to first_parent and b to survivor.
    database
        .create_instance(top, model, "u", &[survivor, first_parent])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u", true)
        .expect("the merge should flatten");

    let connector = database
        .get_connector_by_name(top, "pc")
        .expect("the top should remain valid")
        .expect("the top connector should exist");
    assert_eq!(
        database
            .get_connector(connector)
            .expect("the top connector should resolve")
            .get_signal(),
        Some(survivor),
        "a parent connector on a merged signal should move to the survivor"
    );
}

#[test]
fn flatten_repoints_name_to_the_remaining_instance_with_the_same_name() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let first = database
        .create_instance(top, model, "*", &[])
        .expect("the first wildcard instance should be created");
    database
        .create_instance(top, model, "*", &[])
        .expect("the second wildcard instance should be created");

    database
        .flatten_instance(top, "*", false)
        .expect("the newest wildcard instance should flatten");
    assert_eq!(
        database
            .get_instance_by_name(top, "*")
            .expect("the top should remain valid"),
        Some(first),
        "the remaining wildcard instance should own the name"
    );

    database
        .flatten_instance(top, "*", false)
        .expect("the last wildcard instance should flatten");
    assert_eq!(
        database
            .get_instance_by_name(top, "*")
            .expect("the top should remain valid"),
        None,
        "no wildcard instance should remain after both are flattened"
    );
}

#[test]
fn flatten_keeps_model_name_while_another_instance_uses_the_model() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    database
        .create_instance(top, model, "u1", &[])
        .expect("the first instance should be created");
    database
        .create_instance(top, model, "u2", &[])
        .expect("the second instance should be created");

    database
        .flatten_instance(top, "u1", true)
        .expect("the first instance should flatten");
    assert_eq!(
        database
            .get_figure(top)
            .expect("the top should remain valid")
            .get_model_names(),
        &[namealloc("model")],
        "the model should stay listed while the second instance still uses it"
    );

    database
        .flatten_instance(top, "u2", true)
        .expect("the second instance should flatten");
    assert!(
        database
            .get_figure(top)
            .expect("the top should remain valid")
            .get_model_names()
            .is_empty(),
        "the model should be dropped once no instance uses it"
    );
}

fn transistor_model_flatten_after_deleting(deleted_index: i64) -> Result<(), LogicalError> {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let grid = signal(&mut database, model, 1, "grid", LogicalSignalType::Internal);
    let source = signal(
        &mut database,
        model,
        2,
        "source",
        LogicalSignalType::Internal,
    );
    let drain = signal(
        &mut database,
        model,
        3,
        "drain",
        LogicalSignalType::Internal,
    );
    let bulk = signal(&mut database, model, 4, "bulk", LogicalSignalType::Internal);
    database
        .create_transistor(
            model,
            "m0",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid,
                source,
                drain,
                bulk: Some(bulk),
            },
        )
        .expect("the model transistor should be created");
    assert!(
        database
            .delete_signal(model, deleted_index)
            .expect("the signal deletion should run"),
        "the model signal should exist before it is deleted"
    );
    database
        .create_instance(top, model, "u", &[])
        .expect("the model instance should be created");
    database.flatten_instance(top, "u", true)
}

#[test]
fn flatten_copies_a_model_transistor_without_bulk() {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let grid = signal(&mut database, model, 1, "grid", LogicalSignalType::Internal);
    let source = signal(
        &mut database,
        model,
        2,
        "source",
        LogicalSignalType::Internal,
    );
    let drain = signal(
        &mut database,
        model,
        3,
        "drain",
        LogicalSignalType::Internal,
    );
    database
        .create_transistor(
            model,
            "m0",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid,
                source,
                drain,
                bulk: None,
            },
        )
        .expect("the model transistor should be created");
    database
        .create_instance(top, model, "u", &[])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u", true)
        .expect("a transistor without a bulk signal should flatten");
    assert_eq!(
        database
            .get_figure(top)
            .expect("the top should remain valid")
            .get_transistor_ids()
            .len(),
        1,
        "the model transistor should be copied into the top figure"
    );
}

#[test]
fn flatten_rejects_a_deleted_model_transistor_grid() {
    assert_eq!(
        transistor_model_flatten_after_deleting(1),
        Err(LogicalError::InvalidSignal),
        "a transistor grid referring to a deleted model signal should fail"
    );
}

#[test]
fn flatten_rejects_a_deleted_model_transistor_source() {
    assert_eq!(
        transistor_model_flatten_after_deleting(2),
        Err(LogicalError::InvalidSignal),
        "a transistor source referring to a deleted model signal should fail"
    );
}

#[test]
fn flatten_rejects_a_deleted_model_transistor_drain() {
    assert_eq!(
        transistor_model_flatten_after_deleting(3),
        Err(LogicalError::InvalidSignal),
        "a transistor drain referring to a deleted model signal should fail"
    );
}

#[test]
fn flatten_rejects_a_deleted_model_transistor_bulk() {
    assert_eq!(
        transistor_model_flatten_after_deleting(4),
        Err(LogicalError::InvalidSignal),
        "a transistor bulk referring to a deleted model signal should fail"
    );
}

fn passive_model_flatten_after_deleting(deleted_index: i64) -> Result<(), LogicalError> {
    let mut database = LogicalDatabase::new();
    let top = figure(&mut database, "top");
    let model = figure(&mut database, "model");
    let first = signal(
        &mut database,
        model,
        1,
        "first",
        LogicalSignalType::Internal,
    );
    let second = signal(
        &mut database,
        model,
        2,
        "second",
        LogicalSignalType::Internal,
    );
    database
        .create_passive(
            model,
            "c0",
            LogicalPassiveParams {
                kind: LogicalPassiveKind::Capacitor,
                passive_type: LogicalPassiveType::Mim,
                value: 1.0,
                first,
                second,
            },
        )
        .expect("the model passive should be created");
    assert!(
        database
            .delete_signal(model, deleted_index)
            .expect("the signal deletion should run"),
        "the model signal should exist before it is deleted"
    );
    database
        .create_instance(top, model, "u", &[])
        .expect("the model instance should be created");
    database.flatten_instance(top, "u", true)
}

#[test]
fn flatten_rejects_a_deleted_model_passive_first_terminal() {
    assert_eq!(
        passive_model_flatten_after_deleting(1),
        Err(LogicalError::InvalidSignal),
        "a passive first terminal referring to a deleted model signal should fail"
    );
}

#[test]
fn flatten_rejects_a_deleted_model_passive_second_terminal() {
    assert_eq!(
        passive_model_flatten_after_deleting(2),
        Err(LogicalError::InvalidSignal),
        "a passive second terminal referring to a deleted model signal should fail"
    );
}
