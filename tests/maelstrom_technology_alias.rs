use maelstrom_concord::maelstrom::database::{
    BasicLayerId, DataBase, DatabaseError, Material, TechnologyId,
};

fn database_with_metal() -> (DataBase, TechnologyId, BasicLayerId) {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let layer = db
        .create_basic_layer(tech, "metal", Material::Metal, 1, 1)
        .expect("basic layer should be created");
    (db, tech, layer)
}

#[test]
fn alias_resolves_to_layer_and_chains_through_aliases() {
    let (mut db, tech, layer) = database_with_metal();
    assert_eq!(
        db.add_layer_alias(tech, "metal", "alias"),
        Ok(true),
        "an alias of an existing layer should be added"
    );
    assert_eq!(
        db.add_layer_alias(tech, "alias", "second"),
        Ok(true),
        "an alias of an alias should be added"
    );
    assert_eq!(
        db.get_basic_layer(tech, "alias"),
        Ok(Some(layer)),
        "the alias should resolve to the layer"
    );
    assert_eq!(
        db.get_basic_layer(tech, "second"),
        Ok(Some(layer)),
        "the chained alias should resolve to the layer"
    );
}

#[test]
fn alias_is_refused_for_missing_reference_or_taken_name() {
    let (mut db, tech, layer) = database_with_metal();
    assert_eq!(
        db.add_layer_alias(tech, "missing", "alias"),
        Ok(false),
        "an unknown reference should be refused"
    );
    assert_eq!(
        db.get_basic_layer(tech, "alias"),
        Ok(None),
        "a refused alias should not resolve"
    );
    assert_eq!(db.add_layer_alias(tech, "metal", "alias"), Ok(true));
    assert_eq!(
        db.add_layer_alias(tech, "metal", "alias"),
        Ok(false),
        "a duplicate alias should be refused"
    );
    assert_eq!(
        db.add_layer_alias(tech, "metal", "metal"),
        Ok(false),
        "an alias equal to a layer name should be refused"
    );
    assert_eq!(db.get_basic_layer(tech, "metal"), Ok(Some(layer)));
}

#[test]
fn alias_reserves_its_name_against_layer_creation_and_rename() {
    let (mut db, tech, layer) = database_with_metal();
    db.add_layer_alias(tech, "metal", "alias")
        .expect("alias should be added");
    assert_eq!(
        db.create_basic_layer(tech, "alias", Material::Metal, 1, 1),
        Err(DatabaseError::DuplicateBasicLayer),
        "creating a layer named like an alias should be refused"
    );
    assert_eq!(
        db.set_basic_layer_name(layer, "alias"),
        Err(DatabaseError::DuplicateBasicLayer),
        "renaming a layer to an alias name should be refused"
    );
}

#[test]
fn alias_survives_rename_and_is_dropped_with_its_layer() {
    let (mut db, tech, layer) = database_with_metal();
    db.add_layer_alias(tech, "metal", "alias")
        .expect("alias should be added");
    db.set_basic_layer_name(layer, "renamed")
        .expect("layer should be renamed");
    assert_eq!(
        db.get_basic_layer(tech, "alias"),
        Ok(Some(layer)),
        "the alias should follow the renamed layer"
    );
    db.destroy_basic_layer(layer)
        .expect("layer should be destroyed");
    assert_eq!(
        db.get_basic_layer(tech, "alias"),
        Ok(None),
        "the alias should not outlive its layer"
    );
    assert_eq!(
        db.add_layer_alias(tech, "alias", "third"),
        Ok(false),
        "a dropped alias should not be usable as a reference"
    );
}

#[test]
fn alias_rejects_foreign_stale_and_destroyed_handles() {
    let mut db = DataBase::create();
    let mut other = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let foreign = other
        .create_technology("other")
        .expect("foreign technology should be created");
    assert_eq!(
        db.add_layer_alias(foreign, "a", "b"),
        Err(DatabaseError::InvalidTechnology),
        "a foreign technology should be rejected"
    );
    db.destroy_technology(tech)
        .expect("technology should be destroyed");
    assert_eq!(
        db.add_layer_alias(tech, "a", "b"),
        Err(DatabaseError::InvalidTechnology),
        "a stale technology should be rejected"
    );
    db.destroy().expect("database should be destroyed");
    assert_eq!(
        db.add_layer_alias(tech, "a", "b"),
        Err(DatabaseError::Destroyed),
        "a destroyed database should be rejected"
    );
}
