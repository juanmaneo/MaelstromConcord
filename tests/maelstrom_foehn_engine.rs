use maelstrom_concord::maelstrom::database::{
    CellId, DataBase, DatabaseError, InstanceId, NetDirection, NetId,
};
use maelstrom_concord::maelstrom::foehn::engine::{DagObject, FoehnEngine, FoehnError};

#[test]
fn engine_starts_without_dags_and_lookup_misses_are_none() {
    let engine = FoehnEngine::new();
    assert_eq!(engine.dag_count(), 0);
    assert!(engine.get_dag("missing").is_none());
}

#[test]
fn creates_and_finds_labeled_dags() {
    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("forward");
    assert_eq!(dag.label(), "forward");
    assert_eq!(engine.dag_count(), 1);
    assert_eq!(
        engine.get_dag("forward").map(|dag| dag.label()),
        Some("forward")
    );
    assert!(engine.get_dag("backward").is_none());
}

#[test]
fn duplicate_and_empty_labels_are_allowed_and_lookup_returns_first_match() {
    let mut engine = FoehnEngine::new();
    let first = engine.new_dag("shared").clone();
    let second = engine.new_dag("shared").clone();
    engine.new_dag("");

    assert_eq!(first.label(), "shared");
    assert_eq!(second.label(), "shared");
    assert_eq!(engine.dag_count(), 3);
    assert_eq!(
        engine.get_dag("shared").map(|dag| dag.label()),
        Some(first.label())
    );
    assert_eq!(engine.get_dag("").map(|dag| dag.label()), Some(""));
}

#[test]
fn clear_removes_all_dags_and_engine_can_be_reused() {
    let mut engine = FoehnEngine::new();
    engine.new_dag("one");
    engine.new_dag("two");

    engine.clear();

    assert_eq!(engine.dag_count(), 0);
    assert!(engine.get_dag("one").is_none());
    assert!(engine.get_dag("two").is_none());
    assert_eq!(engine.new_dag("after-clear").label(), "after-clear");
}

struct PropagationWorld {
    database: DataBase,
    cell: CellId,
    input: NetId,
    middle: NetId,
    output: NetId,
    first: InstanceId,
    second: InstanceId,
    second_unconnected_input_port: NetId,
}

fn make_master(
    database: &mut DataBase,
    library: maelstrom_concord::maelstrom::database::LibraryId,
    name: &str,
) -> (CellId, NetId, NetId, NetId) {
    let cell = database.create_cell(library, name).unwrap();
    let input = database.create_net(cell, "in").unwrap();
    database.set_net_external(input, true).unwrap();
    database
        .set_net_direction(input, NetDirection::In.code())
        .unwrap();
    let unused_input = database.create_net(cell, "unused_in").unwrap();
    database.set_net_external(unused_input, true).unwrap();
    database
        .set_net_direction(unused_input, NetDirection::In.code())
        .unwrap();
    let output = database.create_net(cell, "out").unwrap();
    database.set_net_external(output, true).unwrap();
    database
        .set_net_direction(output, NetDirection::Out.code())
        .unwrap();
    (cell, input, unused_input, output)
}

fn propagation_world() -> PropagationWorld {
    let mut database = DataBase::create();
    let library = database.create_library(None, "root").unwrap();
    let cell = database.create_cell(library, "top").unwrap();
    let input = database.create_net(cell, "input").unwrap();
    let middle = database.create_net(cell, "middle").unwrap();
    let output = database.create_net(cell, "output").unwrap();
    let (first_master, first_in, _, first_out) = make_master(&mut database, library, "comb_a");
    let (second_master, second_in, second_unused_in, second_out) =
        make_master(&mut database, library, "comb_b");
    let first = database.create_instance(cell, "u1", first_master).unwrap();
    let second = database.create_instance(cell, "u2", second_master).unwrap();
    for (instance, master_net, net) in [
        (first, first_in, input),
        (first, first_out, middle),
        (second, second_in, middle),
        (second, second_out, output),
    ] {
        let plug = database
            .get_instance_plug(instance, master_net)
            .unwrap()
            .unwrap();
        database.set_plug_net(plug, Some(net)).unwrap();
    }
    PropagationWorld {
        database,
        cell,
        input,
        middle,
        output,
        first,
        second,
        second_unconnected_input_port: second_unused_in,
    }
}

#[test]
fn configuration_defaults_and_retains_pattern_text_when_compilation_fails() {
    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("configured");

    assert_eq!(dag.dff_re(), "^sff.*");
    assert_eq!(dag.ignored_net_re(), "^ck.*");
    assert_eq!(dag.ignored_master_net_re(), "^$");

    dag.set_dff_re("^seq.*").unwrap();
    assert_eq!(dag.dff_re(), "^seq.*");
    assert!(matches!(
        dag.set_dff_re("["),
        Err(FoehnError::InvalidRegex { .. })
    ));
    assert_eq!(dag.dff_re(), "[");
}

