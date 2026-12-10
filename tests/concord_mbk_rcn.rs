use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId, LogicalRcWireFlags,
    LogicalRcWireLayer, LogicalRcWireParams, LogicalSignalId, LogicalSignalType,
};

fn signal(
    database: &mut LogicalDatabase,
    figure: LogicalFigureId,
    index: i64,
    name: &str,
) -> LogicalSignalId {
    database
        .create_signal(figure, index, &[name], LogicalSignalType::Internal)
        .expect("the signal should be created")
}

fn wire_params(
    layer: LogicalRcWireLayer,
    flags: LogicalRcWireFlags,
    resistance: f32,
    capacitance: f32,
    node1: i64,
    node2: i64,
) -> LogicalRcWireParams {
    LogicalRcWireParams {
        layer,
        flags,
        resistance,
        capacitance,
        x: 10,
        y: -20,
        dx: 30,
        dy: 40,
        node1,
        node2,
    }
}

#[test]
fn network_node_and_complete_wire_accessors_follow_rcn_fields() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the signal's network should be created");

    assert_eq!(database.get_rc_network_for_signal(net), Ok(Some(network)));
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        1
    );

    let first = database
        .create_rc_node(network)
        .expect("the first addlonode number should be allocated");
    assert_eq!(database.get_rc_node(first).unwrap().get_index(), 1);
    let connector = database
        .create_connector(figure, "port", Some(net), LogicalDirection::Input)
        .expect("the signal connector should be created");
    let second = database
        .create_rc_node_for_connector(network, connector)
        .expect("the connector-associated node should be allocated");
    assert_eq!(database.get_rc_node(second).unwrap().get_index(), 2);
    assert_eq!(
        database.get_rc_node(second).unwrap().get_connector(),
        Some(connector)
    );
    assert_eq!(database.get_rc_node_by_index(network, 2), Ok(Some(second)));
    assert_eq!(database.get_rc_node_by_index(network, 7), Ok(None));

    let wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::PASS,
                1.25,
                0.5,
                1,
                7,
            ),
        )
        .expect("addlowire accepts raw endpoint numbers without explicit node handles");
    let wire_record = database
        .get_rc_wire(wire)
        .expect("the wire handle should resolve");
    assert_eq!(wire_record.get_nodes(), [1, 7]);
    assert_eq!(wire_record.get_layer(), LogicalRcWireLayer::ALU1);
    assert_eq!(wire_record.get_flags(), LogicalRcWireFlags::PASS);
    assert_eq!(wire_record.get_resistance(), 1.25);
    assert_eq!(wire_record.get_capacitance(), 0.5);
    assert_eq!(
        (
            wire_record.get_x(),
            wire_record.get_y(),
            wire_record.get_dx(),
            wire_record.get_dy()
        ),
        (10, -20, 30, 40)
    );

    let network_record = database
        .get_rc_network(network)
        .expect("the network handle should resolve");
    assert_eq!(network_record.get_id(), network);
    assert_eq!(network_record.get_signal(), net);
    assert_eq!(network_record.get_node_ids(), vec![first, second]);
    assert_eq!(network_record.get_wire_ids(), vec![wire]);
    assert_eq!(network_record.get_node_count(), 8);
    assert_eq!(network_record.get_wire_count(), 1);
    assert_eq!(database.get_rc_node_by_index(network, 7), Ok(None));

    let third = database
        .create_rc_node(network)
        .expect("addlonode should continue from the wire endpoint high-water mark");
    assert_eq!(database.get_rc_node(third).unwrap().get_index(), 8);
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        9
    );

    assert_eq!(LogicalRcWireLayer::from_code(0xfe).code(), 0xfe);
    assert_eq!(LogicalRcWireFlags::from_bits(0x80).bits(), 0x80);

    database
        .free_rc_network(network)
        .expect("the network should be freed");
    assert_eq!(
        database.get_rc_network(network),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.get_rc_node(first),
        Err(LogicalError::InvalidRcNode)
    );
    assert_eq!(database.get_rc_wire(wire), Err(LogicalError::InvalidRcWire));
}

