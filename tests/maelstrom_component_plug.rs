use maelstrom_concord::maelstrom::HardwareBox;
use maelstrom_concord::maelstrom::database::{
    BasicLayerId, CellId, ComponentKind, DataBase, DatabaseError, InstanceId, Material, NetId,
    PlugId,
};
use maelstrom_concord::maelstrom::point::Point;
use maelstrom_concord::maelstrom::transformation::{Orientation, Transformation};

struct PlugWorld {
    database: DataBase,
    library: maelstrom_concord::maelstrom::database::LibraryId,
    owner_cell: CellId,
    master_cell: CellId,
    owner_net: NetId,
    other_owner_net: NetId,
    master_port: NetId,
    second_master_port: NetId,
    master_internal_net: NetId,
    layer: BasicLayerId,
}

fn world() -> PlugWorld {
    let mut database = DataBase::create();
    let library = database
        .create_library(None, "root")
        .expect("root library should be created");
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("metal layer should be created");
    let owner_cell = database
        .create_cell(library, "top")
        .expect("owner cell should be created");
    let master_cell = database
        .create_cell(library, "master")
        .expect("master cell should be created");
    let owner_net = database
        .create_net(owner_cell, "connected")
        .expect("owner net should be created");
    let other_owner_net = database
        .create_net(owner_cell, "other")
        .expect("second owner net should be created");
    let master_port = database
        .create_net(master_cell, "portA")
        .expect("first master port should be created");
    database
        .set_net_external(master_port, true)
        .expect("first master port should become external");
    database
        .set_net_position(master_port, Point::new(3, 5))
        .expect("master port position should be set");
    let second_master_port = database
        .create_net(master_cell, "portB")
        .expect("second master port should be created");
    database
        .set_net_external(second_master_port, true)
        .expect("second master port should become external");
    let master_internal_net = database
        .create_net(master_cell, "internal")
        .expect("internal master net should be created");
    PlugWorld {
        database,
        library,
        owner_cell,
        master_cell,
        owner_net,
        other_owner_net,
        master_port,
        second_master_port,
        master_internal_net,
        layer,
    }
}

fn create_instance(w: &mut PlugWorld, name: &str) -> InstanceId {
    w.database
        .create_instance(w.owner_cell, name, w.master_cell)
        .expect("instance should be created")
}

fn plug_for(w: &PlugWorld, instance: InstanceId, master_net: NetId) -> PlugId {
    w.database
        .get_instance_plug(instance, master_net)
        .expect("instance plug lookup should succeed")
        .expect("external master net should have a plug")
}

#[test]
fn instances_create_plugs_for_external_master_nets_only() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plugs = w
        .database
        .get_instance_plugs(instance)
        .expect("instance plugs should be enumerable");
    let external_nets = w
        .database
        .get_external_nets(w.master_cell)
        .expect("external master nets should be enumerable");
    let plug_master_nets: Vec<_> = plugs
        .iter()
        .map(|plug| {
            w.database
                .get_plug_master_net(*plug)
                .expect("each plug should identify its master net")
        })
        .collect();

    assert_eq!(
        plug_master_nets, external_nets,
        "each external master net should create one plug in net order"
    );
    assert_eq!(
        w.database.get_instance_unconnected_plugs(instance),
        Ok(plugs.clone()),
        "newly created plugs should start unconnected"
    );
    assert_eq!(
        w.database.get_instance_connected_plugs(instance),
        Ok(Vec::new()),
        "new instances should have no connected plugs"
    );
    assert_eq!(
        w.database
            .get_instance_plug(instance, w.master_internal_net),
        Ok(None),
        "internal master nets should not create plugs"
    );
}

