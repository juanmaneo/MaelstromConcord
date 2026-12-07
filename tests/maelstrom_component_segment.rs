use maelstrom_concord::maelstrom::HardwareBox;
use maelstrom_concord::maelstrom::database::{
    BasicLayerId, CellId, ComponentId, ComponentKind, DataBase, DatabaseError, HorizontalId,
    Material, NetId, VerticalId,
};
use maelstrom_concord::maelstrom::point::Point;

struct World {
    database: DataBase,
    cell: CellId,
    net: NetId,
    other_net: NetId,
    metal1: BasicLayerId,
    metal2: BasicLayerId,
}

fn world() -> World {
    let mut database = DataBase::create();
    let root = database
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
        .create_cell(root, "top")
        .expect("cell should be created");
    let net = database
        .create_net(cell, "n1")
        .expect("first net should be created");
    let other_net = database
        .create_net(cell, "n2")
        .expect("second net should be created");
    World {
        database,
        cell,
        net,
        other_net,
        metal1,
        metal2,
    }
}

/// A second database with the same shape, so its handles share indexes with the first one.
fn foreign_world() -> World {
    world()
}

fn contact(world: &mut World, net: impl FnOnce(&World) -> NetId, x: i64, y: i64) -> ComponentId {
    let net = net(world);
    world
        .database
        .create_contact(net, world.metal1, x, y, 0, 0)
        .expect("contact should be created")
        .component_id()
}

fn free_horizontal(
    world: &mut World,
    y: i64,
    width: i64,
    dx_source: i64,
    dx_target: i64,
) -> HorizontalId {
    world
        .database
        .create_horizontal(world.net, world.metal1, y, width, dx_source, dx_target)
        .expect("free horizontal should be created")
}

fn free_vertical(
    world: &mut World,
    x: i64,
    width: i64,
    dy_source: i64,
    dy_target: i64,
) -> VerticalId {
    world
        .database
        .create_vertical(world.net, world.metal1, x, width, dy_source, dy_target)
        .expect("free vertical should be created")
}

macro_rules! assert_rejects {
    ($expected:expr, $message:expr, $($call:expr),+ $(,)?) => {
        $(
            assert_eq!(
                ($call).err(),
                Some($expected),
                "{}: {}",
                $message,
                stringify!($call)
            );
        )+
    };
}

#[test]
fn free_horizontal_stores_its_parameters() {
    let mut w = world();
    let h = free_horizontal(&mut w, 10, 6, 20, 5);
    let s = h.segment_id();
    let db = &w.database;

    assert_eq!(db.get_horizontal_y(h), Ok(10), "y should be stored");
    assert_eq!(
        db.get_horizontal_dx_source(h),
        Ok(20),
        "dxSource should be stored"
    );
    assert_eq!(
        db.get_horizontal_dx_target(h),
        Ok(5),
        "dxTarget should be stored"
    );
    assert_eq!(db.get_segment_width(s), Ok(6), "width should be stored");
    assert_eq!(
        db.get_segment_half_width(s),
        Ok(3),
        "half width should be width / 2"
    );
    assert_eq!(
        db.get_segment_source(s),
        Ok(None),
        "a free segment has no source anchor"
    );
    assert_eq!(
        db.get_segment_target(s),
        Ok(None),
        "a free segment has no target anchor"
    );
    assert_eq!(
        db.get_component_net(h.component_id()),
        Ok(Some(w.net)),
        "the segment should belong to the requested net"
    );
    assert_eq!(
        db.get_component_layer(h.component_id()),
        Ok(Some(w.metal1)),
        "the segment should be on the requested layer"
    );
    assert_eq!(
        db.get_component_kind(h.component_id()),
        Ok(ComponentKind::Horizontal),
        "a horizontal reports its kind"
    );
}

#[test]
fn free_vertical_stores_its_parameters() {
    let mut w = world();
    let v = free_vertical(&mut w, 10, 5, -4, 8);
    let db = &w.database;

    assert_eq!(db.get_vertical_x(v), Ok(10), "x should be stored");
    assert_eq!(
        db.get_vertical_dy_source(v),
        Ok(-4),
        "dySource should be stored"
    );
    assert_eq!(
        db.get_vertical_dy_target(v),
        Ok(8),
        "dyTarget should be stored"
    );
    assert_eq!(
        db.get_segment_half_width(v.segment_id()),
        Ok(2),
        "an odd width halves with truncation"
    );
    assert_eq!(
        db.get_component_kind(v.component_id()),
        Ok(ComponentKind::Vertical),
        "a vertical reports its kind"
    );
}

