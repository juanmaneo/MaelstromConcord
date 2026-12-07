use maelstrom_concord::maelstrom::HardwareBox;
use maelstrom_concord::maelstrom::database::{
    BasicLayerId, CellId, ComponentKind, DataBase, DatabaseError, HorizontalId, Material, NetId,
    PadId,
};
use maelstrom_concord::maelstrom::point::Point;

struct World {
    database: DataBase,
    cell: CellId,
    net: NetId,
    metal1: BasicLayerId,
    metal2: BasicLayerId,
}

fn world() -> World {
    let mut database = DataBase::create();
    let library = database
        .create_library(None, "root")
        .expect("root library should be created");
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let metal1 = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("metal1 should be created");
    let metal2 = database
        .create_basic_layer(technology, "metal2", Material::Metal, 1, 2)
        .expect("metal2 should be created");
    let cell = database
        .create_cell(library, "top")
        .expect("cell should be created");
    let net = database
        .create_net(cell, "signal")
        .expect("net should be created");
    World {
        database,
        cell,
        net,
        metal1,
        metal2,
    }
}

fn horizontal_between(
    database: &mut DataBase,
    layer: BasicLayerId,
    source: maelstrom_concord::maelstrom::database::ComponentId,
    target: maelstrom_concord::maelstrom::database::ComponentId,
) -> HorizontalId {
    database
        .create_horizontal_between((source, target), layer, 0, 2, 0, 0)
        .expect("horizontal should be created between its anchors")
}

#[test]
fn component_accessors_and_net_collections_report_owned_geometry() {
    let mut w = world();
    let first = w
        .database
        .create_contact(w.net, w.metal1, 10, 20, 8, 6)
        .expect("first contact should be created");
    let second = w
        .database
        .create_contact(w.net, w.metal1, 30, 20, 4, 4)
        .expect("second contact should be created");
    let horizontal = horizontal_between(
        &mut w.database,
        w.metal1,
        first.component_id(),
        second.component_id(),
    );
    let vertical = w
        .database
        .create_vertical(w.net, w.metal2, 40, 2, 0, 10)
        .expect("vertical should be created");
    let pad = w
        .database
        .create_pad(w.net, w.metal2, HardwareBox::new(50, 60, 70, 80))
        .expect("pad should be created");

    assert_eq!(
        w.database.get_component_kind(first.component_id()),
        Ok(ComponentKind::Contact),
        "a contact should report its concrete component kind"
    );
    assert_eq!(
        w.database.get_component_cell(first.component_id()),
        Ok(w.cell),
        "a contact should report its owning cell"
    );
    assert_eq!(
        w.database.get_component_net(first.component_id()),
        Ok(Some(w.net)),
        "a contact should report its owning net"
    );
    assert_eq!(
        w.database.get_component_layer(first.component_id()),
        Ok(Some(w.metal1)),
        "a contact should report its basic layer"
    );
    assert_eq!(
        w.database.get_component_position(first.component_id()),
        Ok(Point::new(10, 20)),
        "a contact position should be its center point"
    );
    assert_eq!(
        w.database.get_component_x(first.component_id()),
        Ok(10),
        "the component X accessor should return the contact abscissa"
    );
    assert_eq!(
        w.database.get_component_y(first.component_id()),
        Ok(20),
        "the component Y accessor should return the contact ordinate"
    );
    assert_eq!(
        w.database.get_component_center(first.component_id()),
        Ok(Point::new(10, 20)),
        "the contact center should equal its position"
    );
    assert_eq!(
        w.database.get_component_bounding_box(first.component_id()),
        Ok(HardwareBox::new(6, 17, 14, 23)),
        "the contact box should use its stored dimensions"
    );
    assert_eq!(
        w.database
            .get_component_bounding_box_on_layer(first.component_id(), w.metal1),
        Ok(HardwareBox::new(6, 17, 14, 23)),
        "the matching basic layer should return the contact box"
    );
    assert_eq!(
        w.database.get_contacts(w.net),
        Ok(vec![first, second]),
        "contact enumeration should preserve creation order"
    );
    assert_eq!(
        w.database.get_segments(w.net),
        Ok(vec![horizontal.segment_id(), vertical.segment_id()]),
        "segment enumeration should preserve creation order across orientations"
    );
    assert_eq!(
        w.database.get_horizontals(w.net),
        Ok(vec![horizontal]),
        "horizontal enumeration should include horizontal segments only"
    );
    assert_eq!(
        w.database.get_verticals(w.net),
        Ok(vec![vertical]),
        "vertical enumeration should include vertical segments only"
    );
    assert_eq!(
        w.database.get_pads(w.net),
        Ok(vec![pad]),
        "pad enumeration should preserve creation order"
    );
    assert_eq!(
        w.database.get_net_components(w.net),
        Ok(vec![
            first.component_id(),
            second.component_id(),
            horizontal.component_id(),
            vertical.component_id(),
            pad.component_id(),
        ]),
        "generic component enumeration should preserve net insertion order"
    );
}

