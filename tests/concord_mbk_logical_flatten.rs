use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId, LogicalInstanceId,
    LogicalObject, LogicalPassiveKind, LogicalPassiveParams, LogicalPassiveTerminal,
    LogicalPassiveType, LogicalSignalId, LogicalSignalType, LogicalTransistorGeometry,
    LogicalTransistorSignals, LogicalTransistorTerminal, LogicalTransistorType, LogicalUserValue,
};
use maelstrom_concord::concord::mbk::util::namealloc;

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
fn flatten_internal_signals_prefixes_names_and_allocates_after_existing_indexes() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let existing = signal(
        &mut database,
        top,
        7,
        "existing",
        LogicalSignalType::Internal,
    );
    let model_signal = signal(&mut database, model, 1, "net", LogicalSignalType::Internal);
    database
        .create_instance(top, model, "u1", &[])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "U1", true)
        .expect("the instance should flatten");

    let flattened_id = database
        .get_signal_by_index(top, 8)
        .expect("the top should remain valid")
        .expect("the new signal should use max index plus one");
    assert_eq!(
        database
            .get_signal(flattened_id)
            .expect("the signal should exist")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        &["u1.net".to_owned()],
        "concat should prefix internal aliases with the instance name"
    );
    assert_eq!(
        database
            .get_signal(existing)
            .expect("the existing signal should survive")
            .get_index(),
        7,
        "flattening should retain existing signals"
    );
    assert!(
        database.get_signal(model_signal).is_ok(),
        "flattening should not mutate the source model"
    );
}

#[test]
fn flatten_internal_signals_without_concat_preserves_names_and_starts_at_one() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    signal(
        &mut database,
        model,
        4,
        "plain",
        LogicalSignalType::Internal,
    );
    database
        .create_instance(top, model, "u1", &[])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u1", false)
        .expect("the instance should flatten");

    let result_id = database
        .get_signal_by_index(top, 1)
        .expect("the top should remain valid")
        .expect("the first new signal should use index one");
    assert_eq!(
        database
            .get_signal(result_id)
            .expect("the signal should exist")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        &["plain".to_owned()],
        "non-concatenating flatten should preserve the model alias"
    );
}

#[test]
fn flatten_external_signal_without_connectors_becomes_internal() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    signal(
        &mut database,
        model,
        1,
        "unused_port",
        LogicalSignalType::External,
    );
    database
        .create_instance(top, model, "u1", &[])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u1", true)
        .expect("the unconnected external signal should flatten");

    let flattened = database
        .get_signal_by_index(top, 1)
        .expect("the top should remain valid")
        .expect("the unconnected model signal should be copied");
    assert_eq!(
        database
            .get_signal(flattened)
            .expect("the flattened signal should exist")
            .get_type(),
        LogicalSignalType::Internal,
        "an external signal without connectors should become internal"
    );
}

#[test]
fn flatten_internal_signal_ignores_connector_mappings() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let parent_signal = signal(&mut database, top, 1, "parent", LogicalSignalType::Internal);
    let model_signal = signal(
        &mut database,
        model,
        1,
        "internal",
        LogicalSignalType::Internal,
    );
    let connector = database
        .create_connector(model, "port", Some(model_signal), LogicalDirection::Input)
        .expect("the model connector should be created");
    database
        .create_instance(top, model, "u1", &[parent_signal])
        .expect("the model instance should be created");
    database
        .rename_connector(connector, "renamed")
        .expect("the model connector should be renamed");

    database
        .flatten_instance(top, "u1", true)
        .expect("internal signals should not resolve connector mappings");

    let flattened = database
        .get_signal_by_index(top, 2)
        .expect("the top should remain valid")
        .expect("the internal model signal should be copied");
    assert_eq!(
        database
            .get_signal(flattened)
            .expect("the flattened signal should exist")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        &["u1.internal".to_owned()],
        "internal signal aliases should be copied independently of connectors"
    );
}