#[test]
fn propagates_in_order_with_depths_and_net_drivers() {
    let world = propagation_world();
    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("forward");
    dag.add_d_start(DagObject::Net(world.input));

    assert_eq!(
        dag.dpropagate(&world.database).unwrap(),
        &[
            DagObject::Net(world.input),
            DagObject::Instance(world.first),
            DagObject::Net(world.middle),
            DagObject::Instance(world.second),
            DagObject::Net(world.output),
        ]
    );
    assert_eq!(dag.depth(DagObject::Net(world.input)), Some(0));
    assert_eq!(dag.depth(DagObject::Instance(world.first)), Some(1));
    assert_eq!(dag.depth(DagObject::Net(world.middle)), Some(1));
    assert_eq!(dag.depth(DagObject::Instance(world.second)), Some(2));
    assert_eq!(dag.depth(DagObject::Net(world.output)), Some(2));
    assert_eq!(dag.driver(world.middle), Some(world.first));
    assert_eq!(dag.driver(world.output), Some(world.second));
}

#[test]
fn duplicate_net_starts_are_preserved_and_pending_starts_are_consumed() {
    let world = propagation_world();
    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("instance-start");
    dag.add_d_start(DagObject::Net(world.input));
    dag.add_d_start(DagObject::Net(world.input));
    let order_from_net = dag.dpropagate(&world.database).unwrap().to_vec();
    assert_eq!(order_from_net[0], DagObject::Net(world.input));
    assert_eq!(order_from_net[1], DagObject::Net(world.input));
    assert_eq!(dag.dpropagate(&world.database).unwrap(), order_from_net);

    dag.clear_d_starts();
    dag.add_d_start(DagObject::Instance(world.first));
    dag.add_d_start(DagObject::Instance(world.first));
    let order_from_instance = dag.dpropagate(&world.database).unwrap();
    assert_eq!(order_from_instance[0], DagObject::Instance(world.first));
    assert!(order_from_instance.contains(&DagObject::Net(world.middle)));
    assert_eq!(
        order_from_instance
            .iter()
            .filter(|&&object| object == DagObject::Instance(world.first))
            .count(),
        2
    );
    assert_eq!(dag.depth(DagObject::Instance(world.first)), Some(0));
}

#[test]
fn net_traversal_uses_the_net_plug_order() {
    let mut database = DataBase::create();
    let library = database.create_library(None, "root").unwrap();
    let cell = database.create_cell(library, "top").unwrap();
    let source = database.create_net(cell, "source").unwrap();
    let first_output = database.create_net(cell, "first_output").unwrap();
    let second_output = database.create_net(cell, "second_output").unwrap();
    let (first_master, first_in, _, first_out) = make_master(&mut database, library, "first");
    let (second_master, second_in, _, second_out) = make_master(&mut database, library, "second");
    let first = database.create_instance(cell, "u1", first_master).unwrap();
    let second = database.create_instance(cell, "u2", second_master).unwrap();

    for (instance, master_net, net) in [
        (second, second_in, source),
        (second, second_out, second_output),
        (first, first_in, source),
        (first, first_out, first_output),
    ] {
        let plug = database
            .get_instance_plug(instance, master_net)
            .unwrap()
            .unwrap();
        database.set_plug_net(plug, Some(net)).unwrap();
    }

    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("plug-order");
    dag.add_d_start(DagObject::Net(source));
    let order = dag.dpropagate(&database).unwrap();
    let second_position = order
        .iter()
        .position(|&object| object == DagObject::Instance(second))
        .unwrap();
    let first_position = order
        .iter()
        .position(|&object| object == DagObject::Instance(first))
        .unwrap();
    assert!(second_position < first_position);
}

#[test]
fn the_last_output_plug_is_the_instances_propagated_output() {
    let mut database = DataBase::create();
    let library = database.create_library(None, "root").unwrap();
    let cell = database.create_cell(library, "top").unwrap();
    let source = database.create_net(cell, "source").unwrap();
    let first_output = database.create_net(cell, "first_output").unwrap();
    let last_output = database.create_net(cell, "last_output").unwrap();
    let master = database.create_cell(library, "multi_output").unwrap();
    let input_port = database.create_net(master, "in").unwrap();
    database.set_net_external(input_port, true).unwrap();
    database
        .set_net_direction(input_port, NetDirection::In.code())
        .unwrap();
    let output_a = database.create_net(master, "out_a").unwrap();
    database.set_net_external(output_a, true).unwrap();
    database
        .set_net_direction(output_a, NetDirection::Out.code())
        .unwrap();
    let output_b = database.create_net(master, "out_b").unwrap();
    database.set_net_external(output_b, true).unwrap();
    database
        .set_net_direction(output_b, NetDirection::Out.code())
        .unwrap();
    let instance = database.create_instance(cell, "u_multi", master).unwrap();

    let mut output_connections = Vec::new();
    for plug in database.get_instance_plugs(instance).unwrap() {
        let master_net = database.get_plug_master_net(plug).unwrap();
        let connected_net = if master_net == input_port {
            source
        } else if master_net == output_a {
            first_output
        } else {
            last_output
        };
        database.set_plug_net(plug, Some(connected_net)).unwrap();
        if master_net != input_port {
            output_connections.push(connected_net);
        }
    }
    let expected_output = *output_connections.last().unwrap();
    let discarded_output = output_connections[0];

    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("multi-output");
    dag.add_d_start(DagObject::Net(source));
    let order = dag.dpropagate(&database).unwrap();
    assert!(order.contains(&DagObject::Net(expected_output)));
    assert!(!order.contains(&DagObject::Net(discarded_output)));
    assert_eq!(dag.driver(expected_output), Some(instance));

    let final_output_plug = database
        .get_instance_plugs(instance)
        .unwrap()
        .into_iter()
        .rfind(|&plug| {
            let master_net = database.get_plug_master_net(plug).unwrap();
            master_net == output_a || master_net == output_b
        })
        .unwrap();
    database.set_plug_net(final_output_plug, None).unwrap();
    let dag_without_final_output = engine.new_dag("disconnected-final-output");
    dag_without_final_output.add_d_start(DagObject::Net(source));
    let order = dag_without_final_output.dpropagate(&database).unwrap();
    assert!(order.contains(&DagObject::Instance(instance)));
    assert!(!order.contains(&DagObject::Net(first_output)));
    assert_eq!(dag_without_final_output.driver(first_output), None);
}