#[test]
fn zero_width_segments_are_accepted() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 0, 0, 1);

    assert_eq!(
        w.database.get_segment_width(h.segment_id()),
        Ok(0),
        "a zero width is valid"
    );
}

#[test]
fn segment_creation_rejects_negative_widths() {
    let mut w = world();

    assert_rejects!(
        DatabaseError::InvalidGeometry,
        "a negative width must be rejected",
        w.database.create_horizontal(w.net, w.metal1, 0, -1, 0, 1),
        w.database.create_vertical(w.net, w.metal1, 0, -1, 0, 1),
    );
    assert_eq!(
        w.database.get_net_components(w.net),
        Ok(vec![]),
        "a rejected creation must not register a component"
    );
}

#[test]
fn segment_creation_rejects_unusable_nets() {
    let mut w = world();
    let foreign = foreign_world();
    w.database
        .destroy_net(w.other_net)
        .expect("net should be destroyed");

    assert_rejects!(
        DatabaseError::InvalidNet,
        "a destroyed or foreign net must be rejected",
        w.database
            .create_horizontal(w.other_net, w.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical(w.other_net, w.metal1, 0, 1, 0, 1),
        w.database
            .create_horizontal(foreign.net, w.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical(foreign.net, w.metal1, 0, 1, 0, 1),
    );
}

#[test]
fn segment_creation_rejects_foreign_layers() {
    let mut w = world();
    let foreign = foreign_world();

    assert_rejects!(
        DatabaseError::InvalidBasicLayer,
        "a layer of another database must be rejected",
        w.database
            .create_horizontal(w.net, foreign.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical(w.net, foreign.metal1, 0, 1, 0, 1),
    );
}

#[test]
fn segment_creation_rejects_destroyed_databases() {
    let mut w = world();
    let anchor = contact(&mut w, |world| world.net, 0, 0);
    w.database.destroy().expect("database should be destroyed");

    assert_rejects!(
        DatabaseError::Destroyed,
        "a destroyed database must reject creation",
        w.database.create_horizontal(w.net, w.metal1, 0, 1, 0, 1),
        w.database.create_vertical(w.net, w.metal1, 0, 1, 0, 1),
        w.database
            .create_horizontal_between((anchor, anchor), w.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical_between((anchor, anchor), w.metal1, 0, 1, 0, 1),
    );
}

#[test]
fn anchored_segments_join_the_net_of_their_anchors() {
    let mut w = world();
    let a = contact(&mut w, |world| world.other_net, 0, 0);
    let b = contact(&mut w, |world| world.other_net, 10, 10);
    let h = w
        .database
        .create_horizontal_between((a, b), w.metal2, 5, 2, 1, 2)
        .expect("anchored horizontal should be created");
    let v = w
        .database
        .create_vertical_between((a, b), w.metal2, 5, 2, 1, 2)
        .expect("anchored vertical should be created");

    assert_eq!(
        w.database.get_component_net(h.component_id()),
        Ok(Some(w.other_net)),
        "the horizontal takes the net of its anchors"
    );
    assert_eq!(
        w.database.get_component_net(v.component_id()),
        Ok(Some(w.other_net)),
        "the vertical takes the net of its anchors"
    );
    assert_eq!(
        w.database.get_segment_source(h.segment_id()),
        Ok(Some(a)),
        "the source anchor should be stored"
    );
    assert_eq!(
        w.database.get_segment_target(v.segment_id()),
        Ok(Some(b)),
        "the target anchor should be stored"
    );
}

#[test]
fn anchored_creation_rejects_anchors_of_different_nets() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let b = contact(&mut w, |world| world.other_net, 10, 10);

    assert_rejects!(
        DatabaseError::IncompatibleAnchor,
        "anchors in different nets must be rejected",
        w.database
            .create_horizontal_between((a, b), w.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical_between((a, b), w.metal1, 0, 1, 0, 1),
    );
}

#[test]
fn anchored_creation_rejects_unusable_anchors() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let gone = contact(&mut w, |world| world.net, 5, 5);
    w.database
        .destroy_contact(
            w.database
                .get_contacts(w.net)
                .expect("contacts should be listed")[1],
        )
        .expect("contact should be destroyed");
    let mut foreign = foreign_world();
    let outsider = contact(&mut foreign, |world| world.net, 0, 0);

    assert_rejects!(
        DatabaseError::InvalidComponent,
        "a destroyed or foreign anchor must be rejected",
        w.database
            .create_horizontal_between((gone, a), w.metal1, 0, 1, 0, 1),
        w.database
            .create_horizontal_between((a, gone), w.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical_between((outsider, a), w.metal1, 0, 1, 0, 1),
        w.database
            .create_vertical_between((a, outsider), w.metal1, 0, 1, 0, 1),
    );
}

#[test]
fn anchored_creation_rejects_unusable_layers_and_widths() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let foreign = foreign_world();

    assert_rejects!(
        DatabaseError::InvalidBasicLayer,
        "a foreign layer must be rejected",
        w.database
            .create_horizontal_between((a, a), foreign.metal1, 0, 1, 0, 1),
    );
    assert_rejects!(
        DatabaseError::InvalidGeometry,
        "a negative width must be rejected",
        w.database
            .create_vertical_between((a, a), w.metal1, 0, -1, 0, 1),
    );
}

#[test]
fn free_horizontal_endpoints_are_absolute() {
    let mut w = world();
    let h = free_horizontal(&mut w, 7, 2, 3, 9);
    let s = h.segment_id();
    let db = &w.database;

    assert_eq!(
        db.get_segment_source_position(s),
        Ok(Point::new(3, 7)),
        "source point"
    );
    assert_eq!(
        db.get_segment_target_position(s),
        Ok(Point::new(9, 7)),
        "target point"
    );
    assert_eq!(db.get_segment_source_x(s), Ok(3), "source X");
    assert_eq!(db.get_segment_source_y(s), Ok(7), "source Y");
    assert_eq!(db.get_segment_target_x(s), Ok(9), "target X");
    assert_eq!(db.get_segment_target_y(s), Ok(7), "target Y");
}

#[test]
fn free_vertical_endpoints_are_absolute() {
    let mut w = world();
    let v = free_vertical(&mut w, 7, 2, 3, 9);
    let s = v.segment_id();

    assert_eq!(
        w.database.get_segment_source_position(s),
        Ok(Point::new(7, 3)),
        "source point"
    );
    assert_eq!(
        w.database.get_segment_target_position(s),
        Ok(Point::new(7, 9)),
        "target point"
    );
}

#[test]
fn anchored_horizontal_endpoints_follow_their_anchors() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 100, 50);
    let b = contact(&mut w, |world| world.net, 200, 60);
    let h = w
        .database
        .create_horizontal_between((a, b), w.metal1, 7, 2, 3, -4)
        .expect("anchored horizontal should be created");
    let s = h.segment_id();

    assert_eq!(
        w.database.get_segment_source_position(s),
        Ok(Point::new(103, 7)),
        "the source is the anchor X plus dxSource"
    );
    assert_eq!(
        w.database.get_segment_target_position(s),
        Ok(Point::new(196, 7)),
        "the target is the anchor X plus dxTarget"
    );
    assert_eq!(
        w.database.get_segment_length(s),
        Ok(93),
        "length between the ends"
    );

    let contacts = w
        .database
        .get_contacts(w.net)
        .expect("contacts should be listed");
    w.database
        .set_contact_position(contacts[0], Point::new(150, 0))
        .expect("anchor should move");
    assert_eq!(
        w.database.get_segment_source_x(s),
        Ok(153),
        "the source end follows a moved anchor"
    );
}

#[test]
fn anchored_vertical_endpoints_follow_their_anchors() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 100, 50);
    let b = contact(&mut w, |world| world.net, 200, 60);
    let v = w
        .database
        .create_vertical_between((a, b), w.metal1, 9, 2, 3, -4)
        .expect("anchored vertical should be created");
    let s = v.segment_id();

    assert_eq!(
        w.database.get_segment_source_position(s),
        Ok(Point::new(9, 53)),
        "the source is the anchor Y plus dySource"
    );
    assert_eq!(
        w.database.get_segment_target_position(s),
        Ok(Point::new(9, 56)),
        "the target is the anchor Y plus dyTarget"
    );
}