#[test]
fn external_transition_creates_plugs_and_refuses_connected_internalization() {
    let mut w = world();
    let late_master = w
        .database
        .create_cell(w.library, "late_master")
        .expect("late master cell should be created");
    let late_port = w
        .database
        .create_net(late_master, "late_port")
        .expect("late master net should be created");
    let first_instance = w
        .database
        .create_instance(w.owner_cell, "u_late_1", late_master)
        .expect("first late instance should be created");
    let second_instance = w
        .database
        .create_instance(w.owner_cell, "u_late_2", late_master)
        .expect("second late instance should be created");

    w.database
        .set_net_external(late_port, true)
        .expect("externalizing a master net should create slave plugs");
    let first_plug = plug_for(&w, first_instance, late_port);
    let second_plug = plug_for(&w, second_instance, late_port);
    assert_eq!(
        w.database.set_plug_net(first_plug, Some(w.owner_net)),
        Ok(()),
        "the first late plug should connect to an owner-cell net"
    );
    assert_eq!(
        w.database.set_net_external(late_port, false),
        Err(DatabaseError::NetHasConnectedPlugs),
        "a master net with connected slave plugs cannot become internal"
    );
    assert_eq!(
        w.database.is_net_external(late_port),
        Ok(true),
        "failed internalization should preserve the external flag"
    );
    assert_eq!(
        w.database.set_plug_net(first_plug, None),
        Ok(()),
        "the connected plug should be disconnectable"
    );
    assert_eq!(
        w.database.set_net_external(late_port, false),
        Ok(()),
        "an external net with only unconnected plugs can become internal"
    );
    assert_eq!(
        w.database.set_net_external(late_port, true),
        Ok(()),
        "re-externalizing should keep the existing plugs"
    );
    assert_eq!(
        w.database.get_instance_plugs(first_instance),
        Ok(vec![first_plug]),
        "re-externalizing should not duplicate an existing plug"
    );
    assert_eq!(
        w.database.get_instance_plugs(second_instance),
        Ok(vec![second_plug]),
        "every pre-existing slave instance should retain its plug"
    );
}

#[test]
fn plug_position_and_bounds_follow_the_transformed_master_net_position() {
    let mut w = world();
    let instance = w
        .database
        .create_instance_with(
            w.owner_cell,
            "u_rotated",
            w.master_cell,
            Transformation::new(100, 200, Orientation::R1),
            maelstrom_concord::maelstrom::database::PlacementStatus::Placed,
        )
        .expect("transformed instance should be created");
    let plug = plug_for(&w, instance, w.master_port);
    let component_id = plug.component_id();

    assert_eq!(
        w.database.get_component_kind(component_id),
        Ok(ComponentKind::Plug),
        "the generic component should identify a plug"
    );
    assert_eq!(
        w.database.get_component_cell(component_id),
        Ok(w.owner_cell),
        "the plug should belong to the instance owner cell"
    );
    assert_eq!(
        w.database.get_component_layer(component_id),
        Ok(None),
        "plugs should not have a basic layer"
    );
    assert_eq!(
        w.database.get_component_net(component_id),
        Ok(None),
        "an unconnected plug should not belong to an owner net"
    );
    assert_eq!(
        w.database.get_component_position(component_id),
        Ok(Point::new(95, 203)),
        "the plug position should transform the master net position"
    );
    assert_eq!(
        w.database.get_component_bounding_box(component_id),
        Ok(HardwareBox::from_point(Point::new(95, 203))),
        "the plug box should be the transformed master net point"
    );
    assert!(
        w.database
            .get_component_bounding_box_on_layer(component_id, w.layer)
            .expect("plug layer-filtered box should be available")
            .is_empty(),
        "a plug should have an empty box on every basic layer"
    );
    assert_eq!(
        w.database.get_plug_name(plug),
        Ok("u_rotated.portA".to_owned()),
        "the plug name should combine instance and master-net names"
    );
}

#[test]
fn plug_geometry_reports_coordinate_overflow() {
    let mut w = world();
    let instance = w
        .database
        .create_instance_with(
            w.owner_cell,
            "u_overflow",
            w.master_cell,
            Transformation::new(i64::MAX, 0, Orientation::Id),
            maelstrom_concord::maelstrom::database::PlacementStatus::Unplaced,
        )
        .expect("overflow test instance should be created");
    let plug = plug_for(&w, instance, w.master_port);

    assert_eq!(
        w.database.get_component_position(plug.component_id()),
        Err(DatabaseError::ArithmeticOverflow),
        "position transformation overflow should be reported"
    );
    assert_eq!(
        w.database.get_component_bounding_box(plug.component_id()),
        Err(DatabaseError::ArithmeticOverflow),
        "bounding-box transformation overflow should be reported"
    );
}

