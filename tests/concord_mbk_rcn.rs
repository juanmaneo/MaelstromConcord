use maelstrom_concord::concord::mbk::logical::{
    LogicalDatabase, LogicalDirection, LogicalError, LogicalFigureId, LogicalRcNodeFlags,
    LogicalRcWireFlags, LogicalRcWireLayer, LogicalRcWireParams, LogicalSignalId,
    LogicalSignalType,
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
    assert_eq!(
        database
            .get_connector(connector)
            .unwrap()
            .get_rc_node_indices(),
        &[2]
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
    let peer = signal(&mut database, figure, 2, "peer");
    let old_network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let peer_network = database
        .create_rc_network(peer)
        .expect("the peer network should be created");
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
    let coupling = database
        .create_rc_coupling(net, first_index, peer, 2, 0.5)
        .expect("the coupling to the peer signal should be created");
    assert_eq!(
        database
            .get_rc_network(peer_network)
            .unwrap()
            .get_coupling_ids(),
        &[coupling]
    );
    assert_eq!(
        database.recalculate_rc_network_capacitance(peer_network),
        Ok(0.5)
    );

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
    assert_eq!(
        database.get_rc_coupling(coupling),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.free_rc_network(replacement),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert!(
        database
            .get_rc_network(peer_network)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );
    assert_eq!(
        database.recalculate_rc_network_capacitance(peer_network),
        Ok(0.0)
    );
    assert_eq!(
        database.get_rc_network_for_signal(peer),
        Ok(Some(peer_network))
    );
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
        LogicalError::RcNodeTableAlreadyBuilt.to_string(),
        "logical RCN node table is already built"
    );
    assert_eq!(
        LogicalError::RcNodeTableNotBuilt.to_string(),
        "logical RCN node table is not built"
    );
    assert_eq!(
        LogicalError::RcNodeIndexOverflow.to_string(),
        "logical RCN node index space is exhausted"
    );
    assert_eq!(
        LogicalError::InvalidRcNodeIndex.to_string(),
        "logical RCN node index must be nonnegative"
    );
    assert_eq!(
        LogicalError::InvalidRcNode.to_string(),
        "logical RCN node handle is foreign or stale"
    );
    assert_eq!(
        LogicalError::InvalidRcNodeDegreeFlags {
            node_index: 7,
            flags: 0,
        }
        .to_string(),
        "logical RCN node has invalid degree-classification flags"
    );
    assert_eq!(
        LogicalError::InvalidRcWire.to_string(),
        "logical RCN wire handle is foreign or stale"
    );
    assert_eq!(
        LogicalError::RcWireNotInNodeTable { node_index: 7 }.to_string(),
        "logical RCN wire is absent from the node's built adjacency list"
    );
    assert_eq!(
        LogicalError::InvalidRcCoupling.to_string(),
        "logical RCN coupling handle is foreign or stale"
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

#[test]
fn coupling_lists_preserve_duplicates_order_wildcards_and_reversed_endpoints() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    let network_b = database
        .create_rc_network(signal_b)
        .expect("the second network should be created");

    let oldest = database
        .create_rc_coupling(signal_a, 1, signal_b, 2, 1.25)
        .expect("the oldest coupling should be created");
    let middle = database
        .create_rc_coupling(signal_b, 2, signal_a, 1, 2.5)
        .expect("a reversed duplicate coupling should be retained");
    let newest = database
        .create_rc_coupling(signal_a, 9, signal_b, 8, 3.75)
        .expect("the newest coupling should be created");

    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[newest, middle, oldest]
    );
    assert_eq!(
        database
            .get_rc_network(network_b)
            .unwrap()
            .get_coupling_ids(),
        &[newest, middle, oldest]
    );
    assert_eq!(
        database.get_rc_network(network_a).unwrap().get_node_count(),
        10
    );
    assert_eq!(
        database.get_rc_network(network_b).unwrap().get_node_count(),
        9
    );

    let record = database
        .get_rc_coupling(middle)
        .expect("the coupling handle should resolve");
    assert_eq!(record.get_id(), middle);
    assert_eq!(record.get_signals(), [signal_b, signal_a]);
    assert_eq!(record.get_nodes(), [2, 1]);
    assert_eq!(record.get_capacitance(), 2.5);
    assert_eq!(
        database.find_rc_coupling(signal_a, 1, signal_b, 2),
        Ok(Some(middle))
    );
    assert_eq!(
        database.find_rc_coupling(signal_b, 2, signal_a, 1),
        Ok(Some(middle))
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 0, signal_b, 2),
        Ok(Some(middle)),
        "node 0 is a wildcard for the first endpoint"
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 1, signal_b, 0),
        Ok(Some(middle)),
        "node 0 is a wildcard for the second endpoint"
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 0, signal_b, 0),
        Ok(Some(newest)),
        "wildcards still return the newest matching record"
    );

    assert_eq!(
        database.delete_rc_coupling(signal_a, 0, signal_b, 2),
        Ok(true)
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[newest, oldest]
    );
    assert_eq!(
        database
            .get_rc_network(network_b)
            .unwrap()
            .get_coupling_ids(),
        &[newest, oldest]
    );
    assert_eq!(
        database.get_rc_coupling(middle),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.delete_rc_coupling(signal_b, 0, signal_a, 1),
        Ok(true)
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[newest]
    );
    assert_eq!(
        database.delete_rc_coupling(signal_a, 1, signal_b, 2),
        Ok(false)
    );
}

#[test]
fn figure_coupling_enumeration_deduplicates_in_alliance_result_order() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let signal_c = signal(&mut database, figure, 3, "c");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    database
        .create_rc_network(signal_b)
        .expect("the second network should be created");
    let network_c = database
        .create_rc_network(signal_c)
        .expect("the third network should be created");
    let _networkless = signal(&mut database, figure, 4, "networkless");

    let oldest_ab = database
        .create_rc_coupling(signal_a, 1, signal_b, 1, 0.25)
        .expect("the oldest cross-signal coupling should be created");
    let bc = database
        .create_rc_coupling(signal_b, 2, signal_c, 2, 0.5)
        .expect("the second cross-signal coupling should be created");
    let newest_ab = database
        .create_rc_coupling(signal_a, 3, signal_b, 3, 0.75)
        .expect("the duplicate cross-signal coupling should be created");
    let self_c = database
        .create_rc_coupling(signal_c, 4, signal_c, 5, 0.0)
        .expect("the self-coupling should be created");
    let negative_ac = database
        .create_rc_coupling(signal_a, 6, signal_c, 6, -0.25)
        .expect("the negative coupling should be created");

    assert_eq!(
        database.get_all_rc_coupling_ids(figure),
        Ok(vec![oldest_ab, newest_ab, bc, self_c, negative_ac])
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[negative_ac, newest_ab, oldest_ab]
    );
    assert_eq!(
        database
            .get_rc_network(network_c)
            .unwrap()
            .get_coupling_ids(),
        &[negative_ac, self_c, bc]
    );
}

