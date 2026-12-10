use maelstrom_concord::maelstrom::database::{
    BasicLayerId, CellId, ComponentId, DataBase, DatabaseError, Material, NetId, PlugId,
};

struct World {
    database: DataBase,
    cell: CellId,
    master_cell: CellId,
    layer: BasicLayerId,
    external: NetId,
    internal: NetId,
    port: NetId,
}

fn world() -> World {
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
    let cell = database
        .create_cell(library, "top")
        .expect("owner cell should be created");
    let master_cell = database
        .create_cell(library, "master")
        .expect("master cell should be created");
    let external = database
        .create_net(cell, "external")
        .expect("external net should be created");
    database
        .set_net_external(external, true)
        .expect("external net should become external");
    let internal = database
        .create_net(cell, "internal")
        .expect("internal net should be created");
    let port = database
        .create_net(master_cell, "port")
        .expect("master port should be created");
    database
        .set_net_external(port, true)
        .expect("master port should become external");
    World {
        database,
        cell,
        master_cell,
        layer,
        external,
        internal,
        port,
    }
}

fn contact_on(database: &mut DataBase, layer: BasicLayerId, net: NetId, x: i64) -> ComponentId {
    database
        .create_contact(net, layer, x, 0, 2, 2)
        .expect("contact should be created")
        .component_id()
}

fn plug_on_port(w: &mut World, name: &str) -> PlugId {
    let instance = w
        .database
        .create_instance(w.cell, name, w.master_cell)
        .expect("instance should be created");
    w.database
        .get_instance_plug(instance, w.port)
        .expect("instance plug lookup should succeed")
        .expect("external master port should have a plug")
}

#[test]
fn is_external_component_tracks_marks_and_net_externality() {
    let mut w = world();
    let contact = contact_on(&mut w.database, w.layer, w.external, 0);
    assert_eq!(w.database.is_external_component(contact), Ok(false));
    w.database
        .set_external_component(contact, true)
        .expect("contact should be marked");
    assert_eq!(w.database.is_external_component(contact), Ok(true));
    w.database
        .set_net_external(w.external, false)
        .expect("net should become internal");
    assert_eq!(w.database.is_external_component(contact), Ok(false));
    w.database
        .set_net_external(w.external, true)
        .expect("net should become external again");
    assert_eq!(w.database.is_external_component(contact), Ok(true));
    w.database
        .set_external_component(contact, false)
        .expect("contact should be unmarked");
    assert_eq!(w.database.is_external_component(contact), Ok(false));
    let internal = contact_on(&mut w.database, w.layer, w.internal, 0);
    assert_eq!(w.database.is_external_component(internal), Ok(false));
}

#[test]
fn is_external_component_validates_handles_and_detached_plugs() {
    let mut w = world();
    let plug = plug_on_port(&mut w, "query");
    assert_eq!(
        w.database.is_external_component(plug.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    w.database
        .set_plug_net(plug, Some(w.external))
        .expect("plug should attach to the external net");
    w.database
        .set_external_component(plug.component_id(), true)
        .expect("attached plug should be marked");
    w.database
        .set_plug_net(plug, None)
        .expect("plug should detach");
    assert_eq!(
        w.database.is_external_component(plug.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    w.database
        .set_plug_net(plug, Some(w.external))
        .expect("plug should reattach");
    assert_eq!(
        w.database.is_external_component(plug.component_id()),
        Ok(true)
    );

    let mut other = world();
    let foreign = contact_on(&mut other.database, other.layer, other.external, 0);
    assert_eq!(
        w.database.is_external_component(foreign),
        Err(DatabaseError::InvalidComponent)
    );
    let contact = w
        .database
        .create_contact(w.external, w.layer, 0, 0, 2, 2)
        .expect("contact should be created");
    w.database
        .destroy_contact(contact)
        .expect("contact should be destroyed");
    assert_eq!(
        w.database.is_external_component(contact.component_id()),
        Err(DatabaseError::InvalidComponent)
    );
    w.database.destroy().expect("database should be destroyed");
    assert_eq!(
        w.database.is_external_component(plug.component_id()),
        Err(DatabaseError::Destroyed)
    );
}

#[test]
fn external_net_without_marks_has_no_external_components() {
    let w = world();
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(Vec::new())
    );
}

#[test]
fn marks_are_listed_in_net_order_and_repeated_marks_are_idempotent() {
    let mut w = world();
    let first = contact_on(&mut w.database, w.layer, w.external, 0);
    let second = contact_on(&mut w.database, w.layer, w.external, 10);
    w.database
        .set_external_component(second, true)
        .expect("second contact should be marked");
    w.database
        .set_external_component(first, true)
        .expect("first contact should be marked");
    w.database
        .set_external_component(second, true)
        .expect("repeated mark should succeed");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(vec![first, second])
    );
}

#[test]
fn clearing_a_mark_removes_the_component_and_repeated_clears_succeed() {
    let mut w = world();
    let first = contact_on(&mut w.database, w.layer, w.external, 0);
    let second = contact_on(&mut w.database, w.layer, w.external, 10);
    w.database
        .set_external_component(first, true)
        .expect("first contact should be marked");
    w.database
        .set_external_component(second, true)
        .expect("second contact should be marked");
    w.database
        .set_external_component(first, false)
        .expect("first contact should be unmarked");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(vec![second])
    );
    w.database
        .set_external_component(first, false)
        .expect("clearing an unmarked component should succeed");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(vec![second])
    );
}

