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
