use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn basic_layer_gds2_metadata_defaults_and_updates() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("basic layer should be created");

    assert_eq!(
        database.get_basic_layer_gds2_layer(layer),
        Ok(0),
        "a new layer should have the upstream default GDSII layer number"
    );
    assert_eq!(
        database.get_basic_layer_gds2_datatype(layer),
        Ok(0),
        "a new layer should have the upstream default GDSII datatype"
    );
    assert_eq!(
        database.get_basic_layer_real_name(layer),
        Ok("<not associated>"),
        "a new layer should have the upstream default real name"
    );

    database
        .set_basic_layer_gds2_layer(layer, 17)
        .expect("GDSII layer number should be set");
    database
        .set_basic_layer_gds2_datatype(layer, 3)
        .expect("GDSII datatype should be set");
    database
        .set_basic_layer_real_name(layer, "METAL1")
        .expect("real name should be set");

    assert_eq!(
        database.get_basic_layer_gds2_layer(layer),
        Ok(17),
        "the configured GDSII layer number should be returned"
    );
    assert_eq!(
        database.get_basic_layer_gds2_datatype(layer),
        Ok(3),
        "the configured GDSII datatype should be returned"
    );
    assert_eq!(
        database.get_basic_layer_real_name(layer),
        Ok("METAL1"),
        "the configured real name should be returned"
    );
}

#[test]
fn basic_layer_metadata_rejects_invalid_handles() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("basic layer should be created");
    database
        .destroy_basic_layer(layer)
        .expect("basic layer should be destroyed");

    assert_eq!(
        database.get_basic_layer_gds2_layer(layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should not expose its GDSII layer number"
    );
    assert_eq!(
        database.set_basic_layer_gds2_layer(layer, 17),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should not accept a GDSII layer number"
    );
    assert_eq!(
        database.get_basic_layer_gds2_datatype(layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should not expose its GDSII datatype"
    );
    assert_eq!(
        database.set_basic_layer_gds2_datatype(layer, 3),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should not accept a GDSII datatype"
    );
    assert_eq!(
        database.get_basic_layer_real_name(layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should not expose its real name"
    );
    assert_eq!(
        database.set_basic_layer_real_name(layer, "METAL1"),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should not accept a real name"
    );
}

#[test]
fn basic_layer_metadata_rejects_foreign_handles() {
    let mut database = DataBase::create();
    let mut other_database = DataBase::create();
    let foreign_technology = other_database
        .create_technology("foreign process")
        .expect("foreign technology should be created");
    let foreign_layer = other_database
        .create_basic_layer(foreign_technology, "metal1", Material::Metal, 1, 2)
        .expect("foreign basic layer should be created");

    assert_eq!(
        database.get_basic_layer_gds2_layer(foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should not expose its GDSII layer number"
    );
    assert_eq!(
        database.get_basic_layer_gds2_datatype(foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should not expose its GDSII datatype"
    );
    assert_eq!(
        database.get_basic_layer_real_name(foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should not expose its real name"
    );

    assert_eq!(
        database.set_basic_layer_gds2_layer(foreign_layer, 17),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should not accept a GDSII layer number"
    );
    assert_eq!(
        database.set_basic_layer_gds2_datatype(foreign_layer, 3),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should not accept a GDSII datatype"
    );
    assert_eq!(
        database.set_basic_layer_real_name(foreign_layer, "METAL1"),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should not accept a real name"
    );
}

#[test]
fn basic_layer_metadata_rejects_destroyed_databases() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 1, 2)
        .expect("basic layer should be created");
    database.destroy().expect("database should be destroyed");

    assert_eq!(
        database.get_basic_layer_gds2_layer(layer),
        Err(DatabaseError::Destroyed),
        "metadata queries should reject destroyed databases"
    );
    assert_eq!(
        database.set_basic_layer_gds2_layer(layer, 17),
        Err(DatabaseError::Destroyed),
        "metadata updates should reject destroyed databases"
    );
    assert_eq!(
        database.get_basic_layer_gds2_datatype(layer),
        Err(DatabaseError::Destroyed),
        "metadata queries should reject destroyed databases"
    );
    assert_eq!(
        database.set_basic_layer_gds2_datatype(layer, 3),
        Err(DatabaseError::Destroyed),
        "metadata updates should reject destroyed databases"
    );
    assert_eq!(
        database.get_basic_layer_real_name(layer),
        Err(DatabaseError::Destroyed),
        "metadata queries should reject destroyed databases"
    );
    assert_eq!(
        database.set_basic_layer_real_name(layer, "METAL1"),
        Err(DatabaseError::Destroyed),
        "metadata updates should reject destroyed databases"
    );
}