#[test]
fn selected_and_all_coupling_cleanup_remove_nonnegative_couplings() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let signal_c = signal(&mut database, figure, 3, "c");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    let network_b = database
        .create_rc_network(signal_b)
        .expect("the second network should be created");
    let network_c = database
        .create_rc_network(signal_c)
        .expect("the third network should be created");
    let networkless = signal(&mut database, figure, 4, "networkless");

    let zero_ab = database
        .create_rc_coupling(signal_a, 1, signal_b, 1, 0.0)
        .expect("the zero-capacitance coupling should be created");
    let positive_ac = database
        .create_rc_coupling(signal_a, 2, signal_c, 2, 0.5)
        .expect("the positive cross-signal coupling should be created");
    let negative_ab = database
        .create_rc_coupling(signal_a, 3, signal_b, 3, -0.25)
        .expect("the negative coupling should be created");
    let negative_sentinel_ac = database
        .create_rc_coupling(signal_a, 5, signal_c, 5, -1.0)
        .expect("the negative sentinel-valued coupling should be created");
    let unselected_bc = database
        .create_rc_coupling(signal_b, 4, signal_c, 4, 0.75)
        .expect("the unselected cross-signal coupling should be created");

    assert_eq!(
        database.free_rc_couplings_for_signals(figure, &[signal_a, networkless, signal_a]),
        Ok(())
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[negative_sentinel_ac, negative_ab]
    );
    assert_eq!(
        database
            .get_rc_network(network_b)
            .unwrap()
            .get_coupling_ids(),
        &[unselected_bc, negative_ab]
    );
    assert_eq!(
        database
            .get_rc_network(network_c)
            .unwrap()
            .get_coupling_ids(),
        &[unselected_bc, negative_sentinel_ac]
    );
    assert_eq!(
        database
            .get_rc_coupling(negative_sentinel_ac)
            .unwrap()
            .get_capacitance(),
        -1.0,
        "the Rust-owned traversal must not confuse a stored -1.0 with its marker"
    );
    assert_eq!(
        database.get_rc_coupling(zero_ab),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.get_rc_coupling(positive_ac),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database
            .get_rc_coupling(negative_ab)
            .unwrap()
            .get_capacitance(),
        -0.25
    );
    assert_eq!(
        database.recalculate_rc_network_capacitance(network_b),
        Ok(0.5)
    );

    assert_eq!(database.free_all_rc_couplings(figure), Ok(()));
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[negative_sentinel_ac, negative_ab]
    );
    assert_eq!(
        database
            .get_rc_network(network_b)
            .unwrap()
            .get_coupling_ids(),
        &[negative_ab]
    );
    assert_eq!(
        database
            .get_rc_network(network_c)
            .unwrap()
            .get_coupling_ids(),
        &[negative_sentinel_ac]
    );
    assert_eq!(
        database.get_rc_coupling(unselected_bc),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database
            .get_rc_coupling(negative_ab)
            .unwrap()
            .get_capacitance(),
        -0.25
    );
    assert_eq!(
        database.recalculate_rc_network_capacitance(network_b),
        Ok(-0.25)
    );
}

#[test]
fn self_couplings_are_listed_once_and_advance_node_high_water() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");

    let coupling = database
        .create_rc_coupling(net, 2, net, 5, 0.5)
        .expect("the self-coupling should be created");
    let network_record = database.get_rc_network(network).unwrap();
    assert_eq!(network_record.get_coupling_ids(), &[coupling]);
    assert_eq!(network_record.get_node_count(), 6);
    let record = database.get_rc_coupling(coupling).unwrap();
    assert_eq!(record.get_signals(), [net, net]);
    assert_eq!(record.get_nodes(), [2, 5]);
    assert_eq!(
        database.find_rc_coupling(net, 5, net, 2),
        Ok(Some(coupling))
    );
    assert_eq!(
        database.recalculate_rc_network_capacitance(network),
        Ok(0.5)
    );

    assert_eq!(database.delete_rc_coupling(net, 0, net, 0), Ok(true));
    assert!(
        database
            .get_rc_network(network)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );
    assert_eq!(
        database.recalculate_rc_network_capacitance(network),
        Ok(0.0)
    );
}

#[test]
fn freeing_either_network_removes_couplings_from_its_peer() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    let network_b = database
        .create_rc_network(signal_b)
        .expect("the second network should be created");

    let first = database
        .create_rc_coupling(signal_a, 1, signal_b, 2, 0.25)
        .expect("the first coupling should be created");
    let first_duplicate = database
        .create_rc_coupling(signal_b, 2, signal_a, 1, 0.5)
        .expect("the duplicate coupling should be created");
    assert_eq!(
        database
            .get_rc_network(network_b)
            .unwrap()
            .get_coupling_ids(),
        &[first_duplicate, first]
    );
    database
        .free_rc_network(network_a)
        .expect("the first network should be freed");
    assert!(
        database
            .get_rc_network(network_b)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );
    assert_eq!(
        database.get_rc_coupling(first),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.get_rc_coupling(first_duplicate),
        Err(LogicalError::InvalidRcCoupling)
    );

    let replacement_a = database
        .create_rc_network(signal_a)
        .expect("a replacement network should be created");
    let second = database
        .create_rc_coupling(signal_b, 3, signal_a, 4, 0.75)
        .expect("the reversed coupling should be created");
    let negative = database
        .create_rc_coupling(signal_b, 5, signal_a, 6, -0.25)
        .expect("the negative-capacitance coupling should be created");
    assert_eq!(
        database
            .get_rc_network(replacement_a)
            .unwrap()
            .get_coupling_ids(),
        &[negative, second]
    );
    database
        .free_rc_network(network_b)
        .expect("the second network should be freed");
    assert!(
        database
            .get_rc_network(replacement_a)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );
    assert_eq!(
        database.get_rc_coupling(second),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.get_rc_coupling(negative),
        Err(LogicalError::InvalidRcCoupling)
    );
}

