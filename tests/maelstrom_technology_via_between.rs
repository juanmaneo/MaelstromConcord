use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn via_between_basic_layers_returns_same_layer_or_no_composite() {
    let mut db = DataBase::create();
    let tech = db.create_technology("tech").expect("technology");
    let lower = db
        .create_basic_layer(tech, "lower", Material::Metal, 0, 0)
        .expect("lower");
    let cut = db
        .create_basic_layer(tech, "cut", Material::Cut, 0, 0)
        .expect("cut");
    let upper = db
        .create_basic_layer(tech, "upper", Material::Metal, 0, 0)
        .expect("upper");
    assert_eq!(db.get_via_between(tech, lower, lower), Ok(Some(lower)));
    assert_eq!(db.get_via_between(tech, cut, cut), Ok(Some(cut)));
    assert_eq!(db.get_via_between(tech, lower, upper), Ok(None));
    assert_eq!(db.get_via_between(tech, upper, lower), Ok(None));
    assert_eq!(db.get_via_between(tech, lower, cut), Ok(None));
}

#[test]
fn via_between_rejects_invalid_handles() {
    let mut db = DataBase::create();
    let tech = db.create_technology("tech").expect("technology");
    let layer = db
        .create_basic_layer(tech, "layer", Material::Metal, 0, 0)
        .expect("layer");
    let mut other = DataBase::create();
    let foreign_tech = other.create_technology("other").expect("technology");
    let foreign_layer = other
        .create_basic_layer(foreign_tech, "foreign", Material::Metal, 0, 0)
        .expect("layer");
    assert_eq!(
        db.get_via_between(foreign_tech, layer, layer),
        Err(DatabaseError::InvalidTechnology)
    );
    assert_eq!(
        db.get_via_between(tech, layer, foreign_layer),
        Err(DatabaseError::InvalidBasicLayer)
    );
    assert_eq!(
        db.get_via_between(tech, foreign_layer, layer),
        Err(DatabaseError::InvalidBasicLayer)
    );
    db.destroy_basic_layer(layer).expect("destroy layer");
    assert_eq!(
        db.get_via_between(tech, layer, layer),
        Err(DatabaseError::InvalidBasicLayer)
    );
    db.destroy_technology(tech).expect("destroy technology");
    assert_eq!(
        db.get_via_between(tech, layer, layer),
        Err(DatabaseError::InvalidTechnology)
    );
    db.destroy().expect("destroy database");
    assert_eq!(
        db.get_via_between(tech, layer, layer),
        Err(DatabaseError::Destroyed)
    );
}
