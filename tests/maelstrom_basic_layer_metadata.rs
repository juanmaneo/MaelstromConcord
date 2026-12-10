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

#[test]
fn basic_layer_blockage_association_defaults_and_updates() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let routing_layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 0, 0)
        .expect("routing layer should be created");
    let first_blockage_layer = database
        .create_basic_layer(technology, "metal1_blockage", Material::Blockage, 0, 0)
        .expect("first blockage layer should be created");
    let replacement_blockage_layer = database
        .create_basic_layer(technology, "metal1_blockage_alt", Material::Blockage, 0, 0)
        .expect("replacement blockage layer should be created");

    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Ok(None),
        "a new basic layer should have no blockage layer"
    );

    database
        .set_basic_layer_blockage_layer(routing_layer, first_blockage_layer)
        .expect("blockage layer should be associated");
    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Ok(Some(first_blockage_layer))
    );

    database
        .set_basic_layer_blockage_layer(routing_layer, replacement_blockage_layer)
        .expect("blockage layer should be replaceable");
    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Ok(Some(replacement_blockage_layer))
    );
}

#[test]
fn basic_layer_blockage_association_rejects_stale_and_foreign_handles() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let routing_layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 0, 0)
        .expect("routing layer should be created");
    let blockage_layer = database
        .create_basic_layer(technology, "metal1_blockage", Material::Blockage, 0, 0)
        .expect("blockage layer should be created");

    let mut other_database = DataBase::create();
    let foreign_technology = other_database
        .create_technology("foreign process")
        .expect("foreign technology should be created");
    let foreign_layer = other_database
        .create_basic_layer(
            foreign_technology,
            "metal1_blockage",
            Material::Blockage,
            0,
            0,
        )
        .expect("foreign blockage layer should be created");

    assert_eq!(
        database.set_basic_layer_blockage_layer(routing_layer, foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a layer from another database must not be associated"
    );
    assert_eq!(
        database.get_basic_layer_blockage_layer(foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign source layer must be rejected"
    );
    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Ok(None),
        "a rejected association must not mutate the source layer"
    );

    database
        .set_basic_layer_blockage_layer(routing_layer, blockage_layer)
        .expect("local blockage layer should be associated");
    database
        .destroy_basic_layer(blockage_layer)
        .expect("associated blockage layer should be destroyed");
    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale association target must be reported"
    );
    assert_eq!(
        database.set_basic_layer_blockage_layer(routing_layer, blockage_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale target must not be associated"
    );

    database
        .destroy_basic_layer(routing_layer)
        .expect("routing layer should be destroyed");
    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale source layer must be rejected"
    );
}

#[test]
fn basic_layer_blockage_association_rejects_destroyed_databases() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let routing_layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 0, 0)
        .expect("routing layer should be created");
    let blockage_layer = database
        .create_basic_layer(technology, "metal1_blockage", Material::Blockage, 0, 0)
        .expect("blockage layer should be created");
    database.destroy().expect("database should be destroyed");

    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Err(DatabaseError::Destroyed)
    );
    assert_eq!(
        database.set_basic_layer_blockage_layer(routing_layer, blockage_layer),
        Err(DatabaseError::Destroyed)
    );
}

#[test]
fn basic_layer_blockage_association_marks_target_and_keeps_previous_target() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let source = database
        .create_basic_layer(technology, "metal1", Material::Metal, 0, 0)
        .expect("source layer should be created");
    let first = database
        .create_basic_layer(technology, "first", Material::Blockage, 0, 0)
        .expect("first target should be created");
    let second = database
        .create_basic_layer(technology, "second", Material::Blockage, 0, 0)
        .expect("second target should be created");

    assert_eq!(
        database.is_basic_layer_blockage(first),
        Ok(false),
        "a new layer should not be marked as a blockage"
    );
    assert_eq!(
        database.get_basic_layer_routing_layer(first),
        Ok(None),
        "a new layer should have no routing layer"
    );

    database
        .set_basic_layer_blockage_layer(source, first)
        .expect("first target should be associated");
    database
        .set_basic_layer_blockage_layer(source, second)
        .expect("second target should be associated");
    for target in [first, second] {
        assert_eq!(
            database.is_basic_layer_blockage(target),
            Ok(true),
            "an associated target should be marked as a blockage"
        );
        assert_eq!(
            database.get_basic_layer_routing_layer(target),
            Ok(Some(source)),
            "an associated target should record its routing layer"
        );
    }
    assert_eq!(
        database.is_basic_layer_blockage(source),
        Ok(false),
        "the source layer must not be marked as a blockage"
    );

    database
        .set_basic_layer_blockage_layer(second, second)
        .expect("self association should be accepted as in Hurricane");
    assert_eq!(
        database.get_basic_layer_blockage_layer(second),
        Ok(Some(second))
    );
    assert_eq!(
        database.get_basic_layer_routing_layer(second),
        Ok(Some(second))
    );
}

#[test]
fn basic_layer_blockage_state_rejects_invalid_handles_and_destroyed_databases() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let source = database
        .create_basic_layer(technology, "metal1", Material::Metal, 0, 0)
        .expect("source layer should be created");
    let target = database
        .create_basic_layer(technology, "blockage", Material::Blockage, 0, 0)
        .expect("target layer should be created");
    database
        .set_basic_layer_blockage_layer(source, target)
        .expect("target should be associated");

    database
        .destroy_basic_layer(source)
        .expect("source layer should be destroyed");
    assert_eq!(
        database.get_basic_layer_routing_layer(target),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale routing layer must be reported"
    );
    assert_eq!(
        database.is_basic_layer_blockage(source),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer must be rejected"
    );

    database.destroy().expect("database should be destroyed");
    assert_eq!(
        database.is_basic_layer_blockage(target),
        Err(DatabaseError::Destroyed)
    );
    assert_eq!(
        database.get_basic_layer_routing_layer(target),
        Err(DatabaseError::Destroyed)
    );
}

#[test]
fn basic_layer_blockage_association_rejects_foreign_target_without_mutation() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("process")
        .expect("technology should be created");
    let mut other_database = DataBase::create();
    let other_technology = other_database
        .create_technology("other process")
        .expect("other technology should be created");
    let routing_layer = database
        .create_basic_layer(technology, "metal1", Material::Metal, 0, 0)
        .expect("routing layer should be created");
    let foreign_technology_layer = other_database
        .create_basic_layer(
            other_technology,
            "metal1_blockage",
            Material::Blockage,
            0,
            0,
        )
        .expect("layer in other technology should be created");

    assert_eq!(
        database.set_basic_layer_blockage_layer(routing_layer, foreign_technology_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a layer from another technology must not be associated"
    );
    assert_eq!(
        database.get_basic_layer_blockage_layer(routing_layer),
        Ok(None),
        "a rejected cross-technology association must not mutate the source layer"
    );
    assert_eq!(
        other_database.is_basic_layer_blockage(foreign_technology_layer),
        Ok(false),
        "a rejected cross-technology association must not mark the target"
    );
}