#[test]
fn capacitance_recalculation_uses_wire_then_coupling_list_order() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    database
        .create_rc_network(signal_b)
        .expect("the second network should be created");

    let oldest_wire = database
        .create_rc_wire(
            network_a,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                0.0,
                1.0e20,
                1,
                2,
            ),
        )
        .expect("the oldest wire should be created");
    let middle_wire = database
        .create_rc_wire(
            network_a,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                0.0,
                -1.0e20,
                1,
                2,
            ),
        )
        .expect("the middle wire should be created");
    let newest_wire = database
        .create_rc_wire(
            network_a,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                0.0,
                3.0,
                1,
                2,
            ),
        )
        .expect("the newest wire should be created");
    assert_eq!(
        database.get_rc_network(network_a).unwrap().get_wire_ids(),
        vec![newest_wire, middle_wire, oldest_wire]
    );

    let oldest_coupling = database
        .create_rc_coupling(signal_a, 1, signal_b, 2, 1.0e20)
        .expect("the oldest coupling should be created");
    let middle_coupling = database
        .create_rc_coupling(signal_a, 1, signal_b, 2, -1.0e20)
        .expect("the middle coupling should be created");
    let newest_coupling = database
        .create_rc_coupling(signal_a, 1, signal_b, 2, 2.0)
        .expect("the newest coupling should be created");
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[newest_coupling, middle_coupling, oldest_coupling]
    );

    database
        .set_rc_network_capacitance(network_a, 99.0)
        .expect("the network handle should resolve");
    assert_eq!(
        database.recalculate_rc_network_capacitance(network_a),
        Ok(0.0),
        "newest-first wire and PCTC additions each round to zero"
    );
    assert_eq!(database.get_rc_network_capacitance(network_a), Ok(0.0));
}

#[test]
fn coupling_operations_report_missing_foreign_stale_and_overflow_errors() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    database
        .create_rc_network(signal_b)
        .expect("the second network should be created");
    let networkless = signal(&mut database, figure, 3, "networkless");
    assert_eq!(
        database.create_rc_coupling(signal_a, 0, networkless, 0, 1.0),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 0, networkless, 0),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.delete_rc_coupling(signal_a, 0, networkless, 0),
        Err(LogicalError::InvalidRcNetwork)
    );

    let foreign_figure = database
        .create_figure("other")
        .expect("the other figure should be created");
    let foreign_signal = signal(&mut database, foreign_figure, 1, "foreign");
    assert_eq!(
        database.create_rc_coupling(signal_a, 1, foreign_signal, 1, 1.0),
        Err(LogicalError::InvalidSignal)
    );

    let coupling = database
        .create_rc_coupling(signal_a, 1, signal_b, 2, 0.5)
        .expect("the coupling should be created");
    let node_count = database.get_rc_network(network_a).unwrap().get_node_count();
    let coupling_ids = database
        .get_rc_network(network_a)
        .unwrap()
        .get_coupling_ids()
        .to_vec();
    assert_eq!(
        database.create_rc_coupling(signal_a, i64::MAX, signal_b, 0, 1.0),
        Err(LogicalError::RcNodeIndexOverflow)
    );
    assert_eq!(
        database.get_rc_network(network_a).unwrap().get_node_count(),
        node_count
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        coupling_ids
    );
    assert_eq!(
        database.delete_rc_coupling(signal_a, 1, signal_b, 2),
        Ok(true)
    );
    assert_eq!(
        database.get_rc_coupling(coupling),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.delete_rc_coupling(signal_a, 1, signal_b, 2),
        Ok(false)
    );

    let mut foreign_database = LogicalDatabase::new();
    let foreign_figure = foreign_database
        .create_figure("foreign-top")
        .expect("the foreign database figure should be created");
    let foreign_a = signal(&mut foreign_database, foreign_figure, 1, "foreign-a");
    let foreign_b = signal(&mut foreign_database, foreign_figure, 2, "foreign-b");
    foreign_database
        .create_rc_network(foreign_a)
        .expect("the foreign first network should be created");
    foreign_database
        .create_rc_network(foreign_b)
        .expect("the foreign second network should be created");
    let foreign_coupling = foreign_database
        .create_rc_coupling(foreign_a, 1, foreign_b, 2, 1.0)
        .expect("the foreign coupling should be created");
    assert_eq!(
        database.get_rc_coupling(foreign_coupling),
        Err(LogicalError::InvalidRcCoupling)
    );
}

#[test]
fn sparse_node_table_lifecycle_exposes_raw_endpoints_without_dense_allocation() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let explicit = database
        .create_rc_node(network)
        .expect("an explicit node should be allocated");
    let raw_index = 1_000_000_000;
    let wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                raw_index,
                3,
            ),
        )
        .expect("raw wire endpoints should advance NBNODE without allocating nodes");

    assert!(!database.get_rc_network(network).unwrap().has_node_table());
    assert_eq!(database.get_rc_node_by_index(network, raw_index), Ok(None));
    database
        .build_rc_node_table(net)
        .expect("the signal's sparse node table should build");
    assert!(database.get_rc_network(network).unwrap().has_node_table());
    assert_eq!(
        database.build_rc_node_table(net),
        Err(LogicalError::RcNodeTableAlreadyBuilt)
    );

    let raw_node = database
        .get_rc_node_by_index(network, raw_index)
        .unwrap()
        .expect("the raw wire endpoint should be materialized");
    assert_eq!(
        database.get_rc_node(raw_node).unwrap().get_index(),
        raw_index
    );
    assert_eq!(
        database.get_rc_node(raw_node).unwrap().get_wire_ids(),
        &[wire]
    );
    assert_eq!(
        database.get_rc_node_by_index(network, 500_000_000),
        Ok(None),
        "an unreferenced hole remains absent rather than allocating a dense range"
    );
    let other_endpoint = database
        .get_rc_node_by_index(network, 3)
        .unwrap()
        .expect("the other raw endpoint should be materialized");
    assert_eq!(
        database.get_rc_node(other_endpoint).unwrap().get_wire_ids(),
        &[wire]
    );

    database
        .free_rc_node_table(net)
        .expect("the sparse table should be freed");
    assert!(!database.get_rc_network(network).unwrap().has_node_table());
    assert_eq!(database.get_rc_node_by_index(network, raw_index), Ok(None));
    assert_eq!(
        database.get_rc_node(raw_node),
        Err(LogicalError::InvalidRcNode)
    );
    assert_eq!(
        database.get_rc_node_by_index(network, 1),
        Ok(Some(explicit)),
        "explicit addlonode records survive freetable"
    );
    assert!(
        database
            .get_rc_node(explicit)
            .unwrap()
            .get_wire_ids()
            .is_empty()
    );
    assert_eq!(
        database.free_rc_node_table(net),
        Err(LogicalError::RcNodeTableNotBuilt)
    );
    database
        .build_rc_node_table(net)
        .expect("the sparse table can be rebuilt");
    assert!(
        database
            .get_rc_node_by_index(network, raw_index)
            .unwrap()
            .is_some()
    );
}

