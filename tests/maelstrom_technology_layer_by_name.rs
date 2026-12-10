use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn get_layer_resolves_real_names_then_aliases_and_misses_return_none() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let metal = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    assert_eq!(
        db.get_layer(tech, "metal1"),
        Ok(Some(metal)),
        "a real layer name should resolve to its layer"
    );
    assert_eq!(
        db.add_layer_alias(tech, "metal1", "m1"),
        Ok(true),
        "the alias should be added"
    );
    assert_eq!(
        db.get_layer(tech, "m1"),
        Ok(Some(metal)),
        "an alias should resolve to the referenced layer"
    );
    assert_eq!(
        db.get_layer(tech, "missing"),
        Ok(None),
        "an unknown name should return none"
    );
    assert_eq!(
        db.get_layer(tech, ""),
        Ok(None),
        "the empty name should return none"
    );
}

#[test]
fn get_layer_agrees_with_get_basic_layer_and_follows_destruction() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let layer = db
        .create_basic_layer(tech, "poly", Material::Poly, 0, 0)
        .expect("poly should be created");
    db.add_layer_alias(tech, "poly", "gate")
        .expect("alias should be added");
    for name in ["poly", "gate", "other"] {
        assert_eq!(
            db.get_layer(tech, name),
            db.get_basic_layer(tech, name),
            "get_layer should agree with get_basic_layer for {name}"
        );
    }
    db.destroy_basic_layer(layer)
        .expect("poly should be destroyed");
    assert_eq!(db.get_layer(tech, "poly"), Ok(None));
    assert_eq!(
        db.get_layer(tech, "gate"),
        Ok(None),
        "an alias should be dropped with its destroyed layer"
    );
}

#[test]
fn get_layer_rejects_invalid_technology_and_destroyed_database() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let mut other = DataBase::create();
    let foreign = other
        .create_technology("other")
        .expect("foreign technology should be created");
    assert_eq!(
        db.get_layer(foreign, "any"),
        Err(DatabaseError::InvalidTechnology),
        "a foreign technology should be rejected"
    );
    db.destroy_technology(tech)
        .expect("technology should be destroyed");
    assert_eq!(
        db.get_layer(tech, "any"),
        Err(DatabaseError::InvalidTechnology),
        "a stale technology should be rejected"
    );
    db.destroy().expect("database should be destroyed");
    assert_eq!(
        db.get_layer(tech, "any"),
        Err(DatabaseError::Destroyed),
        "a destroyed database should be rejected"
    );
}

#[test]
fn get_layer_follows_chained_and_empty_aliases() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let metal = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    assert_eq!(db.add_layer_alias(tech, "metal1", "m1"), Ok(true));
    assert_eq!(
        db.add_layer_alias(tech, "m1", "first"),
        Ok(true),
        "an alias of an alias should be accepted"
    );
    assert_eq!(
        db.get_layer(tech, "first"),
        Ok(Some(metal)),
        "a chained alias should resolve to the original layer"
    );
    assert_eq!(
        db.add_layer_alias(tech, "metal1", ""),
        Ok(true),
        "upstream accepts the empty alias because getLayer of it is null"
    );
    assert_eq!(
        db.get_layer(tech, ""),
        Ok(Some(metal)),
        "the empty alias should then resolve to its layer"
    );
}