#[test]
fn segments_can_hang_on_other_segments() {
    let mut w = world();
    let base = free_horizontal(&mut w, 40, 2, 0, 10);
    let top = w
        .database
        .create_vertical_between(
            (base.component_id(), base.component_id()),
            w.metal2,
            3,
            2,
            1,
            2,
        )
        .expect("a segment can anchor on a segment");

    assert_eq!(
        w.database.get_segment_source_y(top.segment_id()),
        Ok(41),
        "a segment anchor contributes its Y position"
    );
}

#[test]
fn length_is_the_absolute_distance_between_the_ends() {
    let mut w = world();
    let reversed = free_horizontal(&mut w, 0, 1, 10, 4);
    let upward = free_vertical(&mut w, 0, 1, -5, 5);

    assert_eq!(
        w.database.get_segment_length(reversed.segment_id()),
        Ok(6),
        "a source right of the target still gives a positive length"
    );
    assert_eq!(
        w.database.get_segment_length(upward.segment_id()),
        Ok(10),
        "a vertical length uses Y"
    );
}

#[test]
fn opposite_anchor_returns_the_other_end() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let b = contact(&mut w, |world| world.net, 10, 0);
    let c = contact(&mut w, |world| world.net, 20, 0);
    let h = w
        .database
        .create_horizontal_between((a, b), w.metal1, 0, 1, 0, 0)
        .expect("anchored horizontal should be created");
    let s = h.segment_id();

    assert_eq!(
        w.database.get_segment_opposite_anchor(s, a),
        Ok(Some(b)),
        "the opposite of the source is the target"
    );
    assert_eq!(
        w.database.get_segment_opposite_anchor(s, b),
        Ok(Some(a)),
        "the opposite of the target is the source"
    );
    assert_eq!(
        w.database.get_segment_opposite_anchor(s, c),
        Ok(None),
        "an unrelated component has no opposite"
    );
}