#[test]
fn node_table_build_advances_nbnodes_across_free_and_rebuild() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");

    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        1
    );
    database
        .build_rc_node_table(net)
        .expect("the table should build");
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        2
    );

    let first_after_build = database
        .create_rc_node(network)
        .expect("the next explicit node should follow the build boundary");
    assert_eq!(
        database.get_rc_node(first_after_build).unwrap().get_index(),
        2
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        3
    );

    database
        .free_rc_node_table(net)
        .expect("the table should free without changing NBNODE");
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        3
    );
    database
        .build_rc_node_table(net)
        .expect("the table should rebuild");
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        4
    );

    let next_after_rebuild = database
        .create_rc_node(network)
        .expect("the next explicit node should follow the rebuild boundary");
    assert_eq!(
        database
            .get_rc_node(next_after_rebuild)
            .unwrap()
            .get_index(),
        4
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        5
    );
}

#[test]
fn node_table_build_overflow_is_preflighted_without_mutation() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let high_endpoint = i64::MAX - 1;
    database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                high_endpoint,
                0,
            ),
        )
        .expect("the largest non-overflowing raw endpoint should be accepted");
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        i64::MAX
    );

    assert_eq!(
        database.build_rc_node_table(net),
        Err(LogicalError::RcNodeIndexOverflow)
    );
    assert!(!database.get_rc_network(network).unwrap().has_node_table());
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        i64::MAX
    );
    assert_eq!(
        database.get_rc_node_by_index(network, high_endpoint),
        Ok(None)
    );
}

#[test]
fn sparse_node_materialization_requires_a_table_and_checks_indices() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");

    assert_eq!(
        database.give_rc_node_by_index(network, 1),
        Err(LogicalError::RcNodeTableNotBuilt)
    );
    database
        .build_rc_node_table(net)
        .expect("the sparse table should build");
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        2
    );

    let node_zero = database
        .give_rc_node_by_index(network, 0)
        .expect("node zero can be materialized without raising NBNODE");
    assert_eq!(database.get_rc_node(node_zero).unwrap().get_index(), 0);
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        2
    );

    let high_index = 1_000_000_000;
    let high_node = database
        .give_rc_node_by_index(network, high_index)
        .expect("one high sparse index should materialize without a dense range");
    assert_eq!(
        database.get_rc_node(high_node).unwrap().get_index(),
        high_index
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        high_index + 1
    );
    assert_eq!(
        database.get_rc_node_by_index(network, 500_000_000),
        Ok(None)
    );

    let node_count = database.get_rc_network(network).unwrap().get_node_count();
    assert_eq!(
        database.give_rc_node_by_index(network, -1),
        Err(LogicalError::InvalidRcNodeIndex)
    );
    assert_eq!(
        database.give_rc_node_by_index(network, i64::MAX),
        Err(LogicalError::RcNodeIndexOverflow)
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        node_count
    );
    assert_eq!(database.get_rc_node_by_index(network, -1), Ok(None));
    assert_eq!(database.get_rc_node_by_index(network, i64::MAX), Ok(None));
}

#[test]
fn connector_pnode_duplicates_and_reciprocal_node_connectors_are_consistent() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let first = database
        .create_connector(figure, "first", Some(net), LogicalDirection::Input)
        .expect("the first connector should be created");
    let second = database
        .create_connector(figure, "second", Some(net), LogicalDirection::Output)
        .expect("the second connector should be created");

    database
        .set_rc_connector_node(first, 5)
        .expect("the first association should be recorded");
    database
        .set_rc_connector_node(first, 5)
        .expect("duplicate setloconnode calls remain in PNODE");
    database
        .set_rc_connector_node(second, 5)
        .expect("multiple connectors can share a node");
    assert_eq!(
        database.get_connector(first).unwrap().get_rc_node_indices(),
        &[5, 5]
    );
    assert_eq!(database.get_rc_node_by_index(network, 5), Ok(None));

    database
        .build_rc_node_table(net)
        .expect("connector associations should materialize in the node table");
    let node_id = database
        .get_rc_node_by_index(network, 5)
        .unwrap()
        .expect("the connector node should be table-visible");
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_connectors(),
        &[second, first, first],
        "buildtable adds one reciprocal entry per PNODE occurrence"
    );
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_connector(),
        Some(first),
        "the legacy primary association is separate from the table list order"
    );

    database
        .free_rc_node_table(net)
        .expect("freeing the table should drop its reciprocal list");
    assert_eq!(
        database.get_rc_node(node_id),
        Err(LogicalError::InvalidRcNode)
    );
    assert_eq!(
        database.get_connector(first).unwrap().get_rc_node_indices(),
        &[5, 5],
        "PNODE associations survive freetable"
    );
    database
        .build_rc_node_table(net)
        .expect("the reciprocal list should be rebuilt from PNODE");
    let node_id = database
        .get_rc_node_by_index(network, 5)
        .unwrap()
        .expect("the rebuilt node should be table-visible");
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_connectors(),
        &[second, first, first]
    );

    database
        .set_rc_connector_node(first, 5)
        .expect("a duplicate association can also be added with the table built");
    assert_eq!(
        database.get_connector(first).unwrap().get_rc_node_indices(),
        &[5, 5, 5]
    );
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_connectors(),
        &[second, first, first],
        "setloconnode with a built table does not add a duplicate reciprocal entry"
    );
    assert_eq!(database.delete_rc_connector_node(first, 5), Ok(true));
    assert!(
        database
            .get_connector(first)
            .unwrap()
            .get_rc_node_indices()
            .is_empty(),
        "delloconnode removes every matching PNODE number"
    );
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_connectors(),
        &[second]
    );
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_connector(),
        Some(second)
    );
    assert_eq!(database.delete_rc_connector_node(first, 5), Ok(false));
    assert_eq!(database.delete_rc_connector_node(second, 5), Ok(true));
    assert!(
        database
            .get_rc_node(node_id)
            .unwrap()
            .get_connectors()
            .is_empty()
    );
}