#[test]
fn flatten_external_signal_merges_aliases_and_rewrites_all_parent_references() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let first_parent = signal(&mut database, top, 1, "first", LogicalSignalType::External);
    let survivor = signal(
        &mut database,
        top,
        2,
        "survivor",
        LogicalSignalType::Internal,
    );
    let model_signal = signal(&mut database, model, 1, "bus", LogicalSignalType::External);
    database
        .add_signal_alias(model_signal, "bus_alias")
        .expect("the model signal alias should be created");
    database
        .create_connector(model, "a", Some(model_signal), LogicalDirection::Input)
        .expect("the first model connector should be created");
    database
        .create_connector(model, "b", Some(model_signal), LogicalDirection::Output)
        .expect("the second model connector should be created");
    let top_connector = database
        .create_connector(top, "port", Some(first_parent), LogicalDirection::Input)
        .expect("the top connector should be created");
    let transistor = database
        .create_transistor(
            top,
            "m0",
            LogicalTransistorType::N,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid: first_parent,
                source: survivor,
                drain: first_parent,
                bulk: Some(survivor),
            },
        )
        .expect("the parent transistor should be created");
    let passive = database
        .create_passive(
            top,
            "c0",
            LogicalPassiveParams {
                kind: LogicalPassiveKind::Capacitor,
                passive_type: LogicalPassiveType::Mim,
                value: 1.0,
                first: first_parent,
                second: survivor,
            },
        )
        .expect("the parent passive should be created");
    database
        .create_instance(top, model, "u1", &[survivor, first_parent])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u1", true)
        .expect("the external model signal should flatten");

    assert_eq!(
        database.get_signal(first_parent),
        Err(LogicalError::InvalidSignal),
        "the merged-away signal handle should be invalidated"
    );
    assert_eq!(
        database
            .get_signal(survivor)
            .expect("the survivor should remain")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        &[
            "u1.bus_alias".to_owned(),
            "u1.bus".to_owned(),
            "first".to_owned(),
            "survivor".to_owned()
        ],
        "aliases should follow child, merged signal, then survivor ordering"
    );
    assert_eq!(
        database
            .get_signal(survivor)
            .expect("the survivor should remain")
            .get_type(),
        LogicalSignalType::External,
        "an external member makes the merged signal external"
    );
    assert_eq!(
        database
            .get_connector(top_connector)
            .expect("the connector should survive")
            .get_signal(),
        Some(survivor),
        "figure connectors should follow the surviving signal"
    );
    let transistor_signals = database
        .get_transistor(transistor)
        .expect("the transistor should survive")
        .get_signals();
    assert_eq!(
        (transistor_signals.grid, transistor_signals.drain),
        (survivor, survivor),
        "transistor terminals should follow the surviving signal"
    );
    let passive_record = database
        .get_passive(passive)
        .expect("the passive should survive");
    assert_eq!(
        (
            passive_record.get_signal(LogicalPassiveTerminal::First),
            passive_record.get_signal(LogicalPassiveTerminal::Second)
        ),
        (survivor, survivor),
        "passive terminals should follow the surviving signal"
    );
}

#[test]
fn flatten_model_signals_mapped_to_one_parent_signal_merge_in_model_traversal_order() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let shared = signal(&mut database, top, 1, "shared", LogicalSignalType::External);
    let first_model_signal = signal(
        &mut database,
        model,
        1,
        "first",
        LogicalSignalType::External,
    );
    let second_model_signal = signal(
        &mut database,
        model,
        2,
        "second",
        LogicalSignalType::External,
    );
    database
        .create_connector(
            model,
            "a",
            Some(first_model_signal),
            LogicalDirection::Input,
        )
        .expect("the first model connector should be created");
    database
        .create_connector(
            model,
            "b",
            Some(second_model_signal),
            LogicalDirection::Input,
        )
        .expect("the second model connector should be created");
    database
        .create_instance(top, model, "u1", &[shared, shared])
        .expect("the model instance should be created");

    database
        .flatten_instance(top, "u1", false)
        .expect("the connected external signals should flatten");

    assert_eq!(
        database
            .get_signal(shared)
            .expect("the common signal should survive")
            .get_aliases()
            .iter()
            .map(|alias| alias.to_string())
            .collect::<Vec<_>>(),
        &["first".to_owned(), "second".to_owned(), "shared".to_owned()],
        "repeated parent mappings should merge aliases in newest-model-signal order"
    );
    assert_eq!(
        database
            .get_signal(shared)
            .expect("the common signal should survive")
            .get_type(),
        LogicalSignalType::External,
        "the shared signal should inherit the external classification"
    );
}

