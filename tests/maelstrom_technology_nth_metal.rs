use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn nth_metal_counts_metal_layers_in_mask_order_skipping_other_materials() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    assert_eq!(
        db.get_nth_metal(tech, 0),
        Ok(None),
        "a technology without layers has no metal"
    );
    db.create_basic_layer(tech, "poly", Material::Poly, 0, 0)
        .expect("poly should be created");
    let metal1 = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    db.create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut should be created");
    let metal2 = db
        .create_basic_layer(tech, "metal2", Material::Metal, 0, 0)
        .expect("metal2 should be created");
    assert_eq!(
        db.get_nth_metal(tech, 0),
        Ok(Some(metal1)),
        "index zero should be the lowest-mask metal"
    );
    assert_eq!(
        db.get_nth_metal(tech, 1),
        Ok(Some(metal2)),
        "index one should be the next metal, skipping the cut"
    );
    assert_eq!(
        db.get_nth_metal(tech, 2),
        Ok(None),
        "an index past the last metal should return none"
    );
    assert_eq!(
        db.get_nth_metal(tech, u32::MAX),
        Ok(None),
        "a huge index should return none"
    );
}

#[test]
fn nth_metal_follows_mask_reuse_after_destruction() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let metal1 = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    let metal2 = db
        .create_basic_layer(tech, "metal2", Material::Metal, 0, 0)
        .expect("metal2 should be created");
    db.destroy_basic_layer(metal1)
        .expect("metal1 should be destroyed");
    assert_eq!(
        db.get_nth_metal(tech, 0),
        Ok(Some(metal2)),
        "a destroyed metal should no longer be counted"
    );
    assert_eq!(db.get_nth_metal(tech, 1), Ok(None));
    let metal3 = db
        .create_basic_layer(tech, "metal3", Material::Metal, 0, 0)
        .expect("metal3 should be created");
    assert_eq!(
        db.get_nth_metal(tech, 0),
        Ok(Some(metal3)),
        "the reused lowest mask bit should make the new metal first"
    );
    assert_eq!(db.get_nth_metal(tech, 1), Ok(Some(metal2)));
}

#[test]
fn nth_metal_rejects_invalid_technology_and_destroyed_database() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let mut other = DataBase::create();
    let foreign = other
        .create_technology("other")
        .expect("foreign technology should be created");
    assert_eq!(
        db.get_nth_metal(foreign, 0),
        Err(DatabaseError::InvalidTechnology),
        "a foreign technology should be rejected"
    );
    db.destroy_technology(tech)
        .expect("technology should be destroyed");
    assert_eq!(
        db.get_nth_metal(tech, 0),
        Err(DatabaseError::InvalidTechnology),
        "a stale technology should be rejected"
    );
    db.destroy().expect("database should be destroyed");
    assert_eq!(
        db.get_nth_metal(tech, 0),
        Err(DatabaseError::Destroyed),
        "a destroyed database should be rejected"
    );
}