#[test]
fn component_anchor_queries_follow_transitive_segment_connections() {
    let mut w = world();
    let first = w
        .database
        .create_contact(w.net, w.metal1, 0, 0, 0, 0)
        .expect("first anchor contact should be created");
    let second = w
        .database
        .create_contact(w.net, w.metal1, 20, 0, 0, 0)
        .expect("second anchor contact should be created");
    let horizontal = horizontal_between(
        &mut w.database,
        w.metal1,
        first.component_id(),
        second.component_id(),
    );
    let vertical = w
        .database
        .create_vertical_between(
            (horizontal.component_id(), horizontal.component_id()),
            w.metal1,
            0,
            2,
            0,
            0,
        )
        .expect("vertical segment should anchor on the horizontal");

    let slaves = w
        .database
        .get_slave_components(first.component_id())
        .expect("slave components should be queryable");
    let connex = w
        .database
        .get_connex_components(first.component_id())
        .expect("connected components should be queryable");

    assert_eq!(
        slaves,
        vec![horizontal.component_id(), vertical.component_id()],
        "slave enumeration should walk direct and transitive anchors"
    );
    assert_eq!(
        connex.len(),
        4,
        "the connex query should return each component in the anchor graph once"
    );
    assert!(
        connex.contains(&first.component_id())
            && connex.contains(&second.component_id())
            && connex.contains(&horizontal.component_id())
            && connex.contains(&vertical.component_id()),
        "the connex set should contain both anchors and both segments"
    );
}

#[test]
fn pad_layer_and_translation_updates_component_geometry() {
    let mut w = world();
    let pad: PadId = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(1, 2, 5, 8))
        .expect("pad should be created");

    w.database
        .set_pad_layer(pad, w.metal2)
        .expect("pad layer should be changed");
    w.database
        .translate_pad(pad, 10, -3)
        .expect("pad should be translated");

    assert_eq!(
        w.database.get_component_layer(pad.component_id()),
        Ok(Some(w.metal2)),
        "the component layer should follow the pad layer setter"
    );
    assert_eq!(
        w.database.get_pad_bounding_box(pad),
        Ok(HardwareBox::new(11, -1, 15, 5)),
        "pad translation should move all four bounds"
    );
    assert!(
        w.database
            .get_component_bounding_box_on_layer(pad.component_id(), w.metal1)
            .expect("layer-filtered pad bounds should be available")
            .is_empty(),
        "a nonmatching basic layer should return an empty box"
    );
}

#[test]
fn component_geometry_queries_dispatch_to_pad_bounds() {
    let mut w = world();
    let pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(2, 4, 10, 12))
        .expect("pad should be created");
    let component = pad.component_id();

    assert_eq!(
        w.database.get_component_position(component),
        Ok(Point::new(6, 8)),
        "a pad position should be the center of its box"
    );
    assert_eq!(
        w.database.get_component_center(component),
        Ok(Point::new(6, 8)),
        "a pad center should be the center of its box"
    );
    assert_eq!(
        w.database.get_component_bounding_box(component),
        Ok(HardwareBox::new(2, 4, 10, 12)),
        "a pad component box should match its stored bounds"
    );
    assert_eq!(
        w.database.get_component_contour(component),
        Ok(vec![
            Point::new(2, 4),
            Point::new(2, 12),
            Point::new(10, 12),
            Point::new(10, 4),
        ]),
        "the pad contour should return the four corners in Hurricane order"
    );
}

#[test]
fn pad_translation_overflow_preserves_the_original_box() {
    let mut w = world();
    let pad = w
        .database
        .create_pad(
            w.net,
            w.metal1,
            HardwareBox::new(i64::MAX - 1, 0, i64::MAX, 1),
        )
        .expect("pad near the coordinate limit should be created");

    assert_eq!(
        w.database.translate_pad(pad, 2, 0),
        Err(DatabaseError::ArithmeticOverflow),
        "overflowing pad translation should return an arithmetic error"
    );
    assert_eq!(
        w.database.get_pad_bounding_box(pad),
        Ok(HardwareBox::new(i64::MAX - 1, 0, i64::MAX, 1)),
        "failed translation should leave the pad box unchanged"
    );
}