#[test]
fn connecting_and_disconnecting_a_plug_updates_net_membership() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    let plugs = w
        .database
        .get_instance_plugs(instance)
        .expect("all instance plugs should be enumerable");

    assert_eq!(
        w.database.set_plug_net(plug, Some(w.owner_net)),
        Ok(()),
        "a plug should connect to a net in its owner cell"
    );
    assert_eq!(
        w.database.get_plug_net(plug),
        Ok(Some(w.owner_net)),
        "the plug should report its connected net"
    );
    assert_eq!(
        w.database.is_plug_connected(plug),
        Ok(true),
        "connected state should reflect the assigned net"
    );
    assert_eq!(
        w.database.get_plugs(w.owner_net),
        Ok(vec![plug]),
        "Net.getPlugs should include connected plugs"
    );
    assert_eq!(
        w.database.get_net_components(w.owner_net),
        Ok(vec![plug.component_id()]),
        "connected plugs should participate in generic net component enumeration"
    );
    assert_eq!(
        w.database.set_plug_net(plug, None),
        Ok(()),
        "a plug should disconnect when assigned no net"
    );
    assert_eq!(
        w.database.get_plugs(w.owner_net),
        Ok(Vec::new()),
        "disconnecting should remove the plug from its former net"
    );
    assert_eq!(
        w.database.get_instance_unconnected_plugs(instance),
        Ok(plugs),
        "the instance should report every disconnected plug in creation order"
    );
}

#[test]
fn plug_connections_validate_owner_cells_and_handles() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    let foreign_world = world();

    let foreign_net = foreign_world.owner_net;
    let unrelated_cell = w
        .database
        .create_cell(w.library, "unrelated")
        .expect("unrelated cell should be created");
    let unrelated_net = w
        .database
        .create_net(unrelated_cell, "unrelated_net")
        .expect("unrelated-cell net should be created");
    let destroyed_net = w
        .database
        .create_net(w.owner_cell, "destroyed")
        .expect("temporary net should be created");
    w.database
        .destroy_net(destroyed_net)
        .expect("temporary net should be destroyed");
    let invalid_instance = w
        .database
        .create_instance(w.owner_cell, "u_destroyed", w.master_cell)
        .expect("temporary instance should be created");
    let invalid_plug = plug_for(&w, invalid_instance, w.master_port);
    w.database
        .destroy_instance(invalid_instance)
        .expect("temporary instance should be destroyed");

    assert_eq!(
        w.database.set_plug_net(plug, Some(unrelated_net)),
        Err(DatabaseError::IncompatiblePlugNet),
        "a plug cannot connect to a net in another cell"
    );
    assert_eq!(
        w.database.set_plug_net(plug, Some(foreign_net)),
        Err(DatabaseError::InvalidNet),
        "a plug cannot accept a foreign database net handle"
    );
    assert_eq!(
        w.database.set_plug_net(plug, Some(destroyed_net)),
        Err(DatabaseError::InvalidNet),
        "a plug cannot accept a destroyed net handle"
    );
    assert_eq!(
        w.database.get_plug_instance(invalid_plug),
        Err(DatabaseError::InvalidPlug),
        "destroyed plug handles should be rejected"
    );
    assert_eq!(
        w.database.get_instance_plugs(invalid_instance),
        Err(DatabaseError::InvalidInstance),
        "destroyed instance handles should be rejected"
    );
    assert_eq!(
        w.database.get_instance_plug(instance, destroyed_net),
        Ok(None),
        "lookup by a stale master-net handle should not find a plug"
    );
}