#[test]
fn node_degree_flags_track_build_add_delete_and_connector_associations() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let connector = database
        .create_connector(figure, "port", Some(net), LogicalDirection::Input)
        .expect("the connector should be created");
    let node_id = database
        .create_rc_node_for_connector(network, connector)
        .expect("the connector node should be allocated");

    let first = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                1,
                2,
            ),
        )
        .expect("the first pre-table wire should be created");
    let second = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU2,
                LogicalRcWireFlags::from_bits(0),
                2.0,
                0.0,
                1,
                3,
            ),
        )
        .expect("the second pre-table wire should be created");
    let deleted_before_build = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::RESI,
                LogicalRcWireFlags::DELETED,
                1.0,
                0.0,
                1,
                4,
            ),
        )
        .expect("the pre-deleted wire should be retained");
    database
        .mark_rc_wire_deleted(deleted_before_build)
        .expect("marking a wire without a table does not update node flags");
    database
        .mark_rc_wire_deleted(deleted_before_build)
        .expect("without a table, repeated marking remains harmless");
    database
        .create_rc_coupling(net, 1, net, 9, 0.5)
        .expect("coupling-only endpoints do not contribute to wire degree");
    assert_eq!(database.get_rc_node(node_id).unwrap().get_flags().bits(), 0);

    database
        .build_rc_node_table(net)
        .expect("the sparse node table should build");
    let node1 = database.get_rc_node(node_id).unwrap();
    assert_eq!(
        node1.get_flags().bits() & LogicalRcNodeFlags::DEGREE_MASK.bits(),
        LogicalRcNodeFlags::TWO.bits(),
        "buildtable classifies the two non-deleted incident wire entries"
    );
    assert!(node1.get_flags().contains(LogicalRcNodeFlags::LOCON));
    let coupling_node = database.get_rc_node_by_index(network, 9).unwrap().unwrap();
    assert_eq!(
        database
            .get_rc_node(coupling_node)
            .unwrap()
            .get_flags()
            .bits(),
        0
    );
    let empty_node = database.give_rc_node_by_index(network, 10).unwrap();
    assert_eq!(
        database.get_rc_node(empty_node).unwrap().get_flags().bits(),
        0
    );
    assert_eq!(
        database.get_rc_node_by_index(network, 4),
        Ok(None),
        "buildtable skips endpoints of wires already marked DEL"
    );
    assert!(
        database
            .get_rc_wire(deleted_before_build)
            .unwrap()
            .get_flags()
            .is_deleted()
    );

    let deleted_after_build = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::RESI,
                LogicalRcWireFlags::DELETED,
                3.0,
                0.0,
                1,
                4,
            ),
        )
        .expect("a post-build deleted wire is still linked and classified");
    assert!(
        database
            .get_rc_node(node_id)
            .unwrap()
            .get_flags()
            .contains(LogicalRcNodeFlags::CROSS)
    );
    let node4 = database
        .get_rc_node_by_index(network, 4)
        .unwrap()
        .expect("the post-build add materializes its endpoint");
    assert!(
        database
            .get_rc_node(node4)
            .unwrap()
            .get_flags()
            .contains(LogicalRcNodeFlags::ONE)
    );
    assert_eq!(database.find_rc_wire(network, 1, 4), Ok(None));
    assert_eq!(
        database.get_rc_node(node_id).unwrap().get_wire_ids(),
        &[deleted_after_build, first, second]
    );

    assert_eq!(database.delete_rc_wire(network, 1, 4), Ok(true));
    assert_eq!(
        database.get_rc_wire(deleted_after_build),
        Err(LogicalError::InvalidRcWire)
    );
    assert!(
        database
            .get_rc_node(node_id)
            .unwrap()
            .get_flags()
            .contains(LogicalRcNodeFlags::TWO),
        "CROSS falls to TWO only after the remaining WIRELIST has exactly two entries"
    );
    assert_eq!(database.get_rc_node(node4).unwrap().get_flags().bits(), 0);

    let third = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::POLY,
                LogicalRcWireFlags::from_bits(0),
                4.0,
                0.0,
                1,
                5,
            ),
        )
        .expect("a post-build live wire should be added");
    assert!(
        database
            .get_rc_node(node_id)
            .unwrap()
            .get_flags()
            .contains(LogicalRcNodeFlags::CROSS)
    );
    assert_eq!(database.delete_rc_wire(network, 1, 5), Ok(true));
    assert!(
        database
            .get_rc_node(node_id)
            .unwrap()
            .get_flags()
            .contains(LogicalRcNodeFlags::TWO)
    );
    assert_eq!(
        database.get_rc_wire(third),
        Err(LogicalError::InvalidRcWire)
    );

    assert_eq!(database.delete_rc_wire(network, 1, 2), Ok(true));
    let one_with_connector = database.get_rc_node(node_id).unwrap().get_flags();
    assert!(one_with_connector.contains(LogicalRcNodeFlags::ONE));
    assert!(one_with_connector.contains(LogicalRcNodeFlags::LOCON));
    database
        .free_rc_node_table(net)
        .expect("the node table should free");
    assert_eq!(database.get_rc_node(node_id).unwrap().get_flags().bits(), 0);
    database
        .build_rc_node_table(net)
        .expect("the node table should rebuild from remaining records");
    let rebuilt_flags = database.get_rc_node(node_id).unwrap().get_flags();
    assert!(rebuilt_flags.contains(LogicalRcNodeFlags::ONE));
    assert!(rebuilt_flags.contains(LogicalRcNodeFlags::LOCON));

    assert_eq!(database.delete_rc_connector_node(connector, 1), Ok(true));
    let one_without_connector = database.get_rc_node(node_id).unwrap().get_flags();
    assert_eq!(
        one_without_connector.bits() & LogicalRcNodeFlags::DEGREE_MASK.bits(),
        LogicalRcNodeFlags::ONE.bits()
    );
    assert!(!one_without_connector.contains(LogicalRcNodeFlags::LOCON));
    assert_eq!(database.delete_rc_wire(network, 1, 3), Ok(true));
    assert_eq!(database.get_rc_node(node_id).unwrap().get_flags().bits(), 0);
}