#[test]
fn wire_lookup_and_deletion_match_undirected_newest_first_rcn_behavior() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");

    let oldest = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::UNKNOWN,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                1,
                2,
            ),
        )
        .expect("the oldest wire should be created");
    let middle = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::POLY,
                LogicalRcWireFlags::from_bits(0),
                2.0,
                0.0,
                2,
                1,
            ),
        )
        .expect("a parallel wire with reversed endpoints should be created");
    let marked_deleted = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::RESI,
                LogicalRcWireFlags::DELETED,
                3.0,
                0.0,
                1,
                2,
            ),
        )
        .expect("a wire carrying RCN_FLAG_DEL should be retained");

    assert_eq!(
        database.get_rc_network(network).unwrap().get_wire_ids(),
        vec![marked_deleted, middle, oldest]
    );
    assert_eq!(
        database.find_rc_wire(network, 1, 2),
        Ok(Some(middle)),
        "getlowire skips deleted-marked wires and returns the newest live pair"
    );

    assert_eq!(database.delete_rc_wire(network, 2, 1), Ok(true));
    assert_eq!(
        database.get_rc_wire(marked_deleted),
        Err(LogicalError::InvalidRcWire),
        "dellowire removes the newest matching record even when it has RCN_FLAG_DEL"
    );
    assert_eq!(database.find_rc_wire(network, 1, 2), Ok(Some(middle)));

    assert_eq!(database.delete_rc_wire(network, 1, 2), Ok(true));
    assert_eq!(database.find_rc_wire(network, 2, 1), Ok(Some(oldest)));
    assert_eq!(database.delete_rc_wire(network, 1, 2), Ok(true));
    assert_eq!(database.find_rc_wire(network, 1, 2), Ok(None));
    assert_eq!(database.delete_rc_wire(network, 1, 2), Ok(false));
    assert_eq!(
        database.get_rc_network(network).unwrap().get_wire_count(),
        0
    );
}

#[test]
fn network_handles_are_scoped_and_wire_endpoints_are_raw_node_numbers() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net_a = signal(&mut database, figure, 1, "a");
    let net_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(net_a)
        .expect("the first network should be created");
    let network_b = database
        .create_rc_network(net_b)
        .expect("the second network should be created");
    assert_eq!(
        database.create_rc_network(net_a),
        Err(LogicalError::DuplicateRcNetwork)
    );

    let node_a = database
        .create_rc_node(network_a)
        .expect("the node should be allocated");
    let node_b = database
        .create_rc_node(network_b)
        .expect("the other node should be allocated");
    assert_eq!(database.get_rc_node(node_a).unwrap().get_index(), 1);
    assert_eq!(database.get_rc_node(node_b).unwrap().get_index(), 1);
    assert_eq!(
        database.get_rc_node_by_index(network_b, 1),
        Ok(Some(node_b))
    );

    let connector_b = database
        .create_connector(figure, "b-port", Some(net_b), LogicalDirection::Input)
        .expect("the second signal connector should be created");
    assert_eq!(
        database.create_rc_node_for_connector(network_a, connector_b),
        Err(LogicalError::InvalidConnector)
    );

    let wire = database
        .create_rc_wire(
            network_a,
            wire_params(
                LogicalRcWireLayer::CAPA,
                LogicalRcWireFlags::from_bits(0),
                -2.5,
                4.25,
                100,
                200,
            ),
        )
        .expect("the C API accepts endpoint numbers without addlonode records");
    assert_eq!(
        database.get_rc_network(network_a).unwrap().get_node_count(),
        201
    );
    assert_eq!(database.get_rc_node_by_index(network_a, 100), Ok(None));
    assert_eq!(database.get_rc_wire(wire).unwrap().get_resistance(), -2.5);

    let mut other_database = LogicalDatabase::new();
    let other_figure = other_database
        .create_figure("other")
        .expect("the foreign figure should be created");
    let foreign_signal = signal(&mut other_database, other_figure, 1, "foreign");
    let foreign_network = other_database
        .create_rc_network(foreign_signal)
        .expect("the foreign network should be created");
    assert_eq!(
        database.create_rc_network(foreign_signal),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(
        database.get_rc_network(foreign_network),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.create_rc_node(foreign_network),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        other_database.get_rc_node(node_a),
        Err(LogicalError::InvalidRcNode)
    );
    assert_eq!(
        other_database.get_rc_wire(wire),
        Err(LogicalError::InvalidRcWire)
    );
    assert_eq!(
        database.get_rc_network_for_signal(foreign_signal),
        Err(LogicalError::InvalidSignal)
    );
}