#[test]
fn flatten_updates_earlier_signal_mappings_when_a_later_merge_deletes_their_target() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let leaf = database
        .create_figure("leaf")
        .expect("the leaf should be created");
    let first_parent = signal(&mut database, top, 1, "first", LogicalSignalType::Internal);
    let survivor = signal(
        &mut database,
        top,
        2,
        "survivor",
        LogicalSignalType::Internal,
    );
    let model_first = signal(
        &mut database,
        model,
        1,
        "first_model",
        LogicalSignalType::External,
    );
    let model_second = signal(
        &mut database,
        model,
        2,
        "second_model",
        LogicalSignalType::External,
    );
    let leaf_port = signal(&mut database, leaf, 1, "port", LogicalSignalType::External);
    database
        .create_connector(leaf, "p", Some(leaf_port), LogicalDirection::Input)
        .expect("the leaf connector should be created");
    database
        .create_instance(model, leaf, "child", &[model_second])
        .expect("the model child should be created");
    database
        .create_connector(model, "a", Some(model_first), LogicalDirection::Input)
        .expect("the first external connector should be created");
    database
        .create_connector(model, "b", Some(model_first), LogicalDirection::Input)
        .expect("the second external connector should be created");
    database
        .create_connector(model, "c", Some(model_second), LogicalDirection::Input)
        .expect("the third external connector should be created");
    database
        .create_instance(top, model, "u1", &[first_parent, survivor, first_parent])
        .expect("the top-level model instance should be created");

    database
        .flatten_instance(top, "u1", true)
        .expect("the model signals should flatten");

    let copied_child = database
        .get_instance_by_name(top, "u1.child")
        .expect("the top should remain valid")
        .expect("the copied child should exist");
    assert_eq!(
        database
            .get_instance(copied_child)
            .expect("the copied child should resolve")
            .get_terminals()[0]
            .get_signal(),
        survivor,
        "an earlier model mapping should be updated when a later merge deletes its signal"
    );
}