#[test]
fn node_degree_classification_counts_self_loops_twice() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let connector = database
        .create_connector(figure, "port", Some(net), LogicalDirection::Input)
        .expect("the connector should be created");
    database
        .set_rc_connector_node(connector, 7)
        .expect("the connector should be associated before table build");
    let self_wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::UNKNOWN,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                7,
                7,
            ),
        )
        .expect("the pre-table self-loop should be created");

    database
        .build_rc_node_table(net)
        .expect("the sparse node table should build");
    let node = database
        .get_rc_node_by_index(network, 7)
        .unwrap()
        .expect("the self-loop endpoint should materialize");
    let flags = database.get_rc_node(node).unwrap().get_flags();
    assert!(flags.contains(LogicalRcNodeFlags::TWO));
    assert!(flags.contains(LogicalRcNodeFlags::LOCON));
    assert_eq!(
        database.get_rc_node(node).unwrap().get_wire_ids(),
        &[self_wire, self_wire],
        "a self-loop adds two WIRELIST entries and advances the degree state twice"
    );

    let branch = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                2.0,
                0.0,
                7,
                8,
            ),
        )
        .expect("the post-build branch should be added");
    let flags = database.get_rc_node(node).unwrap().get_flags();
    assert!(flags.contains(LogicalRcNodeFlags::CROSS));
    assert!(flags.contains(LogicalRcNodeFlags::LOCON));
    assert_eq!(database.delete_rc_wire(network, 7, 8), Ok(true));
    let flags = database.get_rc_node(node).unwrap().get_flags();
    assert!(flags.contains(LogicalRcNodeFlags::TWO));
    assert!(flags.contains(LogicalRcNodeFlags::LOCON));
    assert_eq!(
        database.get_rc_wire(branch),
        Err(LogicalError::InvalidRcWire)
    );

    assert_eq!(database.delete_rc_wire(network, 7, 7), Ok(true));
    assert_eq!(database.get_rc_node(node).unwrap().get_wire_ids(), &[]);
    assert_eq!(
        database.get_rc_node(node).unwrap().get_flags().bits(),
        LogicalRcNodeFlags::LOCON.bits(),
        "deleting the self-loop applies the removal transition twice but preserves LOCON"
    );

    let post_build_self_wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::UNKNOWN,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                7,
                7,
            ),
        )
        .expect("a post-build self-loop should be added");
    assert!(
        database
            .get_rc_node(node)
            .unwrap()
            .get_flags()
            .contains(LogicalRcNodeFlags::TWO)
    );
    assert_eq!(database.delete_rc_wire(network, 7, 7), Ok(true));
    assert_eq!(
        database.get_rc_wire(post_build_self_wire),
        Err(LogicalError::InvalidRcWire)
    );
    assert_eq!(
        database.get_rc_node(node).unwrap().get_flags().bits(),
        LogicalRcNodeFlags::LOCON.bits()
    );
    assert_eq!(database.delete_rc_connector_node(connector, 7), Ok(true));
    assert_eq!(database.get_rc_node(node).unwrap().get_flags().bits(), 0);
}

#[test]
fn node_table_wire_adjacency_tracks_creation_deletion_and_deleted_flags() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let live = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                10,
                20,
            ),
        )
        .expect("the live wire should be created");
    let deleted_before_build = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::RESI,
                LogicalRcWireFlags::DELETED,
                2.0,
                0.0,
                30,
                40,
            ),
        )
        .expect("the deleted-marked wire should be retained in PWIRE");

    database
        .build_rc_node_table(net)
        .expect("the node table should build");
    let node10 = database
        .get_rc_node_by_index(network, 10)
        .unwrap()
        .expect("the live wire endpoint should be materialized");
    assert_eq!(
        database.get_rc_node(node10).unwrap().get_wire_ids(),
        &[live]
    );
    assert_eq!(
        database.get_rc_node_by_index(network, 30),
        Ok(None),
        "buildtable skips deleted-marked wires"
    );
    assert_eq!(database.find_rc_wire(network, 30, 40), Ok(None));
    assert_eq!(
        database
            .get_rc_wire(deleted_before_build)
            .unwrap()
            .get_flags(),
        LogicalRcWireFlags::DELETED
    );

    let deleted_after_build = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::RESI,
                LogicalRcWireFlags::DELETED,
                3.0,
                0.0,
                50,
                60,
            ),
        )
        .expect("addlowire links a new wire even if RCN_FLAG_DEL is set");
    let node50 = database
        .get_rc_node_by_index(network, 50)
        .unwrap()
        .expect("a live-table addlowire materializes both endpoints");
    assert_eq!(
        database.get_rc_node(node50).unwrap().get_wire_ids(),
        &[deleted_after_build]
    );
    assert_eq!(database.find_rc_wire(network, 50, 60), Ok(None));

    let marked_live = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU2,
                LogicalRcWireFlags::from_bits(0),
                2.5,
                0.0,
                80,
                90,
            ),
        )
        .expect("a live wire should be added before marking it deleted");
    let node80 = database
        .get_rc_node_by_index(network, 80)
        .unwrap()
        .expect("the live wire endpoint should materialize");
    let node90 = database
        .get_rc_node_by_index(network, 90)
        .unwrap()
        .expect("the second live wire endpoint should materialize");
    assert_eq!(
        database.get_rc_node(node80).unwrap().get_wire_ids(),
        &[marked_live]
    );
    assert_eq!(
        database.find_rc_wire(network, 80, 90),
        Ok(Some(marked_live))
    );
    let wire_count = database.get_rc_network(network).unwrap().get_wire_count();
    database
        .mark_rc_wire_deleted(marked_live)
        .expect("setdellowire should keep the record and remove adjacency");
    assert_eq!(
        database.get_rc_wire(marked_live).unwrap().get_flags(),
        LogicalRcWireFlags::DELETED
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_wire_count(),
        wire_count
    );
    assert!(
        database
            .get_rc_node(node80)
            .unwrap()
            .get_wire_ids()
            .is_empty()
    );
    assert!(
        database
            .get_rc_node(node90)
            .unwrap()
            .get_wire_ids()
            .is_empty()
    );
    assert_eq!(database.find_rc_wire(network, 80, 90), Ok(None));
    assert_eq!(
        database.mark_rc_wire_deleted(marked_live),
        Err(LogicalError::RcWireNotInNodeTable { node_index: 80 }),
        "setdellowire's missing adjacency makes delchain exit before the degree switches"
    );
    assert_eq!(
        database.delete_rc_wire(network, 90, 80),
        Err(LogicalError::RcWireNotInNodeTable { node_index: 90 }),
        "dellowire checks adjacency in the caller's endpoint order, even for a DEL wire"
    );
    assert!(
        database.get_rc_wire(marked_live).is_ok(),
        "the typed error leaves the stored wire unchanged"
    );

    let added = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::POLY,
                LogicalRcWireFlags::from_bits(0),
                4.0,
                0.0,
                10,
                50,
            ),
        )
        .expect("a live-table wire should be prepended to both node lists");
    assert_eq!(
        database.get_rc_node(node10).unwrap().get_wire_ids(),
        &[added, live]
    );
    assert_eq!(database.delete_rc_wire(network, 50, 60), Ok(true));
    assert!(
        database
            .get_rc_node(node50)
            .unwrap()
            .get_wire_ids()
            .contains(&added)
    );
    assert!(
        !database
            .get_rc_node(node50)
            .unwrap()
            .get_wire_ids()
            .contains(&deleted_after_build)
    );
    assert_eq!(database.delete_rc_wire(network, 10, 20), Ok(true));
    assert_eq!(
        database.get_rc_node(node10).unwrap().get_wire_ids(),
        &[added]
    );
    assert_eq!(database.delete_rc_wire(network, 10, 50), Ok(true));
    assert!(
        database
            .get_rc_node(node10)
            .unwrap()
            .get_wire_ids()
            .is_empty()
    );

    let self_wire = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::UNKNOWN,
                LogicalRcWireFlags::from_bits(0),
                5.0,
                0.0,
                70,
                70,
            ),
        )
        .expect("self wires contribute two WIRELIST entries");
    let node70 = database
        .get_rc_node_by_index(network, 70)
        .unwrap()
        .expect("the self-wire endpoint should be materialized");
    assert_eq!(
        database.get_rc_node(node70).unwrap().get_wire_ids(),
        &[self_wire, self_wire]
    );
    assert_eq!(database.delete_rc_wire(network, 70, 70), Ok(true));
    assert!(
        database
            .get_rc_node(node70)
            .unwrap()
            .get_wire_ids()
            .is_empty()
    );
}