#[test]
fn segment_width_and_layer_can_be_changed() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);
    let s = h.segment_id();

    w.database
        .set_segment_width(s, 8)
        .expect("width should change");
    w.database
        .set_segment_layer(s, w.metal2)
        .expect("layer should change");

    assert_eq!(
        w.database.get_segment_width(s),
        Ok(8),
        "the new width is visible"
    );
    assert_eq!(
        w.database.get_component_layer(h.component_id()),
        Ok(Some(w.metal2)),
        "the new layer is visible"
    );
}

#[test]
fn segment_width_rejects_negative_values() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);

    assert_eq!(
        w.database.set_segment_width(h.segment_id(), -1),
        Err(DatabaseError::InvalidGeometry),
        "a negative width must be rejected"
    );
    assert_eq!(
        w.database.get_segment_width(h.segment_id()),
        Ok(2),
        "a rejected width leaves the segment unchanged"
    );
}

#[test]
fn segment_layer_rejects_foreign_layers() {
    let mut w = world();
    let foreign = foreign_world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);

    assert_eq!(
        w.database.set_segment_layer(h.segment_id(), foreign.metal1),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer must be rejected"
    );
}

#[test]
fn horizontal_and_vertical_setters_update_the_geometry() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);
    let v = free_vertical(&mut w, 0, 2, 0, 1);

    w.database.set_horizontal_y(h, 11).expect("y should change");
    w.database
        .set_horizontal_dx_source(h, 12)
        .expect("dxSource should change");
    w.database
        .set_horizontal_dx_target(h, 13)
        .expect("dxTarget should change");
    w.database.set_vertical_x(v, 21).expect("x should change");
    w.database
        .set_vertical_dy_source(v, 22)
        .expect("dySource should change");
    w.database
        .set_vertical_dy_target(v, 23)
        .expect("dyTarget should change");
    let db = &w.database;

    assert_eq!(
        (
            db.get_horizontal_y(h),
            db.get_horizontal_dx_source(h),
            db.get_horizontal_dx_target(h)
        ),
        (Ok(11), Ok(12), Ok(13)),
        "the horizontal setters should be visible through the getters"
    );
    assert_eq!(
        (
            db.get_vertical_x(v),
            db.get_vertical_dy_source(v),
            db.get_vertical_dy_target(v)
        ),
        (Ok(21), Ok(22), Ok(23)),
        "the vertical setters should be visible through the getters"
    );
}

