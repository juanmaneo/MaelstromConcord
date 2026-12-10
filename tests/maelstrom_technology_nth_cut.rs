use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn nth_cut_counts_cut_layers_in_mask_order_skipping_other_materials() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    assert_eq!(
        db.get_nth_cut(tech, 0),
        Ok(None),
        "a technology without layers has no cut"
    );
    db.create_basic_layer(tech, "poly", Material::Poly, 0, 0)
        .expect("poly should be created");
    let cut1 = db
        .create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    db.create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    let cut2 = db
        .create_basic_layer(tech, "cut2", Material::Cut, 0, 0)
        .expect("cut2 should be created");
    assert_eq!(
        db.get_nth_cut(tech, 0),
        Ok(Some(cut1)),
        "index zero should be the lowest-mask cut"
    );
    assert_eq!(
        db.get_nth_cut(tech, 1),
        Ok(Some(cut2)),
        "index one should be the next cut, skipping the metal"
    );
    assert_eq!(
        db.get_nth_cut(tech, 2),
        Ok(None),
        "an index past the last cut should return none"
    );
    assert_eq!(
        db.get_nth_cut(tech, u32::MAX),
        Ok(None),
        "a huge index should return none"
    );
}

#[test]
fn nth_cut_is_independent_of_nth_metal() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let metal = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    let cut = db
        .create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    assert_eq!(db.get_nth_metal(tech, 0), Ok(Some(metal)));
    assert_eq!(db.get_nth_cut(tech, 0), Ok(Some(cut)));
    assert_eq!(db.get_nth_metal(tech, 1), Ok(None));
    assert_eq!(db.get_nth_cut(tech, 1), Ok(None));
}

#[test]
fn nth_cut_follows_mask_reuse_after_destruction() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let cut1 = db
        .create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    let cut2 = db
        .create_basic_layer(tech, "cut2", Material::Cut, 0, 0)
        .expect("cut2 should be created");
    db.destroy_basic_layer(cut1)
        .expect("cut1 should be destroyed");
    assert_eq!(
        db.get_nth_cut(tech, 0),
        Ok(Some(cut2)),
        "a destroyed cut should no longer be counted"
    );
    assert_eq!(db.get_nth_cut(tech, 1), Ok(None));
    let cut3 = db
        .create_basic_layer(tech, "cut3", Material::Cut, 0, 0)
        .expect("cut3 should be created");
    assert_eq!(
        db.get_nth_cut(tech, 0),
        Ok(Some(cut3)),
        "the reused lowest mask bit should make the new cut first"
    );
    assert_eq!(db.get_nth_cut(tech, 1), Ok(Some(cut2)));
}

#[test]
fn nth_cut_rejects_invalid_technology_and_destroyed_database() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let mut other = DataBase::create();
    let foreign = other
        .create_technology("other")
        .expect("foreign technology should be created");
    assert_eq!(
        db.get_nth_cut(foreign, 0),
        Err(DatabaseError::InvalidTechnology),
        "a foreign technology should be rejected"
    );
    db.destroy_technology(tech)
        .expect("technology should be destroyed");
    assert_eq!(
        db.get_nth_cut(tech, 0),
        Err(DatabaseError::InvalidTechnology),
        "a stale technology should be rejected"
    );
    db.destroy().expect("database should be destroyed");
    assert_eq!(
        db.get_nth_cut(tech, 0),
        Err(DatabaseError::Destroyed),
        "a destroyed database should be rejected"
    );
}