#[test]
fn flatten_copies_child_instances_transistors_and_passives_with_remapped_signals() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let block = database
        .create_figure("block")
        .expect("the block should be created");
    let leaf = database
        .create_figure("leaf")
        .expect("the leaf should be created");
    let block_first = signal(
        &mut database,
        block,
        1,
        "first",
        LogicalSignalType::Internal,
    );
    let block_second = signal(
        &mut database,
        block,
        2,
        "second",
        LogicalSignalType::Internal,
    );
    let leaf_port = signal(&mut database, leaf, 1, "port", LogicalSignalType::External);
    database
        .create_connector(leaf, "p", Some(leaf_port), LogicalDirection::Input)
        .expect("the leaf connector should be created");
    database
        .create_instance(block, leaf, "child", &[block_second])
        .expect("the child instance should be created");
    let block_transistor = database
        .create_transistor(
            block,
            "m1",
            LogicalTransistorType::P,
            LogicalTransistorGeometry::default(),
            LogicalTransistorSignals {
                grid: block_first,
                source: block_first,
                drain: block_second,
                bulk: Some(block_second),
            },
        )
        .expect("the model transistor should be created");
    database
        .set_user_value(
            LogicalObject::Transistor(block_transistor),
            1,
            LogicalUserValue::Integer(11),
        )
        .expect("the model transistor user value should be set");
    let block_passive = database
        .create_passive(
            block,
            "c1",
            LogicalPassiveParams {
                kind: LogicalPassiveKind::Capacitor,
                passive_type: LogicalPassiveType::Mim,
                value: 2.0,
                first: block_first,
                second: block_second,
            },
        )
        .expect("the model passive should be created");
    database
        .set_user_value(
            LogicalObject::Passive(block_passive),
            2,
            LogicalUserValue::Integer(12),
        )
        .expect("the model passive user value should be set");
    database
        .create_instance(top, block, "u1", &[])
        .expect("the block instance should be created");

    database
        .flatten_instance(top, "u1", true)
        .expect("the block should flatten");

    let top_signal = database
        .get_signal_by_index(top, 1)
        .expect("the top should remain valid")
        .expect("the second model signal should be copied");
    let copied_child = database
        .get_instance_by_name(top, "u1.child")
        .expect("the top should remain valid")
        .expect("the child instance should be copied");
    let child_record = database
        .get_instance(copied_child)
        .expect("the copied child should resolve");
    assert_eq!(
        child_record.get_terminals()[0].get_signal(),
        top_signal,
        "copied child terminals should use flattened parent signals"
    );
    let copied_transistor = database
        .get_transistor_by_name(top, "u1.m1")
        .expect("the top should remain valid")
        .expect("the model transistor should be copied");
    let transistor_record = database
        .get_transistor(copied_transistor)
        .expect("the copied transistor should resolve");
    assert_eq!(
        transistor_record.get_name(),
        "u1.m1",
        "the transistor name should be concatenated"
    );
    assert_eq!(
        transistor_record.get_signal(LogicalTransistorTerminal::Drain),
        Some(top_signal),
        "copied transistor terminals should be remapped"
    );
    assert_eq!(
        database
            .get_user_value(LogicalObject::Transistor(copied_transistor), 1)
            .expect("the copied transistor value should be readable"),
        None,
        "copied user ptypes should be cleared like rduplofig"
    );
    let copied_passive = database
        .get_passive_by_name(top, LogicalPassiveKind::Capacitor, "u1.c1")
        .expect("the top should remain valid")
        .expect("the model passive should be copied");
    let passive_record = database
        .get_passive(copied_passive)
        .expect("the copied passive should resolve");
    assert_eq!(
        passive_record.get_value(),
        2.0,
        "the passive value should be retained"
    );
    assert_eq!(
        passive_record.get_signal(LogicalPassiveTerminal::Second),
        top_signal,
        "copied passive terminals should be remapped"
    );
    assert_eq!(
        database
            .get_user_value(LogicalObject::Passive(copied_passive), 2)
            .expect("the copied passive value should be readable"),
        None,
        "copied passive user ptypes should be cleared"
    );
    assert_eq!(
        database
            .get_figure(top)
            .expect("the top should exist")
            .get_model_names(),
        &[namealloc("leaf")],
        "the removed block model should be replaced by its copied child's model"
    );
}

#[test]
fn flatten_all_and_recursive_keep_models_rebuild_the_model_list() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let expandable = database
        .create_figure("expandable")
        .expect("the expandable model should be created");
    let retained = database
        .create_figure("retained")
        .expect("the retained model should be created");
    signal(
        &mut database,
        expandable,
        1,
        "inside",
        LogicalSignalType::Internal,
    );
    signal(
        &mut database,
        retained,
        1,
        "kept",
        LogicalSignalType::Internal,
    );
    database
        .create_instance(top, expandable, "u1", &[])
        .expect("the expandable instance should be created");
    database
        .create_instance(top, retained, "u2", &[])
        .expect("the retained instance should be created");

    database
        .flatten_figure_recursive(top, true, &["RETAINED"])
        .expect("the non-retained model should flatten");

    let top_record = database.get_figure(top).expect("the top should exist");
    assert_eq!(
        top_record.get_model_names(),
        &[namealloc("retained")],
        "recursive flatten should rebuild model names from retained instances"
    );
    assert_eq!(
        top_record.get_instance_ids().len(),
        1,
        "the kept instance should remain"
    );
    assert!(
        database
            .get_signal_by_index(top, 1)
            .expect("the top should remain valid")
            .is_some(),
        "flattened model signals should be present"
    );

    database
        .flatten_figure(top, true)
        .expect("flatten-all should remove the remaining instance");
    assert!(
        database
            .get_figure(top)
            .expect("the top should exist")
            .get_instance_ids()
            .is_empty()
    );
    assert!(
        database
            .get_figure(top)
            .expect("the top should exist")
            .get_model_names()
            .is_empty()
    );
}