#[test]
fn node_table_wire_lookup_follows_wirelist_build_order() {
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
                LogicalRcWireLayer::ALU1,
                LogicalRcWireFlags::from_bits(0),
                1.0,
                0.0,
                1,
                2,
            ),
        )
        .expect("the oldest wire should be created");
    let newest = database
        .create_rc_wire(
            network,
            wire_params(
                LogicalRcWireLayer::ALU2,
                LogicalRcWireFlags::from_bits(0),
                2.0,
                0.0,
                2,
                1,
            ),
        )
        .expect("the newest reversed-endpoint wire should be created");

    database
        .build_rc_node_table(net)
        .expect("the node table should build");
    let node = database
        .get_rc_node_by_index(network, 1)
        .unwrap()
        .expect("the shared endpoint should be materialized");
    assert_eq!(
        database.get_rc_node(node).unwrap().get_wire_ids(),
        &[oldest, newest]
    );
    assert_eq!(database.find_rc_wire(network, 1, 2), Ok(Some(oldest)));
    assert_eq!(database.delete_rc_wire(network, 1, 2), Ok(true));
    assert_eq!(database.find_rc_wire(network, 1, 2), Ok(Some(oldest)));
    assert_eq!(
        database.get_rc_node(node).unwrap().get_wire_ids(),
        &[oldest]
    );
}

#[test]
fn node_table_wire_lookup_materializes_first_endpoint_and_advances_nbnodes() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    database
        .build_rc_node_table(net)
        .expect("the sparse table should build");

    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        2
    );
    assert_eq!(database.find_rc_wire(network, 17, 18), Ok(None));
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        18,
        "getlowire's givelonode call advances NBNODE to node1 + 1"
    );
    let queried_node = database
        .get_rc_node_by_index(network, 17)
        .unwrap()
        .expect("the first lookup endpoint should be materialized");
    assert!(
        database
            .get_rc_node(queried_node)
            .unwrap()
            .get_wire_ids()
            .is_empty()
    );
    assert_eq!(
        database.get_rc_node_by_index(network, 18),
        Ok(None),
        "lookup does not materialize the second endpoint"
    );
    assert_eq!(
        database.find_rc_wire(network, -1, 18),
        Err(LogicalError::InvalidRcNodeIndex)
    );
    assert_eq!(
        database.find_rc_wire(network, i64::MAX, 18),
        Err(LogicalError::RcNodeIndexOverflow)
    );
    assert_eq!(
        database.get_rc_network(network).unwrap().get_node_count(),
        18,
        "failed lookups do not partially mutate the table or NBNODE"
    );
}

#[test]
fn node_table_coupling_adjacency_tracks_build_add_delete_and_network_free() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    let network_b = database
        .create_rc_network(signal_b)
        .expect("the second network should be created");
    let base = database
        .create_rc_coupling(signal_a, 7, signal_b, 8, 0.5)
        .expect("the base coupling should be created");
    let self_coupling = database
        .create_rc_coupling(signal_a, 7, signal_a, 7, 0.25)
        .expect("a self-coupling should be created");
    let zero_endpoint = database
        .create_rc_coupling(signal_a, 0, signal_b, 11, 0.125)
        .expect("node zero is a valid raw endpoint");
    assert_eq!(
        database.find_rc_coupling(signal_a, 0, signal_b, 11),
        Ok(Some(zero_endpoint)),
        "without a table, node zero remains a PCTC wildcard"
    );

    database
        .build_rc_node_table(signal_a)
        .expect("the first node table should build");
    database
        .build_rc_node_table(signal_b)
        .expect("the second node table should build");
    let node_a = database
        .get_rc_node_by_index(network_a, 7)
        .unwrap()
        .expect("the first coupling endpoint should be materialized");
    let node_b = database
        .get_rc_node_by_index(network_b, 8)
        .unwrap()
        .expect("the peer endpoint should be materialized");
    let node_zero = database
        .get_rc_node_by_index(network_a, 0)
        .unwrap()
        .expect("the reserved node zero is materialized");
    assert_eq!(
        database.get_rc_node(node_a).unwrap().get_coupling_ids(),
        &[base, self_coupling, self_coupling]
    );
    assert_eq!(
        database.get_rc_node(node_b).unwrap().get_coupling_ids(),
        &[base]
    );
    assert!(
        database
            .get_rc_node(node_zero)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 7, signal_b, 8),
        Ok(Some(base)),
        "getloctc uses CTCLIST when a table and nonzero first endpoint exist"
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 0, signal_b, 11),
        Ok(None),
        "with a table, getloctc searches node zero's empty CTCLIST"
    );

    let added = database
        .create_rc_coupling(signal_a, 7, signal_b, 9, 0.75)
        .expect("addloctc should update already-built CTCLIST adjacency");
    let negative = database
        .create_rc_coupling(signal_a, 7, signal_b, 8, -0.1)
        .expect("negative coupling capacitances are retained");
    assert_eq!(
        database.get_rc_node(node_a).unwrap().get_coupling_ids(),
        &[negative, added, base, self_coupling, self_coupling]
    );
    assert_eq!(
        database.delete_rc_coupling(signal_a, 7, signal_b, 9),
        Ok(true)
    );
    assert_eq!(
        database.get_rc_node(node_a).unwrap().get_coupling_ids(),
        &[negative, base, self_coupling, self_coupling]
    );
    assert_eq!(
        database.free_rc_couplings_for_signals(figure, &[signal_a]),
        Ok(())
    );
    assert_eq!(
        database.get_rc_node(node_a).unwrap().get_coupling_ids(),
        &[negative]
    );
    assert_eq!(
        database.get_rc_node(node_b).unwrap().get_coupling_ids(),
        &[negative]
    );
    let node_b11 = database
        .get_rc_node_by_index(network_b, 11)
        .unwrap()
        .expect("the nonzero peer endpoint should be materialized");
    assert!(
        database
            .get_rc_node(node_b11)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );

    database
        .free_rc_network(network_a)
        .expect("freeing one network should remove peer adjacency");
    assert!(
        database
            .get_rc_node(node_b)
            .unwrap()
            .get_coupling_ids()
            .is_empty()
    );
    assert!(database.get_rc_network(network_b).unwrap().has_node_table());
}

