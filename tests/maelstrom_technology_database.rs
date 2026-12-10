use maelstrom_concord::maelstrom::database::{DataBase, DatabaseError};

#[test]
fn technology_returns_its_owning_database() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("tech")
        .expect("technology should be created");
    let owner = database
        .get_technology_database(technology)
        .expect("owner should be returned");
    assert!(
        std::ptr::eq(owner, &database),
        "owner should be the original database"
    );
}

#[test]
fn foreign_technology_is_rejected() {
    let mut owner = DataBase::create();
    let technology = owner
        .create_technology("tech")
        .expect("technology should be created");
    let other = DataBase::create();
    assert!(
        matches!(
            other.get_technology_database(technology),
            Err(DatabaseError::InvalidTechnology)
        ),
        "foreign technology should be rejected"
    );
}

#[test]
fn destroyed_technology_is_rejected() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("tech")
        .expect("technology should be created");
    database
        .destroy_technology(technology)
        .expect("technology should be destroyed");
    assert!(
        matches!(
            database.get_technology_database(technology),
            Err(DatabaseError::InvalidTechnology)
        ),
        "stale technology should be rejected"
    );
}

#[test]
fn destroyed_database_is_rejected() {
    let mut database = DataBase::create();
    let technology = database
        .create_technology("tech")
        .expect("technology should be created");
    database.destroy().expect("database should be destroyed");
    assert!(
        matches!(
            database.get_technology_database(technology),
            Err(DatabaseError::Destroyed)
        ),
        "destroyed database should be rejected"
    );
}