#[test]
fn node_number_overflow_is_rejected_without_partial_wire_mutation() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");

    database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::UNKNOWN,
                LogicalRcWireFlags::from_bits(0),
                0.0,
                0.0,
                i64::MAX - 1,
                0,
            ),
        )
        .expect("the largest representable NBNODE high-water mark should be retained");
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        i64::MAX
    );
    assert_eq!(
        database.create_rc_node(network),
        Err(LogicalError::RcNodeIndexOverflow)
    );
    let wire_count = database.get_rc_network(network).unwrap().get_wire_count();
    assert_eq!(
        database.create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::UNKNOWN,
                LogicalRcWireFlags::from_bits(0),
                0.0,
                0.0,
                i64::MAX,
                0,
            ),
        ),
        Err(LogicalError::RcNodeIndexOverflow)
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_wire_count(),
        wire_count
    );
}

#[test]
fn freed_and_signal_deleted_networks_invalidate_handles() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let old_network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let old_node = database
        .create_rc_node(old_network)
        .expect("the node should be created");
    let old_wire = database
        .create_rc_wire(
            old_network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                3.0,
                0.0,
                1,
                2,
            ),
        )
        .expect("the wire should be created");

    database
        .free_rc_network(old_network)
        .expect("the network should be freed");
    assert_eq!(
        database.free_rc_network(old_network),
        Err(LogicalError::InvalidRcNetwork)
    );
    let replacement = database
        .create_rc_network(net)
        .expect("a replacement network should be created");
    assert_ne!(old_network, replacement);
    assert_eq!(
        database.free_rc_network(old_network),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.get_rc_network(old_network),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.get_rc_node(old_node),
        Err(LogicalError::InvalidRcNode)
    );
    assert_eq!(
        database.get_rc_wire(old_wire),
        Err(LogicalError::InvalidRcWire)
    );

    let first = database
        .create_rc_node(replacement)
        .expect("the replacement node should be allocated");
    let first_index = database
        .get_rc_node(first)
        .expect("the node handle should resolve")
        .get_index();
    let wire = database
        .create_rc_wire(
            replacement,
            wire_params(
                LogicalRcWireLayer::ALU2,
                LogicalRcWireFlags::from_bits(0),
                4.0,
                0.0,
                first_index,
                3,
            ),
        )
        .expect("the replacement wire should be created");
    assert_eq!(database.delete_signal(figure, 1), Ok(true));
    assert_eq!(
        database.get_rc_network_for_signal(net),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(
        database.get_rc_network(replacement),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.get_rc_node(first),
        Err(LogicalError::InvalidRcNode)
    );
    assert_eq!(database.get_rc_wire(wire), Err(LogicalError::InvalidRcWire));
    database
        .free_rc_network(replacement)
        .expect("the stale ID can release its figure-owned sidecar");
}

#[test]
fn rcn_errors_have_descriptive_messages() {
    assert_eq!(
        LogicalError::DuplicateRcNetwork.to_string(),
        "logical signal already has an RCN network"
    );
    assert_eq!(
        LogicalError::InvalidRcNetwork.to_string(),
        "logical RCN network handle is foreign or stale"
    );
    assert_eq!(
        LogicalError::RcNodeIndexOverflow.to_string(),
        "logical RCN node index space is exhausted"
    );
    assert_eq!(
        LogicalError::InvalidRcNode.to_string(),
        "logical RCN node handle is foreign or stale"
    );
    assert_eq!(
        LogicalError::InvalidRcWire.to_string(),
        "logical RCN wire handle is foreign or stale"
    );
}