#[test]
fn destroying_a_pad_invalidates_it_and_its_anchored_segments() {
    let mut w = world();
    let pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(1, 2, 5, 8))
        .expect("pad should be created");
    let horizontal = horizontal_between(
        &mut w.database,
        w.metal1,
        pad.component_id(),
        pad.component_id(),
    );

    w.database
        .destroy_pad(pad)
        .expect("pad and anchored segment should be destroyed");

    assert_eq!(
        w.database.get_pad_bounding_box(pad),
        Err(DatabaseError::InvalidPad),
        "destroyed pad handles should be invalid"
    );
    assert_eq!(
        w.database.get_segment_width(horizontal.segment_id()),
        Err(DatabaseError::InvalidSegment),
        "destroying a pad should invalidate segments anchored on it"
    );
    assert_eq!(
        w.database.get_net_components(w.net),
        Ok(Vec::new()),
        "destroyed anchored components should be removed from the net"
    );
}

#[test]
fn generic_component_translation_moves_contacts_and_pads() {
    let mut w = world();
    let contact = w
        .database
        .create_contact(w.net, w.metal1, 2, 3, 0, 0)
        .expect("contact should be created");
    let pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(0, 0, 4, 4))
        .expect("pad should be created");

    w.database
        .translate_component(contact.component_id(), 5, -2)
        .expect("generic translation should move a contact");
    w.database
        .translate_component(pad.component_id(), 5, -2)
        .expect("generic translation should move a pad");

    assert_eq!(
        w.database.get_contact_position(contact),
        Ok(Point::new(7, 1)),
        "contact translation should update its position"
    );
    assert_eq!(
        w.database.get_pad_bounding_box(pad),
        Ok(HardwareBox::new(5, -2, 9, 2)),
        "generic pad translation should update its bounding box"
    );
}

#[test]
fn pad_mutators_reject_stale_handles_and_foreign_layers() {
    let mut w = world();
    let foreign = world();
    let pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(1, 2, 5, 8))
        .expect("pad should be created");
    w.database
        .destroy_pad(pad)
        .expect("pad should be destroyed before stale-handle checks");

    assert_eq!(
        w.database
            .set_pad_bounding_box(pad, HardwareBox::new(0, 0, 1, 1)),
        Err(DatabaseError::InvalidPad),
        "the box setter should reject a stale pad"
    );
    assert_eq!(
        w.database.set_pad_layer(pad, w.metal2),
        Err(DatabaseError::InvalidPad),
        "the layer setter should reject a stale pad"
    );
    assert_eq!(
        w.database.translate_pad(pad, 1, 1),
        Err(DatabaseError::InvalidPad),
        "the translation method should reject a stale pad"
    );
    assert_eq!(
        w.database.destroy_pad(pad),
        Err(DatabaseError::InvalidPad),
        "the destroy method should reject a stale pad"
    );
    let live_pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(1, 2, 5, 8))
        .expect("a new pad should be created");
    assert_eq!(
        w.database.set_pad_layer(live_pad, foreign.metal1),
        Err(DatabaseError::InvalidBasicLayer),
        "the layer setter should reject a foreign layer handle"
    );
}

#[test]
fn horizontal_and_vertical_handles_convert_to_generic_segments() {
    let mut w = world();
    let horizontal = w
        .database
        .create_horizontal(w.net, w.metal1, 4, 2, 0, 5)
        .expect("horizontal should be created");
    let vertical = w
        .database
        .create_vertical(w.net, w.metal1, 7, 2, 0, 5)
        .expect("vertical should be created");

    assert_eq!(
        horizontal.segment_id(),
        w.database
            .get_horizontals(w.net)
            .expect("horizontal collection should be available")[0]
            .segment_id(),
        "horizontal handles should expose their generic segment handle"
    );
    assert_eq!(
        vertical.segment_id(),
        w.database
            .get_verticals(w.net)
            .expect("vertical collection should be available")[0]
            .segment_id(),
        "vertical handles should expose their generic segment handle"
    );
}

