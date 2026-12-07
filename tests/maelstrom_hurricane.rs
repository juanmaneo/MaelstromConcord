use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn technology_basic_layers_are_returned_in_creation_order() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let first = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("first basic layer should be created");
    let second = database
        .create_basic_layer(technology, "cut1", Material::Cut, 2, 3)
        .expect("second basic layer should be created");

    assert_eq!(
        database.get_basic_layers(technology),
        Ok(vec![first, second]),
        "basic layer enumeration should preserve creation order"
    );
}

#[test]
fn technology_basic_layer_enumeration_rejects_foreign_handles() {
    let database = DataBase::create();
    let mut other_database = DataBase::create();
    let foreign_technology = other_database
        .create_technology("foreign")
        .expect("foreign technology should be created");

    assert_eq!(
        database.get_basic_layers(foreign_technology),
        Err(DatabaseError::InvalidTechnology),
        "a technology owned by another database should be rejected"
    );
}

#[test]
fn technology_basic_layer_enumeration_rejects_destroyed_technology_handles() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    database
        .destroy_technology(technology)
        .expect("technology should be destroyed");

    assert_eq!(
        database.get_basic_layers(technology),
        Err(DatabaseError::InvalidTechnology),
        "a destroyed technology handle should be rejected"
    );
}

#[test]
fn technology_basic_layer_enumeration_rejects_destroyed_databases() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    database.destroy().expect("database should be destroyed");

    assert_eq!(
        database.get_basic_layers(technology),
        Err(DatabaseError::Destroyed),
        "enumeration on a destroyed database should fail"
    );
}

#[test]
fn technology_is_metal_classifies_basic_layers_by_material() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let metal = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("metal layer should be created");
    let cut = database
        .create_basic_layer(technology, "cut1", Material::Cut, 1, 2)
        .expect("cut layer should be created");

    assert_eq!(
        database.is_metal(technology, metal),
        Ok(true),
        "a metal basic layer should be classified as metal"
    );
    assert_eq!(
        database.is_metal(technology, cut),
        Ok(false),
        "a cut basic layer should not be classified as metal"
    );
}

#[test]
fn technology_is_metal_rejects_foreign_technology_and_layer_handles() {
    let mut database = DataBase::create();
    let mut other_database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let foreign_technology = other_database
        .create_technology("foreign process")
        .expect("foreign technology should be created");
    let foreign_layer = other_database
        .create_basic_layer(foreign_technology, "metal1", Material::Metal, 1, 2)
        .expect("foreign layer should be created");

    assert_eq!(
        database.is_metal(foreign_technology, foreign_layer),
        Err(DatabaseError::InvalidTechnology),
        "a foreign technology should be rejected"
    );
    assert_eq!(
        database.is_metal(technology, foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign basic layer should be rejected"
    );

    let stale_layer = database
        .create_basic_layer(technology, "temporary", Material::Metal, 1, 2)
        .expect("temporary layer should be created");
    database
        .destroy_basic_layer(stale_layer)
        .expect("temporary layer should be destroyed");
    assert_eq!(
        database.is_metal(technology, stale_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a destroyed basic layer should be rejected"
    );
}

#[test]
fn technology_is_metal_rejects_destroyed_handles_and_database() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("metal layer should be created");
    database
        .destroy_technology(technology)
        .expect("technology should be destroyed");

    assert_eq!(
        database.is_metal(technology, layer),
        Err(DatabaseError::InvalidTechnology),
        "a destroyed technology should be rejected"
    );

    let mut destroyed_database = DataBase::create();
    let destroyed_technology = destroyed_database
        .create_technology("destroyed")
        .expect("technology should be created");
    let destroyed_layer = destroyed_database
        .create_basic_layer(destroyed_technology, "metal1", Material::Metal, 1, 2)
        .expect("metal layer should be created");
    destroyed_database
        .destroy()
        .expect("database should be destroyed");

    assert_eq!(
        destroyed_database.is_metal(destroyed_technology, destroyed_layer),
        Err(DatabaseError::Destroyed),
        "a destroyed database should reject metal queries"
    );
}