#[test]
fn plug_net_changes_are_blocked_while_components_are_anchored() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    let contact = w
        .database
        .create_contact(w.owner_net, w.layer, 0, 0, 0, 0)
        .expect("anchor contact should be created");
    w.database
        .set_plug_net(plug, Some(w.owner_net))
        .expect("plug should connect before anchoring");
    let segment = w
        .database
        .create_horizontal_between(
            (contact.component_id(), plug.component_id()),
            w.layer,
            0,
            4,
            0,
            0,
        )
        .expect("segment should be anchored between the contact and plug");

    assert_eq!(
        w.database.set_plug_net(plug, Some(w.owner_net)),
        Ok(()),
        "reassigning a plug to its current net should be a no-op"
    );
    assert_eq!(
        w.database.set_plug_net(plug, Some(w.other_owner_net)),
        Err(DatabaseError::PlugHasComponents),
        "an anchored plug cannot be reassigned to another net"
    );
    assert_eq!(
        w.database.set_plug_net(plug, None),
        Err(DatabaseError::PlugHasComponents),
        "an anchored plug cannot be disconnected"
    );
    w.database
        .destroy_instance(instance)
        .expect("destroying the instance should destroy its plugs");
    assert_eq!(
        w.database.get_segment_width(segment.segment_id()),
        Err(DatabaseError::InvalidSegment),
        "destroying a plug should destroy segments anchored on it"
    );
    assert_eq!(
        w.database.get_plug_net(plug),
        Err(DatabaseError::InvalidPlug),
        "destroying the instance should invalidate its plug handles"
    );
}

#[test]
fn changing_master_cells_preserves_matching_connected_plugs() {
    let mut w = world();
    let replacement_master = w
        .database
        .create_cell(w.library, "replacement")
        .expect("replacement master should be created");
    let replacement_port = w
        .database
        .create_net(replacement_master, "portA")
        .expect("matching port should be created");
    w.database
        .set_net_external(replacement_port, true)
        .expect("matching port should be external");
    let added_port = w
        .database
        .create_net(replacement_master, "portC")
        .expect("new port should be created");
    w.database
        .set_net_external(added_port, true)
        .expect("new port should be external");
    let instance = create_instance(&mut w, "u1");
    let preserved_plug = plug_for(&w, instance, w.master_port);
    let removed_plug = plug_for(&w, instance, w.second_master_port);
    w.database
        .set_plug_net(preserved_plug, Some(w.owner_net))
        .expect("matching plug should connect before master replacement");

    w.database
        .set_instance_master_cell(instance, replacement_master)
        .expect("master replacement should remap connected plugs by name");
    let current_plugs = w
        .database
        .get_instance_plugs(instance)
        .expect("replacement instance plugs should be enumerable");

    assert_eq!(
        w.database.get_instance_master_cell(instance),
        Ok(replacement_master),
        "the instance should use the replacement master cell"
    );
    assert_eq!(
        w.database.get_plug_master_net(preserved_plug),
        Ok(replacement_port),
        "the connected plug handle should be retained and remapped"
    );
    assert_eq!(
        current_plugs.len(),
        2,
        "the replacement should retain the connected plug and add its new port"
    );
    assert!(
        current_plugs.contains(&preserved_plug),
        "the connected plug should remain in the instance plug list"
    );
    assert_eq!(
        w.database.get_plug_master_net(current_plugs[1]),
        Ok(added_port),
        "the added external port should receive a new plug"
    );
    assert_eq!(
        w.database.get_plug_master_net(removed_plug),
        Err(DatabaseError::InvalidPlug),
        "an obsolete unconnected plug should be destroyed"
    );
    assert_eq!(
        w.database.get_plugs(w.owner_net),
        Ok(vec![preserved_plug]),
        "the preserved plug should remain attached to its owner net"
    );
}

#[test]
fn incompatible_master_replacement_leaves_plugs_unchanged() {
    let mut w = world();
    let incompatible_master = w
        .database
        .create_cell(w.library, "incompatible")
        .expect("incompatible master should be created");
    let incompatible_port = w
        .database
        .create_net(incompatible_master, "different")
        .expect("different port should be created");
    w.database
        .set_net_external(incompatible_port, true)
        .expect("different port should be external");
    let instance = create_instance(&mut w, "u1");
    let connected_plug = plug_for(&w, instance, w.master_port);
    w.database
        .set_plug_net(connected_plug, Some(w.owner_net))
        .expect("connected plug should be assigned before replacement");

    assert_eq!(
        w.database
            .set_instance_master_cell(instance, incompatible_master),
        Err(DatabaseError::IncompatibleMasterNet),
        "a replacement missing a connected master port should be rejected"
    );
    assert_eq!(
        w.database.get_instance_master_cell(instance),
        Ok(w.master_cell),
        "failed replacement should preserve the original master cell"
    );
    assert_eq!(
        w.database.get_plug_master_net(connected_plug),
        Ok(w.master_port),
        "failed replacement should preserve the original plug mapping"
    );
}

