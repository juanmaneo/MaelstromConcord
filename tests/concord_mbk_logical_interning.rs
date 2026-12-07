use std::sync::Arc;

use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalFigureId, LogicalPassiveKind, LogicalPassiveParams,
    LogicalPassiveType, LogicalSignalId, LogicalSignalType, LogicalTransistorGeometry,
    LogicalTransistorSignals, LogicalTransistorType,
};
use maelstrom_concord::concord::mbk::util::namealloc;

/// Two `&str` views share storage when they start at the same address with the same length.
fn same_allocation(left: &str, right: &str) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr()) && left.len() == right.len()
}

fn figure(database: &mut LogicalDatabase, name: &str) -> LogicalFigureId {
    database
        .create_figure(name)
        .expect("the fixture figure should be created")
}

fn external_signal(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    index: i64,
    alias: &str,
) -> LogicalSignalId {
    database
        .create_signal(figure, index, &[alias], LogicalSignalType::External)
        .expect("the fixture signal should be created")
}

fn leaf_with_power_connectors(database: &mut LogicalDatabase, name: &str) -> LogicalFigureId {
    let leaf = figure(database, name);
    let vdd = external_signal(database, leaf, 1, "VDD");
    let vss = external_signal(database, leaf, 2, "VSS");
    database
        .create_connector(leaf, "VDD", Some(vdd), LogicalDirection::InOut)
        .expect("the vdd connector should be created");
    database
        .create_connector(leaf, "VSS", Some(vss), LogicalDirection::InOut)
        .expect("the vss connector should be created");
    leaf
}

#[test]
fn instances_of_one_model_share_model_and_connector_names() {
    let mut database = LogicalDatabase::new();
    let leaf = leaf_with_power_connectors(&mut database, "Leaf");
    let top = figure(&mut database, "Top");
    let vdd = external_signal(&mut database, top, 1, "vdd");
    let vss = external_signal(&mut database, top, 2, "vss");

    let instances = (0..64)
        .map(|n| {
            database
                .create_instance(top, leaf, &format!("U{n}"), &[vdd, vss])
                .expect("the instance should be created")
        })
        .collect::<Vec<_>>();

    let model_name = database
        .get_figure(leaf)
        .expect("the leaf should exist")
        .get_name();
    let connector_names = database
        .get_figure(leaf)
        .expect("the leaf should exist")
        .get_connector_ids()
        .into_iter()
        .map(|id| {
            database
                .get_connector(id)
                .expect("the connector should exist")
                .get_name()
        })
        .collect::<Vec<_>>();
    assert_eq!(connector_names.len(), 2, "the leaf declares two connectors");

    for id in instances {
        let instance = database
            .get_instance(id)
            .expect("the instance should exist");
        assert!(
            same_allocation(instance.get_model_name(), model_name),
            "an instance should reuse its model's name allocation"
        );
        assert_eq!(instance.get_terminals().len(), connector_names.len());
        for (terminal, connector_name) in instance.get_terminals().iter().zip(&connector_names) {
            assert!(
                same_allocation(terminal.get_connector_name(), connector_name),
                "an instance terminal should reuse the model connector's name allocation"
            );
        }
    }

    let listed = database
        .get_figure(top)
        .expect("the top should exist")
        .get_model_names();
    assert_eq!(listed.len(), 1, "the model is listed once");
    assert!(
        Arc::ptr_eq(&listed[0], &namealloc("leaf")),
        "the model list should hold the process-wide allocation"
    );
    assert!(
        Arc::strong_count(&listed[0]) >= 64,
        "every instance should hold the shared model name instead of a copy"
    );
}