#[test]
fn network_capacitance_and_wire_mutators_match_rcn_float_operations() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");

    assert_eq!(database.get_rc_network_capacitance(network), Ok(0.0));
    assert_eq!(database.set_rc_network_capacitance(network, 3.75), Ok(3.75));
    assert_eq!(database.get_rc_network_capacitance(network), Ok(3.75));
    assert_eq!(
        database.get_rc_network(network).unwrap().get_capacitance(),
        3.75
    );

    let wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                12.0,
                1.25,
                1,
                2,
            ),
        )
        .expect("the wire should be created");
    database
        .add_rc_wire_capacitance(wire, 0.25)
        .expect("the wire handle should resolve");
    assert_eq!(database.get_rc_wire(wire).unwrap().get_capacitance(), 1.5);
    database
        .set_rc_wire_capacitance(wire, 2.75)
        .expect("the wire handle should resolve");
    assert_eq!(database.get_rc_wire(wire).unwrap().get_capacitance(), 2.75);

    database
        .add_rc_wire_resistance(wire, 3.0)
        .expect("the wire handle should resolve");
    assert_eq!(database.get_rc_wire(wire).unwrap().get_resistance(), 15.0);
    database
        .set_rc_wire_resistance(wire, 6.0)
        .expect("the wire handle should resolve");
    database
        .add_parallel_rc_wire_resistance(wire, 3.0)
        .expect("the wire handle should resolve");
    assert_eq!(database.get_rc_wire(wire).unwrap().get_resistance(), 2.0);

    let zero_wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::RESI,
                LogicalRcWireFlags::from_bits(0),
                -0.0,
                0.0,
                3,
                4,
            ),
        )
        .expect("the zero-resistance wire should be created");
    database
        .add_parallel_rc_wire_resistance(zero_wire, 5.0)
        .expect("the zero-resistance wire handle should resolve");
    assert_eq!(
        database
            .get_rc_wire(zero_wire)
            .unwrap()
            .get_resistance()
            .to_bits(),
        0.0_f32.to_bits(),
        "a zero current resistance stores positive 0.0"
    );
    database
        .set_rc_wire_resistance(zero_wire, 8.0)
        .expect("the zero-resistance wire handle should resolve");
    database
        .add_parallel_rc_wire_resistance(zero_wire, -0.0)
        .expect("the zero added resistance should be accepted");
    assert_eq!(
        database
            .get_rc_wire(zero_wire)
            .unwrap()
            .get_resistance()
            .to_bits(),
        0.0_f32.to_bits(),
        "a zero added resistance stores positive 0.0"
    );
}

#[test]
fn network_capacitance_and_wire_mutators_reject_missing_and_stale_handles() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let networkless = signal(&mut database, figure, 2, "networkless");
    assert_eq!(database.get_rc_network_for_signal(networkless), Ok(None));

    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                2.0,
                1,
                2,
            ),
        )
        .expect("the wire should be created");
    assert_eq!(database.delete_rc_wire(network, 1, 2), Ok(true));

    assert_eq!(
        database.add_rc_wire_capacitance(wire, 1.0),
        Err(LogicalError::InvalidRcWire)
    );
    assert_eq!(
        database.set_rc_wire_capacitance(wire, 1.0),
        Err(LogicalError::InvalidRcWire)
    );
    assert_eq!(
        database.add_rc_wire_resistance(wire, 1.0),
        Err(LogicalError::InvalidRcWire)
    );
    assert_eq!(
        database.set_rc_wire_resistance(wire, 1.0),
        Err(LogicalError::InvalidRcWire)
    );
    assert_eq!(
        database.add_parallel_rc_wire_resistance(wire, 1.0),
        Err(LogicalError::InvalidRcWire)
    );

    database
        .free_rc_network(network)
        .expect("the network should be freed");
    assert_eq!(
        database.get_rc_network_capacitance(network),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.set_rc_network_capacitance(network, 1.0),
        Err(LogicalError::InvalidRcNetwork)
    );

    let mut foreign_database = LogicalDatabase::new();
    let foreign_figure = foreign_database
        .create_figure("foreign")
        .expect("the foreign figure should be created");
    let foreign_signal = signal(&mut foreign_database, foreign_figure, 1, "foreign");
    let foreign_network = foreign_database
        .create_rc_network(foreign_signal)
        .expect("the foreign network should be created");
    let foreign_wire = foreign_database
        .create_rc_wire(
            foreign_network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                2.0,
                1,
                2,
            ),
        )
        .expect("the foreign wire should be created");
    assert_eq!(
        database.set_rc_network_capacitance(foreign_network, 1.0),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.set_rc_wire_capacitance(foreign_wire, 1.0),
        Err(LogicalError::InvalidRcWire)
    );
}