#[test]
fn stale_component_and_foreign_layer_queries_return_typed_errors() {
    let mut w = world();
    let foreign = world();
    let stale = w
        .database
        .create_contact(w.net, w.metal1, 0, 0, 2, 2)
        .expect("contact should be created");
    let live = w
        .database
        .create_contact(w.net, w.metal1, 10, 0, 2, 2)
        .expect("second contact should be created");
    w.database
        .destroy_contact(stale)
        .expect("contact should be destroyed before stale queries");

    assert_eq!(
        w.database.get_component_cell(stale.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database.get_component_position(stale.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database.get_component_bounding_box(stale.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database.get_component_center(stale.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database
            .get_component_bounding_box_on_layer(stale.component_id(), w.metal1),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database
            .get_component_bounding_box_on_layer(live.component_id(), foreign.metal1),
        Err(DatabaseError::InvalidBasicLayer)
    );
}

#[test]
fn library_creation_builds_root_and_child_relationships() {
    let mut database = DataBase::create();
    let root = database
        .create_library(None, "root")
        .expect("root library should be created");
    let child = database
        .create_library(Some(root), "child")
        .expect("child library should be created");

    assert_eq!(
        database.get_root_library(),
        Some(root),
        "root creation should register the root library"
    );
    assert_eq!(
        database.get_libraries(root),
        Ok(vec![child]),
        "child creation should register the child under its parent"
    );
}

#[test]
fn library_creation_rejects_duplicate_names_without_changing_the_tree() {
    let mut database = DataBase::create();
    let root = database
        .create_library(None, "root")
        .expect("root library should be created");
    let child = database
        .create_library(Some(root), "child")
        .expect("child library should be created");

    assert_eq!(
        database.create_library(None, "another"),
        Err(DatabaseError::RootLibraryAlreadyExists),
        "the database should reject a second root library"
    );
    assert_eq!(
        database.create_library(Some(root), "child"),
        Err(DatabaseError::DuplicateLibrary),
        "a parent should reject a duplicate child name"
    );
    assert_eq!(
        database.get_libraries(root),
        Ok(vec![child]),
        "rejected duplicate names should leave the hierarchy unchanged"
    );
}

#[test]
fn library_creation_rejects_foreign_parent_handles() {
    let mut database = DataBase::create();
    let mut foreign_database = DataBase::create();
    let foreign_root = foreign_database
        .create_library(None, "foreign")
        .expect("foreign root should be created");

    assert_eq!(
        database.create_library(Some(foreign_root), "child"),
        Err(DatabaseError::InvalidLibrary),
        "a library from another database should not be accepted as a parent"
    );
    assert_eq!(
        database.get_root_library(),
        None,
        "a rejected foreign parent should not create a root library"
    );
}

#[test]
fn destroy_contact_removes_component_from_net_membership() {
    let mut w = world();
    let contact = w
        .database
        .create_contact(w.net, w.metal1, 0, 0, 2, 2)
        .expect("contact should be created");

    w.database
        .destroy_contact(contact)
        .expect("contact should be destroyed");

    assert_eq!(
        w.database.get_net_components(w.net),
        Ok(Vec::new()),
        "destroying a contact should remove it from its net membership"
    );
    assert_eq!(
        w.database.get_contact_position(contact),
        Err(DatabaseError::InvalidContact),
        "a destroyed contact should no longer be queryable"
    );
}

#[test]
fn direct_anchor_order_and_net_destruction_handle_shared_dependents() {
    let mut w = world();
    let anchor = w
        .database
        .create_contact(w.net, w.metal1, 0, 0, 2, 2)
        .expect("anchor should be created");
    let first = w
        .database
        .create_horizontal_between(
            (anchor.component_id(), anchor.component_id()),
            w.metal1,
            0,
            2,
            0,
            0,
        )
        .expect("first segment should be anchored");
    let second = w
        .database
        .create_horizontal_between(
            (anchor.component_id(), anchor.component_id()),
            w.metal1,
            0,
            2,
            0,
            0,
        )
        .expect("second segment should be anchored");
    assert_eq!(
        w.database
            .get_slave_components(anchor.component_id())
            .expect("anchor dependents should be queryable"),
        vec![first.component_id(), second.component_id()]
    );

    w.database
        .destroy_net(w.net)
        .expect("net destruction should deduplicate dependent component seeds");
    assert_eq!(
        w.database.get_segment_width(first.segment_id()),
        Err(DatabaseError::InvalidSegment)
    );
    assert_eq!(
        w.database.get_segment_width(second.segment_id()),
        Err(DatabaseError::InvalidSegment)
    );
}