#[test]
fn invert_swaps_distinct_anchors() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let b = contact(&mut w, |world| world.net, 10, 0);
    let h = w
        .database
        .create_horizontal_between((a, b), w.metal1, 0, 1, 1, 2)
        .expect("anchored horizontal should be created");
    let s = h.segment_id();

    w.database
        .invert_segment(s)
        .expect("segment should be inverted");

    assert_eq!(
        (
            w.database.get_segment_source(s),
            w.database.get_segment_target(s)
        ),
        (Ok(Some(b)), Ok(Some(a))),
        "the anchors should be swapped"
    );
    assert_eq!(
        (
            w.database.get_horizontal_dx_source(h),
            w.database.get_horizontal_dx_target(h)
        ),
        (Ok(1), Ok(2)),
        "the offsets stay in place"
    );
}

#[test]
fn invert_ignores_segments_anchored_twice_on_one_component() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let h = w
        .database
        .create_horizontal_between((a, a), w.metal1, 0, 1, 1, 2)
        .expect("anchored horizontal should be created");

    w.database
        .invert_segment(h.segment_id())
        .expect("inversion should succeed");

    assert_eq!(
        w.database.get_segment_source(h.segment_id()),
        Ok(Some(a)),
        "nothing changes when both ends share an anchor"
    );
}

#[test]
fn invert_ignores_free_segments() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 1, 1, 2);

    w.database
        .invert_segment(h.segment_id())
        .expect("inversion should succeed");

    assert_eq!(
        w.database.get_segment_source(h.segment_id()),
        Ok(None),
        "a free segment has nothing to swap"
    );
}

#[test]
fn translating_a_free_horizontal_slides_its_ends() {
    let mut w = world();
    let h = free_horizontal(&mut w, 10, 2, 1, 5);

    w.database
        .translate_horizontal(h, 3, 4)
        .expect("translation should succeed");

    assert_eq!(
        (
            w.database.get_horizontal_y(h),
            w.database.get_horizontal_dx_source(h),
            w.database.get_horizontal_dx_target(h)
        ),
        (Ok(14), Ok(4), Ok(8)),
        "Y moves by dy and both free ends move by dx"
    );
}

#[test]
fn translating_a_free_vertical_slides_its_ends() {
    let mut w = world();
    let v = free_vertical(&mut w, 10, 2, 1, 5);

    w.database
        .translate_vertical(v, 3, 4)
        .expect("translation should succeed");

    assert_eq!(
        (
            w.database.get_vertical_x(v),
            w.database.get_vertical_dy_source(v),
            w.database.get_vertical_dy_target(v)
        ),
        (Ok(13), Ok(5), Ok(9)),
        "X moves by dx and both free ends move by dy"
    );
}

#[test]
fn translating_an_anchored_segment_keeps_offsets() {
    let mut w = world();
    let a = contact(&mut w, |world| world.net, 0, 0);
    let b = contact(&mut w, |world| world.net, 10, 0);
    let h = w
        .database
        .create_horizontal_between((a, b), w.metal1, 10, 2, 1, 5)
        .expect("anchored horizontal should be created");

    w.database
        .translate_horizontal(h, 3, 4)
        .expect("translation should succeed");

    assert_eq!(
        (
            w.database.get_horizontal_y(h),
            w.database.get_horizontal_dx_source(h),
            w.database.get_horizontal_dx_target(h)
        ),
        (Ok(14), Ok(1), Ok(5)),
        "only Y moves: anchored ends follow their anchors"
    );
}

#[test]
fn translate_component_moves_segments() {
    let mut w = world();
    let h = free_horizontal(&mut w, 10, 2, 1, 5);
    let v = free_vertical(&mut w, 10, 2, 1, 5);

    w.database
        .translate_component(h.component_id(), 1, 2)
        .expect("horizontal should translate");
    w.database
        .translate_component(v.component_id(), 1, 2)
        .expect("vertical should translate");

    assert_eq!(w.database.get_horizontal_y(h), Ok(12), "horizontal Y moved");
    assert_eq!(w.database.get_vertical_x(v), Ok(11), "vertical X moved");
}

