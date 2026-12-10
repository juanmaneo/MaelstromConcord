use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError, Material};

#[test]
fn metal_above_returns_next_higher_metal_skipping_other_materials() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let poly = db
        .create_basic_layer(tech, "poly", Material::Poly, 0, 0)
        .expect("poly should be created");
    let metal1 = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    db.create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    let metal2 = db
        .create_basic_layer(tech, "metal2", Material::Metal, 0, 0)
        .expect("metal2 should be created");
    let metal3 = db
        .create_basic_layer(tech, "metal3", Material::Metal, 0, 0)
        .expect("metal3 should be created");

    assert_eq!(
        db.get_metal_above(tech, poly),
        Ok(Some(metal1)),
        "the nearest metal above poly should be metal1"
    );
    assert_eq!(
        db.get_metal_above(tech, metal1),
        Ok(Some(metal2)),
        "the cut between metal1 and metal2 should be skipped"
    );
    assert_eq!(db.get_metal_above(tech, metal2), Ok(Some(metal3)));
    assert_eq!(
        db.get_metal_above(tech, metal3),
        Ok(None),
        "the highest metal should have no metal above it"
    );
}

#[test]
fn metal_below_returns_next_lower_metal_skipping_other_materials() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let poly = db
        .create_basic_layer(tech, "poly", Material::Poly, 0, 0)
        .expect("poly should be created");
    let metal1 = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    db.create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    let metal2 = db
        .create_basic_layer(tech, "metal2", Material::Metal, 0, 0)
        .expect("metal2 should be created");
    let metal3 = db
        .create_basic_layer(tech, "metal3", Material::Metal, 0, 0)
        .expect("metal3 should be created");

    assert_eq!(db.get_metal_below(tech, metal3), Ok(Some(metal2)));
    assert_eq!(
        db.get_metal_below(tech, metal2),
        Ok(Some(metal1)),
        "the cut between metal1 and metal2 should be skipped"
    );
    assert_eq!(
        db.get_metal_below(tech, metal1),
        Ok(None),
        "poly is not metal, so metal1 should have no metal below it"
    );
    assert_eq!(db.get_metal_below(tech, poly), Ok(None));
}

#[test]
fn metal_below_never_returns_the_lowest_layer_like_upstream_loop_bound() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    db.create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    let metal2 = db
        .create_basic_layer(tech, "metal2", Material::Metal, 0, 0)
        .expect("metal2 should be created");

    assert_eq!(
        db.get_metal_below(tech, metal2),
        Ok(None),
        "Technology::getMetalBelow stops before the lowest-mask layer, so metal1 is not returned"
    );
}

#[test]
fn cut_above_and_below_return_adjacent_cuts_skipping_metals() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let metal1 = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    let cut1 = db
        .create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    db.create_basic_layer(tech, "metal2", Material::Metal, 0, 0)
        .expect("metal2 should be created");
    let cut2 = db
        .create_basic_layer(tech, "cut2", Material::Cut, 0, 0)
        .expect("cut2 should be created");
    let metal3 = db
        .create_basic_layer(tech, "metal3", Material::Metal, 0, 0)
        .expect("metal3 should be created");

    assert_eq!(
        db.get_cut_above(tech, metal1),
        Ok(Some(cut1)),
        "the cut above metal1 should be cut1"
    );
    assert_eq!(db.get_cut_above(tech, cut1), Ok(Some(cut2)));
    assert_eq!(db.get_cut_above(tech, cut2), Ok(None));
    assert_eq!(db.get_cut_below(tech, metal3), Ok(Some(cut2)));
    assert_eq!(db.get_cut_below(tech, cut2), Ok(Some(cut1)));
    assert_eq!(
        db.get_cut_below(tech, cut1),
        Ok(None),
        "metal1 is not a cut, so cut1 should have no cut below it"
    );
}

#[test]
fn cut_below_never_returns_the_lowest_layer_like_upstream_loop_bound() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    db.create_basic_layer(tech, "cut1", Material::Cut, 0, 0)
        .expect("cut1 should be created");
    let cut2 = db
        .create_basic_layer(tech, "cut2", Material::Cut, 0, 0)
        .expect("cut2 should be created");

    assert_eq!(
        db.get_cut_below(tech, cut2),
        Ok(None),
        "Technology::getCutBelow stops before the lowest-mask layer, so cut1 is not returned"
    );
}

#[test]
fn neighbors_follow_mask_reuse_after_destruction() {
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
    let metal3 = db
        .create_basic_layer(tech, "metal3", Material::Metal, 0, 0)
        .expect("metal3 should be created");
    db.destroy_basic_layer(metal2)
        .expect("metal2 should be destroyed");
    assert_eq!(
        db.get_metal_above(tech, metal1),
        Ok(Some(metal3)),
        "a destroyed metal should not be returned as a neighbor"
    );
    let metal4 = db
        .create_basic_layer(tech, "metal4", Material::Metal, 0, 0)
        .expect("metal4 should be created");
    assert_eq!(
        db.get_metal_above(tech, metal1),
        Ok(Some(metal4)),
        "the reused mask bit should place metal4 directly above metal1"
    );
    assert_eq!(db.get_metal_below(tech, metal3), Ok(Some(metal4)));
}

#[test]
fn neighbors_reject_stale_and_foreign_layers() {
    let mut db = DataBase::create();
    let tech = db
        .create_technology("tech")
        .expect("technology should be created");
    let metal1 = db
        .create_basic_layer(tech, "metal1", Material::Metal, 0, 0)
        .expect("metal1 should be created");
    let mut other = DataBase::create();
    let other_tech = other
        .create_technology("other")
        .expect("foreign technology should be created");
    let foreign_layer = other
        .create_basic_layer(other_tech, "metal", Material::Metal, 0, 0)
        .expect("foreign layer should be created");
    assert_eq!(
        db.get_metal_above(tech, foreign_layer),
        Err(DatabaseError::InvalidBasicLayer),
        "a foreign layer should be rejected"
    );
    db.destroy_basic_layer(metal1)
        .expect("metal1 should be destroyed");
    assert_eq!(
        db.get_metal_above(tech, metal1),
        Err(DatabaseError::InvalidBasicLayer),
        "a stale layer should be rejected"
    );
    assert_eq!(
        db.get_metal_above(other_tech, metal1),
        Err(DatabaseError::InvalidTechnology),
        "a foreign technology should be rejected"
    );
    db.destroy().expect("database should be destroyed");
    assert_eq!(
        db.get_metal_above(tech, metal1),
        Err(DatabaseError::Destroyed),
        "a destroyed database should be rejected"
    );
}