#[test]
fn node_table_coupling_deletion_uses_pcts_newest_first() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    database
        .create_rc_network(signal_b)
        .expect("the second network should be created");
    let oldest = database
        .create_rc_coupling(signal_a, 7, signal_b, 8, 0.25)
        .expect("the oldest duplicate should be created");
    let newest = database
        .create_rc_coupling(signal_a, 7, signal_b, 8, 0.5)
        .expect("the newest duplicate should be created");

    database
        .build_rc_node_table(signal_a)
        .expect("the first table should build");
    database
        .build_rc_node_table(signal_b)
        .expect("the second table should build");
    let node_a = database
        .get_rc_node_by_index(network_a, 7)
        .unwrap()
        .expect("the first endpoint should be table-visible");
    assert_eq!(
        database.get_rc_node(node_a).unwrap().get_coupling_ids(),
        &[oldest, newest],
        "buildtable's prepends reverse pre-existing PCTC traversal order"
    );
    assert_eq!(
        database.find_rc_coupling(signal_a, 7, signal_b, 8),
        Ok(Some(oldest)),
        "getloctc follows CTCLIST order when a table exists"
    );

    assert_eq!(
        database.delete_rc_coupling(signal_a, 7, signal_b, 8),
        Ok(true)
    );
    assert_eq!(
        database.get_rc_coupling(newest),
        Err(LogicalError::InvalidRcCoupling),
        "delloctc selects newest-first from PCTC rather than CTCLIST"
    );
    assert_eq!(
        database.get_rc_coupling(oldest).unwrap().get_capacitance(),
        0.25
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[oldest]
    );
    assert_eq!(
        database.get_rc_node(node_a).unwrap().get_coupling_ids(),
        &[oldest]
    );
}

#[test]
fn node_table_coupling_deletion_keeps_node_zero_as_a_pctc_wildcard() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let signal_a = signal(&mut database, figure, 1, "a");
    let signal_b = signal(&mut database, figure, 2, "b");
    let network_a = database
        .create_rc_network(signal_a)
        .expect("the first network should be created");
    database
        .create_rc_network(signal_b)
        .expect("the second network should be created");
    let oldest = database
        .create_rc_coupling(signal_a, 4, signal_b, 9, 0.25)
        .expect("the oldest matching coupling should be created");
    let newest = database
        .create_rc_coupling(signal_a, 5, signal_b, 9, 0.5)
        .expect("the newest matching coupling should be created");

    database
        .build_rc_node_table(signal_a)
        .expect("the first table should build");
    database
        .build_rc_node_table(signal_b)
        .expect("the second table should build");
    assert_eq!(
        database.find_rc_coupling(signal_a, 0, signal_b, 9),
        Ok(None),
        "table-backed getloctc reads node zero's empty CTCLIST"
    );
    assert_eq!(
        database.delete_rc_coupling(signal_a, 0, signal_b, 9),
        Ok(true),
        "delloctc still treats node zero as a wildcard and searches PCTC"
    );
    assert_eq!(
        database.get_rc_coupling(newest),
        Err(LogicalError::InvalidRcCoupling)
    );
    assert_eq!(
        database.get_rc_coupling(oldest).unwrap().get_capacitance(),
        0.25
    );
    assert_eq!(
        database
            .get_rc_network(network_a)
            .unwrap()
            .get_coupling_ids(),
        &[oldest]
    );
}

#[test]
fn node_table_and_connector_operations_reject_foreign_stale_and_missing_handles() {
    let mut database = LogicalDatabase::new();
    let figure = database
        .create_figure("top")
        .expect("the figure should be created");
    let net = signal(&mut database, figure, 1, "net");
    let network = database
        .create_rc_network(net)
        .expect("the network should be created");
    let connector = database
        .create_connector(figure, "port", Some(net), LogicalDirection::Input)
        .expect("the connector should be created");
    let networkless = signal(&mut database, figure, 2, "networkless");
    let networkless_connector = database
        .create_connector(
            figure,
            "networkless-port",
            Some(networkless),
            LogicalDirection::Output,
        )
        .expect("the networkless connector should be created");

    assert_eq!(
        database.free_rc_node_table(net),
        Err(LogicalError::RcNodeTableNotBuilt)
    );
    assert_eq!(
        database.set_rc_connector_node(networkless_connector, 1),
        Err(LogicalError::InvalidRcNetwork)
    );

    let mut foreign_database = LogicalDatabase::new();
    let foreign_figure = foreign_database
        .create_figure("foreign")
        .expect("the foreign figure should be created");
    let foreign_signal = signal(&mut foreign_database, foreign_figure, 1, "foreign");
    foreign_database
        .create_rc_network(foreign_signal)
        .expect("the foreign network should be created");
    let foreign_connector = foreign_database
        .create_connector(
            foreign_figure,
            "foreign-port",
            Some(foreign_signal),
            LogicalDirection::Input,
        )
        .expect("the foreign connector should be created");
    assert_eq!(
        database.build_rc_node_table(foreign_signal),
        Err(LogicalError::InvalidSignal)
    );
    assert_eq!(
        database.set_rc_connector_node(foreign_connector, 1),
        Err(LogicalError::InvalidConnector)
    );

    assert_eq!(database.delete_connector(figure, "port"), Ok(true));
    assert_eq!(
        database.set_rc_connector_node(connector, 1),
        Err(LogicalError::InvalidConnector)
    );
    database
        .free_rc_network(network)
        .expect("the local network should be freed");
    assert_eq!(
        database.build_rc_node_table(net),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.set_rc_connector_node(networkless_connector, 1),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(
        database.delete_rc_connector_node(networkless_connector, 1),
        Err(LogicalError::InvalidRcNetwork)
    );
    assert_eq!(database.delete_signal(figure, 1), Ok(true));
    assert_eq!(
        database.build_rc_node_table(net),
        Err(LogicalError::InvalidSignal)
    );
}