#[test]
fn flatten_reports_missing_instance_and_stale_figure_errors() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    assert_eq!(
        database.flatten_instance(top, "missing", true),
        Err(LogicalError::InvalidInstance),
        "a missing instance should be rejected"
    );
    assert!(
        database.delete_figure("top"),
        "the figure should be deleted"
    );
    assert_eq!(
        database.flatten_instance(top, "missing", true),
        Err(LogicalError::InvalidFigure),
        "a stale figure should be rejected before instance lookup"
    );
}

#[test]
fn flatten_reports_deleted_model_handles() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_model_figure("temporary")
        .expect("the model should be created");
    database
        .create_instance(top, model, "u1", &[])
        .expect("the model instance should be created");
    database.free_model_figures();

    assert_eq!(
        database.flatten_instance(top, "u1", true),
        Err(LogicalError::InvalidFigure),
        "flatten should reject an instance whose model handle is stale"
    );
}

#[test]
fn flatten_reports_connector_name_mismatch() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let model_signal = signal(&mut database, model, 1, "port", LogicalSignalType::External);
    let connector = database
        .create_connector(model, "old", Some(model_signal), LogicalDirection::Input)
        .expect("the model connector should be created");
    let parent_signal = signal(&mut database, top, 1, "top", LogicalSignalType::Internal);
    database
        .create_instance(top, model, "u1", &[parent_signal])
        .expect("the model instance should be created");
    database
        .rename_connector(connector, "renamed")
        .expect("the model connector should be renamed");

    assert_eq!(
        database.flatten_instance(top, "u1", true),
        Err(LogicalError::ConnectorMismatch),
        "an external connector without a matching instance terminal should be rejected"
    );
}

#[test]
fn flatten_reports_recursive_instance_cycle() {
    let mut database = LogicalDatabase::new();
    let first = database
        .create_figure("first")
        .expect("the first figure should be created");
    let second = database
        .create_figure("second")
        .expect("the second figure should be created");
    database
        .create_instance(first, second, "to_second", &[])
        .expect("the first-to-second instance should be created");
    database
        .create_instance(second, first, "to_first", &[])
        .expect("the second-to-first instance should be created");

    assert_eq!(
        database.flatten_figure(first, true),
        Err(LogicalError::RecursiveInstance),
        "flattening an indirect cycle should stop when it reaches the containing figure"
    );
}

#[test]
fn flatten_without_concat_rejects_copied_instance_name_collisions() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let wrapper = database
        .create_figure("wrapper")
        .expect("the wrapper should be created");
    let leaf = database
        .create_figure("leaf")
        .expect("the leaf should be created");
    database
        .create_instance(wrapper, leaf, "child", &[])
        .expect("the child instance should be created");
    database
        .create_instance(top, leaf, "child", &[])
        .expect("the existing instance should be created");
    database
        .create_instance(top, wrapper, "wrapper_instance", &[])
        .expect("the wrapper instance should be created");

    assert_eq!(
        database.flatten_instance(top, "wrapper_instance", false),
        Err(LogicalError::DuplicateInstance),
        "a no-concat child name colliding with an existing instance should fail"
    );
}