#[test]
fn unconnected_inputs_are_ignored_and_reset_preserves_order() {
    let mut world = propagation_world();
    let second_plug = world
        .database
        .get_instance_plug(world.second, world.second_unconnected_input_port)
        .unwrap()
        .unwrap();
    assert_eq!(world.database.get_plug_net(second_plug).unwrap(), None);

    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("with-missing-input");
    dag.add_d_start(DagObject::Net(world.input));
    let order = dag.dpropagate(&world.database).unwrap().to_vec();
    assert!(order.contains(&DagObject::Instance(world.second)));

    world
        .database
        .set_plug_net(second_plug, Some(world.input))
        .unwrap();
    assert_eq!(dag.dpropagate(&world.database).unwrap(), order.as_slice());

    dag.reset_depths();
    assert_eq!(dag.get_d_order(), order.as_slice());
    assert_eq!(dag.depth(DagObject::Net(world.input)), None);
    assert_eq!(dag.driver(world.output), Some(world.second));

    dag.add_d_start(DagObject::Net(world.input));
    let extended_order = dag.dpropagate(&world.database).unwrap();
    assert_eq!(extended_order.last(), Some(&DagObject::Net(world.input)));
    assert_eq!(
        extended_order
            .iter()
            .filter(|&&object| object == DagObject::Instance(world.first))
            .count(),
        1
    );
}

#[test]
fn ignored_nets_master_ports_and_sequential_masters_are_propagation_boundaries() {
    let world = propagation_world();
    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("ignore-clock");
    dag.set_ignored_net_re("^input$").unwrap();
    dag.add_d_start(DagObject::Net(world.input));
    assert_eq!(
        dag.dpropagate(&world.database).unwrap(),
        &[DagObject::Net(world.input)]
    );

    dag.set_ignored_net_re("^middle$").unwrap();
    dag.clear_d_starts();
    dag.add_d_start(DagObject::Net(world.input));
    let order = dag.dpropagate(&world.database).unwrap();
    assert!(order.contains(&DagObject::Net(world.middle)));
    assert!(!order.contains(&DagObject::Instance(world.second)));

    dag.set_ignored_net_re("^ck.*").unwrap();
    dag.set_dff_re("^comb_a$").unwrap();
    dag.clear_d_starts();
    dag.add_d_start(DagObject::Net(world.input));
    let order = dag.dpropagate(&world.database).unwrap();
    assert!(!order.contains(&DagObject::Instance(world.first)));

    dag.set_dff_re("^sff.*").unwrap();
    dag.set_ignored_master_net_re("^in$").unwrap();
    dag.clear_d_starts();
    dag.add_d_start(DagObject::Net(world.input));
    let order = dag.dpropagate(&world.database).unwrap();
    assert!(order.contains(&DagObject::Instance(world.first)));
}

#[test]
fn propagation_rejects_mixed_cell_starts_and_stale_handles() {
    let mut world = propagation_world();
    let other_cell = world
        .database
        .create_cell(
            world.database.get_cell_library(world.cell).unwrap(),
            "other",
        )
        .unwrap();
    let other_net = world.database.create_net(other_cell, "other_net").unwrap();
    let mut engine = FoehnEngine::new();
    let dag = engine.new_dag("invalid-starts");
    dag.add_d_start(DagObject::Net(world.input));
    dag.add_d_start(DagObject::Net(other_net));
    assert_eq!(
        dag.dpropagate(&world.database),
        Err(FoehnError::DifferentCells)
    );

    dag.clear_d_starts();
    dag.add_d_start(DagObject::Net(world.output));
    world.database.destroy_net(world.output).unwrap();
    assert!(matches!(
        dag.dpropagate(&world.database),
        Err(FoehnError::Database(DatabaseError::InvalidNet))
    ));
}