#[test]
fn failed_translations_leave_the_segment_untouched() {
    let mut w = world();
    let across = free_horizontal(&mut w, i64::MAX, 2, 0, 1);
    let source = free_horizontal(&mut w, 0, 2, i64::MAX, 1);
    let target = free_horizontal(&mut w, 0, 2, 0, i64::MAX);

    assert_rejects!(
        DatabaseError::ArithmeticOverflow,
        "an overflowing translation must fail",
        w.database.translate_horizontal(across, 0, 1),
        w.database.translate_horizontal(source, 1, 0),
        w.database.translate_horizontal(target, 1, 0),
    );
    assert_eq!(
        (
            w.database.get_horizontal_y(target),
            w.database.get_horizontal_dx_source(target)
        ),
        (Ok(0), Ok(0)),
        "a failed translation must not move any coordinate"
    );
}

#[test]
fn component_geometry_of_a_horizontal() {
    let mut w = world();
    let h = free_horizontal(&mut w, 10, 6, 20, 5);
    let c = h.component_id();
    let db = &w.database;

    assert_eq!(
        db.get_component_position(c),
        Ok(Point::new(0, 10)),
        "free X is 0, like Hurricane"
    );
    assert_eq!(db.get_component_x(c), Ok(0), "X");
    assert_eq!(db.get_component_y(c), Ok(10), "Y");
    assert_eq!(db.get_component_center(c), Ok(Point::new(12, 10)), "center");
    assert_eq!(
        db.get_component_bounding_box(c),
        Ok(HardwareBox::new(5, 7, 20, 13)),
        "the box spans the ends and is inflated by half the width across"
    );
    assert_eq!(
        db.get_component_contour(c),
        Ok(vec![
            Point::new(5, 7),
            Point::new(5, 13),
            Point::new(20, 13),
            Point::new(20, 7)
        ]),
        "contour order is BL, TL, TR, BR"
    );
}

#[test]
fn component_geometry_of_a_vertical() {
    let mut w = world();
    let v = free_vertical(&mut w, 10, 6, 2, 31);
    let c = v.component_id();
    let db = &w.database;

    assert_eq!(
        db.get_component_position(c),
        Ok(Point::new(10, 0)),
        "free Y is 0, like Hurricane"
    );
    assert_eq!(
        db.get_component_center(c),
        Ok(Point::new(10, 16)),
        "center truncates"
    );
    assert_eq!(
        db.get_component_bounding_box(c),
        Ok(HardwareBox::new(7, 2, 13, 31)),
        "the box is inflated by half the width across"
    );
}

#[test]
fn bounding_box_on_layer_is_empty_on_other_layers() {
    let mut w = world();
    let h = free_horizontal(&mut w, 10, 6, 20, 5);
    let c = h.component_id();

    assert_eq!(
        w.database.get_component_bounding_box_on_layer(c, w.metal1),
        Ok(HardwareBox::new(5, 7, 20, 13)),
        "the layer of the segment gives its box"
    );
    assert!(
        w.database
            .get_component_bounding_box_on_layer(c, w.metal2)
            .expect("bounding box query should succeed")
            .is_empty(),
        "another layer gives an empty box"
    );
}

#[test]
fn geometry_queries_report_overflow() {
    let mut w = world();
    let far = contact(&mut w, |world| world.net, i64::MAX, 0);
    let anchored = w
        .database
        .create_horizontal_between((far, far), w.metal1, 0, 2, 1, 1)
        .expect("anchored horizontal should be created");
    let center = free_horizontal(&mut w, 0, 2, i64::MAX, i64::MAX);
    let wide = free_horizontal(&mut w, i64::MAX, 4, 0, 1);
    let sub = free_horizontal(&mut w, 0, 2, i64::MIN, i64::MAX);
    let abs = free_horizontal(&mut w, 0, 2, -1, i64::MAX);
    let db = &w.database;

    assert_rejects!(
        DatabaseError::ArithmeticOverflow,
        "an unrepresentable coordinate must be reported",
        db.get_segment_source_position(anchored.segment_id()),
        db.get_segment_target_position(anchored.segment_id()),
        db.get_segment_length(anchored.segment_id()),
        db.get_segment_length(sub.segment_id()),
        db.get_segment_length(abs.segment_id()),
        db.get_component_center(center.component_id()),
        db.get_component_bounding_box(wide.component_id()),
        db.get_component_bounding_box(anchored.component_id()),
    );
}