#[test]
fn identical_names_in_different_figures_share_one_allocation() {
    let mut database = LogicalDatabase::new();
    let first = leaf_with_power_connectors(&mut database, "first");
    let second = leaf_with_power_connectors(&mut database, "second");

    let first_id = database
        .get_connector_by_name(first, "vdd")
        .expect("the first figure should be valid")
        .expect("the first connector should exist");
    let second_id = database
        .get_connector_by_name(second, "VDD")
        .expect("the second figure should be valid")
        .expect("the second connector should exist");
    let first_name = database
        .get_connector(first_id)
        .expect("the first connector should be readable")
        .get_name();
    let second_name = database
        .get_connector(second_id)
        .expect("the second connector should be readable")
        .get_name();
    assert!(
        same_allocation(first_name, second_name),
        "the same connector name in two figures should share one allocation"
    );
    assert!(
        same_allocation(first_name, &namealloc("VdD")),
        "the connector should use the process-wide lowercase allocation"
    );

    for (parent_name, other) in [("parent_a", first), ("parent_b", second)] {
        let parent = figure(&mut database, parent_name);
        let vdd = external_signal(&mut database, parent, 1, "vdd");
        let vss = external_signal(&mut database, parent, 2, "vss");
        database
            .create_instance(parent, other, "U1", &[vdd, vss])
            .expect("the instance should be created");
    }
    let instance_names = ["parent_a", "parent_b"].map(|parent_name| {
        let parent = database
            .get_figure_by_name(parent_name)
            .expect("the parent should exist");
        let id = database
            .get_instance_by_name(parent, "u1")
            .expect("the parent should be valid")
            .expect("the instance should exist");
        database
            .get_instance(id)
            .expect("the instance should be readable")
            .get_name()
    });
    assert!(
        same_allocation(instance_names[0], instance_names[1]),
        "the same instance name in two figures should share one allocation"
    );
}

#[test]
fn transistor_and_passive_names_share_the_process_wide_allocation() {
    let mut database = LogicalDatabase::new();
    let mut names = Vec::new();
    for figure_name in ["one", "two"] {
        let owner = figure(&mut database, figure_name);
        let signals = LogicalTransistorSignals {
            grid: external_signal(&mut database, owner, 1, "g"),
            source: external_signal(&mut database, owner, 2, "s"),
            drain: external_signal(&mut database, owner, 3, "d"),
            bulk: None,
        };
        let transistor = database
            .create_transistor(
                owner,
                "M1",
                LogicalTransistorType::N,
                LogicalTransistorGeometry::default(),
                signals,
            )
            .expect("the transistor should be created");
        let passive = database
            .create_passive(
                owner,
                "C1",
                LogicalPassiveParams {
                    kind: LogicalPassiveKind::Capacitor,
                    passive_type: LogicalPassiveType::Mim,
                    value: 1.0,
                    first: signals.grid,
                    second: signals.source,
                },
            )
            .expect("the passive should be created");
        names.push((transistor, passive));
    }
    let transistor_names = names.iter().map(|(transistor, _)| {
        database
            .get_transistor(*transistor)
            .expect("the transistor should be readable")
            .get_name()
    });
    let transistor_names = transistor_names.collect::<Vec<_>>();
    assert!(
        same_allocation(transistor_names[0], transistor_names[1]),
        "transistor names should share one allocation across figures"
    );
    assert!(same_allocation(transistor_names[0], &namealloc("m1")));
    let passive_names = names
        .iter()
        .map(|(_, passive)| {
            database
                .get_passive(*passive)
                .expect("the passive should be readable")
                .get_name()
        })
        .collect::<Vec<_>>();
    assert!(
        same_allocation(passive_names[0], passive_names[1]),
        "passive names should share one allocation across figures"
    );
    assert!(same_allocation(passive_names[0], &namealloc("c1")));
}

#[test]
fn flattening_without_concatenation_reuses_copied_instance_names() {
    let mut database = LogicalDatabase::new();
    let leaf = figure(&mut database, "leaf");
    let middle = figure(&mut database, "middle");
    let top = figure(&mut database, "top");
    database
        .create_instance(middle, leaf, "inner", &[])
        .expect("the inner instance should be created");
    database
        .create_instance(top, middle, "u1", &[])
        .expect("the middle instance should be created");

    database
        .flatten_instance(top, "u1", false)
        .expect("the middle instance should flatten");

    let inner_in_middle = database
        .get_instance_by_name(middle, "inner")
        .expect("the middle figure should be valid")
        .expect("the model instance should remain");
    let inner_in_top = database
        .get_instance_by_name(top, "inner")
        .expect("the top figure should be valid")
        .expect("the copied instance should exist");
    let model_side = database
        .get_instance(inner_in_middle)
        .expect("the model instance should be readable")
        .get_name();
    let top_side = database
        .get_instance(inner_in_top)
        .expect("the copied instance should be readable")
        .get_name();
    assert!(
        same_allocation(model_side, top_side),
        "a copied instance should keep the model instance's name allocation"
    );
}