#[test]
fn destroying_an_owner_net_disconnects_plugs_but_destroys_other_components() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    let plugs = w
        .database
        .get_instance_plugs(instance)
        .expect("all instance plugs should be enumerable");
    let contact = w
        .database
        .create_contact(w.owner_net, w.layer, 0, 0, 2, 2)
        .expect("owner-net contact should be created");
    w.database
        .set_plug_net(plug, Some(w.owner_net))
        .expect("plug should connect to the owner net");

    w.database
        .destroy_net(w.owner_net)
        .expect("owner net should be destroyed");

    assert_eq!(
        w.database.get_plug_net(plug),
        Ok(None),
        "destroying an owner net should disconnect rather than destroy its plugs"
    );
    assert_eq!(
        w.database.get_instance_plugs(instance),
        Ok(plugs),
        "the instance should retain every plug in creation order"
    );
    assert_eq!(
        w.database.get_contact_width(contact),
        Err(DatabaseError::InvalidContact),
        "other components attached to the destroyed net should be destroyed"
    );
    assert_eq!(
        w.database.set_plug_net(plug, Some(w.other_owner_net)),
        Ok(()),
        "a surviving disconnected plug should be reusable"
    );
}

#[test]
fn destroying_a_master_net_invalidates_its_slave_plugs() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    w.database
        .set_plug_net(plug, Some(w.owner_net))
        .expect("slave plug should connect before master net destruction");

    w.database
        .destroy_net(w.master_port)
        .expect("master net should be destroyed");

    assert_eq!(
        w.database.get_instance_plugs(instance),
        Ok(vec![plug_for(&w, instance, w.second_master_port)]),
        "destroying one master net should remove only its slave plug"
    );
    assert_eq!(
        w.database.get_plug_net(plug),
        Err(DatabaseError::InvalidPlug),
        "destroying a master net should invalidate its slave plug"
    );
    assert_eq!(
        w.database.get_plugs(w.owner_net),
        Ok(Vec::new()),
        "destroying a master net should detach the deleted plug from its owner net"
    );
}

#[test]
fn destroyed_databases_reject_plug_operations() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    w.database.destroy().expect("database should be destroyed");

    assert_eq!(
        w.database.get_plug_net(plug),
        Err(DatabaseError::Destroyed),
        "plug access should reject a destroyed database"
    );
    assert_eq!(
        w.database.set_plug_net(plug, None),
        Err(DatabaseError::Destroyed),
        "plug mutation should reject a destroyed database"
    );
}

#[test]
fn component_enumeration_and_geometry_reject_invalid_nets() {
    let w = world();
    let foreign_world = world();

    assert_eq!(
        w.database.get_plugs(w.owner_net),
        Ok(Vec::new()),
        "nets without connected plugs should enumerate an empty plug collection"
    );
    assert_eq!(
        w.database.get_plugs(foreign_world.owner_net),
        Err(DatabaseError::InvalidNet),
        "plug enumeration should reject a foreign net handle"
    );
    assert_eq!(
        w.database.get_net_bounding_box(foreign_world.owner_net),
        Err(DatabaseError::InvalidNet),
        "net geometry should reject a foreign net handle"
    );
}

#[test]
fn empty_net_box_is_empty_before_any_component_is_connected() {
    let w = world();

    assert!(
        w.database
            .get_net_bounding_box(w.owner_net)
            .expect("empty net bounds should be queryable")
            .is_empty(),
        "an unconnected net should have an empty component bounding box"
    );
}

#[test]
fn generic_component_translation_does_not_move_plug_geometry() {
    let mut w = world();
    let instance = create_instance(&mut w, "u1");
    let plug = plug_for(&w, instance, w.master_port);
    let component_id = plug.component_id();
    let original_position = w
        .database
        .get_component_position(component_id)
        .expect("plug position should be available");

    w.database
        .translate_component(component_id, 12, -7)
        .expect("generic plug translation should be accepted");

    assert_eq!(
        w.database.get_component_position(component_id),
        Ok(original_position),
        "plug position should continue to follow the transformed master net"
    );
}