#[test]
fn destroying_a_segment_removes_it_and_its_dependents() {
    let mut w = world();
    let base = free_horizontal(&mut w, 0, 2, 0, 10);
    let hanging = w
        .database
        .create_vertical_between(
            (base.component_id(), base.component_id()),
            w.metal2,
            0,
            2,
            0,
            1,
        )
        .expect("dependent vertical should be created");
    let keeper = free_vertical(&mut w, 5, 2, 0, 1);

    w.database
        .destroy_segment(base.segment_id())
        .expect("segment should be destroyed");

    assert_eq!(
        w.database.get_net_components(w.net),
        Ok(vec![keeper.component_id()]),
        "the segment and the segment anchored on it leave the net"
    );
    assert_rejects!(
        DatabaseError::InvalidSegment,
        "destroyed segments must be invalid",
        w.database.get_segment_width(base.segment_id()),
        w.database.get_segment_width(hanging.segment_id()),
        w.database.destroy_segment(base.segment_id()),
    );
}

#[test]
fn destroyed_horizontal_handles_are_rejected() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);
    w.database
        .destroy_segment(h.segment_id())
        .expect("segment should be destroyed");
    let db = &mut w.database;

    assert_rejects!(
        DatabaseError::InvalidHorizontal,
        "a destroyed horizontal handle must be rejected",
        db.get_horizontal_y(h),
        db.get_horizontal_dx_source(h),
        db.get_horizontal_dx_target(h),
        db.set_horizontal_y(h, 0),
        db.set_horizontal_dx_source(h, 0),
        db.set_horizontal_dx_target(h, 0),
        db.translate_horizontal(h, 0, 0),
    );
}

#[test]
fn destroyed_vertical_handles_are_rejected() {
    let mut w = world();
    let v = free_vertical(&mut w, 0, 2, 0, 1);
    w.database
        .destroy_segment(v.segment_id())
        .expect("segment should be destroyed");
    let db = &mut w.database;

    assert_rejects!(
        DatabaseError::InvalidVertical,
        "a destroyed vertical handle must be rejected",
        db.get_vertical_x(v),
        db.get_vertical_dy_source(v),
        db.get_vertical_dy_target(v),
        db.set_vertical_x(v, 0),
        db.set_vertical_dy_source(v, 0),
        db.set_vertical_dy_target(v, 0),
        db.translate_vertical(v, 0, 0),
    );
}

#[test]
fn destroyed_segment_handles_are_rejected_everywhere() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);
    let s = h.segment_id();
    let anchor = contact(&mut w, |world| world.net, 0, 0);
    w.database
        .destroy_segment(s)
        .expect("segment should be destroyed");
    let db = &mut w.database;

    assert_rejects!(
        DatabaseError::InvalidSegment,
        "a destroyed segment handle must be rejected",
        db.get_segment_width(s),
        db.get_segment_half_width(s),
        db.get_segment_source(s),
        db.get_segment_target(s),
        db.get_segment_opposite_anchor(s, anchor),
        db.get_segment_source_position(s),
        db.get_segment_target_position(s),
        db.get_segment_source_x(s),
        db.get_segment_source_y(s),
        db.get_segment_target_x(s),
        db.get_segment_target_y(s),
        db.get_segment_length(s),
        db.set_segment_width(s, 1),
        db.set_segment_layer(s, w.metal2),
        db.invert_segment(s),
    );
    assert_rejects!(
        DatabaseError::InvalidComponent,
        "the generic component API must reject a destroyed segment",
        db.get_component_net(h.component_id()),
        db.get_component_kind(h.component_id()),
        db.get_component_position(h.component_id()),
        db.get_component_bounding_box(h.component_id()),
        db.translate_component(h.component_id(), 0, 0),
    );
}