#[test]
fn internal_net_rejects_marks_and_queries_without_storing_the_mark() {
    let mut w = world();
    let contact = contact_on(&mut w.database, w.layer, w.internal, 0);
    assert_eq!(
        w.database.set_external_component(contact, true),
        Err(DatabaseError::NotExternalNet)
    );
    assert_eq!(
        w.database.get_net_external_components(w.internal),
        Err(DatabaseError::NotExternalNet)
    );
    w.database
        .set_net_external(w.internal, true)
        .expect("internal net should become external");
    assert_eq!(
        w.database.get_net_external_components(w.internal),
        Ok(Vec::new())
    );
}

#[test]
fn component_detached_from_every_net_cannot_be_marked() {
    let mut w = world();
    let plug = plug_on_port(&mut w, "u0");
    assert_eq!(
        w.database.set_external_component(plug.component_id(), true),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(Vec::new())
    );
}

#[test]
fn detaching_a_marked_plug_drops_it_and_clearing_while_detached_is_kept() {
    let mut w = world();
    let plug = plug_on_port(&mut w, "u0");
    w.database
        .set_plug_net(plug, Some(w.external))
        .expect("plug should attach to the external net");
    w.database
        .set_external_component(plug.component_id(), true)
        .expect("attached plug should be marked");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(vec![plug.component_id()])
    );

    w.database
        .set_plug_net(plug, None)
        .expect("plug should detach");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(Vec::new())
    );
    w.database
        .set_external_component(plug.component_id(), false)
        .expect("detached plug should be unmarked");
    w.database
        .set_plug_net(plug, Some(w.external))
        .expect("plug should reattach to the external net");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(Vec::new())
    );
}

#[test]
fn reattaching_a_marked_plug_without_clearing_restores_it() {
    let mut w = world();
    let plug = plug_on_port(&mut w, "u0");
    w.database
        .set_plug_net(plug, Some(w.external))
        .expect("plug should attach to the external net");
    w.database
        .set_external_component(plug.component_id(), true)
        .expect("attached plug should be marked");
    w.database
        .set_plug_net(plug, None)
        .expect("plug should detach");
    w.database
        .set_plug_net(plug, Some(w.external))
        .expect("plug should reattach to the external net");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(vec![plug.component_id()])
    );
}

#[test]
fn destroyed_marked_component_leaves_the_external_components() {
    let mut w = world();
    let first = w
        .database
        .create_contact(w.external, w.layer, 0, 0, 2, 2)
        .expect("first contact should be created");
    let second = contact_on(&mut w.database, w.layer, w.external, 10);
    w.database
        .set_external_component(first.component_id(), true)
        .expect("first contact should be marked");
    w.database
        .set_external_component(second, true)
        .expect("second contact should be marked");
    w.database
        .destroy_contact(first)
        .expect("first contact should be destroyed");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Ok(vec![second])
    );
    assert_eq!(
        w.database
            .set_external_component(first.component_id(), true),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database
            .set_external_component(first.component_id(), false),
        Err(DatabaseError::InvalidComponent)
    );
}

#[test]
fn destroying_an_external_net_invalidates_its_external_components() {
    let mut w = world();
    let contact = contact_on(&mut w.database, w.layer, w.external, 0);
    w.database
        .set_external_component(contact, true)
        .expect("contact should be marked");
    w.database
        .destroy_net(w.external)
        .expect("external net should be destroyed");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Err(DatabaseError::InvalidNet)
    );
    assert_eq!(
        w.database.set_external_component(contact, false),
        Err(DatabaseError::InvalidComponent)
    );
}

#[test]
fn foreign_handles_are_rejected() {
    let mut w = world();
    let mut other = DataBase::create();
    let library = other
        .create_library(None, "root")
        .expect("foreign root library should be created");
    let technology = other
        .create_technology("foreign")
        .expect("foreign technology should be created");
    let layer = other
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("foreign metal layer should be created");
    let cell = other
        .create_cell(library, "top")
        .expect("foreign cell should be created");
    let foreign_net = other
        .create_net(cell, "net")
        .expect("foreign net should be created");
    let foreign_contact = contact_on(&mut other, layer, foreign_net, 0);
    assert_eq!(
        w.database.set_external_component(foreign_contact, true),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database.set_external_component(foreign_contact, false),
        Err(DatabaseError::InvalidComponent)
    );
    assert_eq!(
        w.database.get_net_external_components(foreign_net),
        Err(DatabaseError::InvalidNet)
    );
}

#[test]
fn destroyed_database_rejects_external_component_queries() {
    let mut w = world();
    let contact = contact_on(&mut w.database, w.layer, w.external, 0);
    w.database.destroy().expect("database should be destroyed");
    assert_eq!(
        w.database.get_net_external_components(w.external),
        Err(DatabaseError::Destroyed)
    );
    assert_eq!(
        w.database.set_external_component(contact, true),
        Err(DatabaseError::Destroyed)
    );
    assert_eq!(
        w.database.set_external_component(contact, false),
        Err(DatabaseError::Destroyed)
    );
}