#[test]
fn flatten_rejects_stale_signal_references_inside_the_model() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let wrapper = database
        .create_figure("wrapper")
        .expect("the wrapper should be created");
    let leaf = database
        .create_figure("leaf")
        .expect("the leaf should be created");
    let leaf_signal = signal(&mut database, leaf, 1, "port", LogicalSignalType::External);
    database
        .create_connector(leaf, "p", Some(leaf_signal), LogicalDirection::Input)
        .expect("the leaf connector should be created");
    let stale = signal(
        &mut database,
        wrapper,
        1,
        "stale",
        LogicalSignalType::Internal,
    );
    database
        .create_instance(wrapper, leaf, "child", &[stale])
        .expect("the child instance should be created");
    assert!(
        database
            .delete_signal(wrapper, 1)
            .expect("the signal deletion should run")
    );
    database
        .create_instance(top, wrapper, "outer", &[])
        .expect("the wrapper instance should be created");

    assert_eq!(
        database.flatten_instance(top, "outer", true),
        Err(LogicalError::InvalidSignal),
        "a copied child terminal referring to a deleted model signal should fail"
    );
}

#[test]
fn flatten_rejects_stale_parent_signal_mappings() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    let model_signal = signal(&mut database, model, 1, "port", LogicalSignalType::External);
    database
        .create_connector(model, "p", Some(model_signal), LogicalDirection::Input)
        .expect("the model connector should be created");
    let stale_parent = signal(&mut database, top, 1, "stale", LogicalSignalType::Internal);
    database
        .create_instance(top, model, "u1", &[stale_parent])
        .expect("the model instance should be created");
    assert!(
        database
            .delete_signal(top, 1)
            .expect("the signal deletion should run")
    );

    assert_eq!(
        database.flatten_instance(top, "u1", true),
        Err(LogicalError::InvalidSignal),
        "a stale instance terminal mapping should fail before flattening"
    );
}

#[test]
fn flatten_rejects_signal_index_overflow() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let model = database
        .create_figure("model")
        .expect("the model should be created");
    signal(
        &mut database,
        top,
        i64::MAX,
        "last",
        LogicalSignalType::Internal,
    );
    signal(&mut database, model, 1, "new", LogicalSignalType::Internal);
    database
        .create_instance(top, model, "u1", &[])
        .expect("the model instance should be created");

    assert_eq!(
        database.flatten_instance(top, "u1", true),
        Err(LogicalError::InvalidSignalIndex),
        "a new signal cannot be allocated above the maximum index"
    );
}

#[test]
fn flatten_figure_recursive_rejects_stale_figure_handles() {
    let mut database = LogicalDatabase::new();
    let gone = database
        .create_figure("gone")
        .expect("the figure should be created");
    assert!(
        database.delete_figure("gone"),
        "the figure should be deleted"
    );

    assert_eq!(
        database.flatten_figure_recursive(gone, true, &["keep"]),
        Err(LogicalError::InvalidFigure),
        "recursive flatten should reject a stale figure handle"
    );
}

#[test]
fn copied_instance_id_is_usable_after_flattening() {
    let mut database = LogicalDatabase::new();
    let top = database
        .create_figure("top")
        .expect("the top should be created");
    let wrapper = database
        .create_figure("wrapper")
        .expect("the wrapper should be created");
    let leaf = database
        .create_figure("leaf")
        .expect("the leaf should be created");
    database
        .create_instance(wrapper, leaf, "child", &[])
        .expect("the child instance should be created");
    database
        .create_instance(top, wrapper, "outer", &[])
        .expect("the outer instance should be created");

    database
        .flatten_instance(top, "outer", true)
        .expect("the wrapper should flatten");

    let copied_id: LogicalInstanceId = database
        .get_instance_by_name(top, "outer.child")
        .expect("the top should remain valid")
        .expect("the child should be copied");
    assert_eq!(
        database
            .get_instance(copied_id)
            .expect("the copied instance should resolve")
            .get_model_name(),
        "leaf",
        "the copied child should retain its model name"
    );
}