#[test]
fn foreign_segment_handles_are_rejected() {
    let mut w = world();
    let mut foreign = foreign_world();
    let h = free_horizontal(&mut foreign, 0, 2, 0, 1);
    let v = free_vertical(&mut foreign, 0, 2, 0, 1);
    let own = free_horizontal(&mut w, 0, 2, 0, 1);

    assert_rejects!(
        DatabaseError::InvalidSegment,
        "a segment of another database must be rejected",
        w.database.get_segment_width(h.segment_id()),
        w.database.invert_segment(h.segment_id()),
    );
    assert_rejects!(
        DatabaseError::InvalidHorizontal,
        "a horizontal of another database must be rejected",
        w.database.get_horizontal_y(h),
        w.database.set_horizontal_y(h, 1),
    );
    assert_rejects!(
        DatabaseError::InvalidVertical,
        "a vertical of another database must be rejected",
        w.database.get_vertical_x(v),
        w.database.set_vertical_x(v, 1),
    );
    assert_eq!(
        w.database.get_horizontal_y(own),
        Ok(0),
        "the own segment with the same index stays usable"
    );
}

#[test]
fn destroyed_databases_reject_segment_operations() {
    let mut w = world();
    let h = free_horizontal(&mut w, 0, 2, 0, 1);
    let v = free_vertical(&mut w, 0, 2, 0, 1);
    let s = h.segment_id();
    let anchor = contact(&mut w, |world| world.net, 0, 0);
    w.database.destroy().expect("database should be destroyed");
    let db = &mut w.database;

    assert_rejects!(
        DatabaseError::Destroyed,
        "a destroyed database must reject segment operations",
        db.get_segment_width(s),
        db.get_segment_opposite_anchor(s, anchor),
        db.get_segment_length(s),
        db.set_segment_width(s, 1),
        db.set_segment_layer(s, w.metal1),
        db.invert_segment(s),
        db.destroy_segment(s),
        db.get_horizontal_y(h),
        db.set_horizontal_y(h, 1),
        db.translate_horizontal(h, 1, 1),
        db.get_vertical_x(v),
        db.set_vertical_x(v, 1),
        db.translate_vertical(v, 1, 1),
    );
}

#[test]
fn pad_creation_rejects_an_empty_box() {
    let mut w = world();

    assert_eq!(
        w.database
            .create_pad(w.net, w.metal1, HardwareBox::empty())
            .err(),
        Some(DatabaseError::InvalidGeometry),
        "Pad creation rejects an empty box"
    );
}

#[test]
fn pad_setter_allows_replacing_a_nonempty_box_with_an_empty_box() {
    let mut w = world();
    let pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(1, 2, 3, 4))
        .expect("pad should be created");

    w.database
        .set_pad_bounding_box(pad, HardwareBox::empty())
        .expect("a nonempty pad should accept an empty replacement box");

    assert!(
        w.database
            .get_pad_bounding_box(pad)
            .expect("pad box should be readable")
            .is_empty(),
        "the setter should preserve the empty replacement"
    );
}

#[test]
fn pad_setter_rejects_an_update_after_the_box_is_empty() {
    let mut w = world();
    let pad = w
        .database
        .create_pad(w.net, w.metal1, HardwareBox::new(1, 2, 3, 4))
        .expect("pad should be created");
    w.database
        .set_pad_bounding_box(pad, HardwareBox::empty())
        .expect("the first replacement should make the box empty");

    assert_eq!(
        w.database
            .set_pad_bounding_box(pad, HardwareBox::new(5, 6, 7, 8)),
        Err(DatabaseError::InvalidGeometry),
        "an already-empty Pad cannot be assigned another box"
    );
}

#[test]
fn net_bounding_box_covers_every_segment() {
    let mut w = world();
    free_horizontal(&mut w, 10, 6, 20, 5);
    free_vertical(&mut w, 40, 4, 0, 50);

    assert_eq!(
        w.database.get_net_bounding_box(w.net),
        Ok(HardwareBox::new(5, 0, 42, 50)),
        "the net box is the union of the segment boxes"
    );
    assert_eq!(
        w.database.get_bounding_box(w.cell),
        Ok(HardwareBox::new(5, 0, 42, 50)),
        "the cell box includes the segments of its nets"
    );
}
