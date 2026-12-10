use maelstrom_concord::maelstrom::database::{DataBaseContext, DatabaseError};

#[test]
fn context_tracks_database_lifecycle() {
    let mut context = DataBaseContext::new();
    assert!(
        context.get_db().is_none(),
        "new context should hold no database"
    );
    context.create().expect("database should be created");
    assert!(
        context.get_db().is_some(),
        "created database should be returned"
    );
    assert!(
        matches!(context.create(), Err(DatabaseError::DatabaseAlreadyExists)),
        "a second create should be rejected while a database exists"
    );
    context
        .get_db_mut()
        .expect("database should be mutable")
        .clear()
        .expect("database should be cleared");
    assert!(context.get_db().is_some(), "clear should keep the database");
    context.destroy().expect("database should be destroyed");
    assert!(
        context.get_db().is_none(),
        "destroyed database should not be returned"
    );
    context
        .create()
        .expect("database should be recreated after destroy");
    assert!(
        context.get_db().is_some(),
        "recreated database should be returned"
    );
}

#[test]
fn duplicate_creation_preserves_existing_database() {
    let mut context = DataBaseContext::new();
    context.create().expect("database should be created");
    let root = context
        .get_db_mut()
        .expect("database should exist")
        .create_library(None, "root")
        .expect("root should be created");
    assert!(
        matches!(context.create(), Err(DatabaseError::DatabaseAlreadyExists)),
        "duplicate creation should fail"
    );
    assert_eq!(
        context
            .get_db()
            .expect("original database should remain")
            .get_library_name(root),
        Ok("root"),
        "duplicate creation should preserve existing objects"
    );
}

#[test]
fn clear_invalidates_hierarchy_handles_but_preserves_technology() {
    let mut context = DataBaseContext::new();
    context.create().expect("database should be created");
    let database = context.get_db_mut().expect("database should exist");
    let root = database
        .create_library(None, "root")
        .expect("root should be created");
    let cell = database
        .create_cell(root, "cell")
        .expect("cell should be created");
    let technology = database
        .create_technology("tech")
        .expect("technology should be created");
    database.clear().expect("clear should succeed");
    let new_root = database
        .create_library(None, "root")
        .expect("root should be recreated");
    database
        .create_cell(new_root, "cell")
        .expect("cell should be recreated");
    assert_eq!(
        database.get_library_name(root),
        Err(DatabaseError::InvalidLibrary),
        "cleared library handle should remain invalid after recreation"
    );
    assert_eq!(
        database.get_cell_name(cell),
        Err(DatabaseError::InvalidCell),
        "cleared cell handle should remain invalid after recreation"
    );
    assert_eq!(
        database.get_technology_name(technology),
        Ok("tech"),
        "clear should preserve the technology"
    );
    assert!(
        context.get_db().is_some(),
        "clear should preserve the context database"
    );
}

#[test]
fn destruction_and_recreation_reject_old_handles() {
    let mut context = DataBaseContext::new();
    context.create().expect("database should be created");
    let database = context.get_db_mut().expect("database should exist");
    let root = database
        .create_library(None, "root")
        .expect("root should be created");
    let cell = database
        .create_cell(root, "cell")
        .expect("cell should be created");
    let technology = database
        .create_technology("tech")
        .expect("technology should be created");
    context.destroy().expect("database should be destroyed");
    context.create().expect("database should be recreated");
    let database = context.get_db_mut().expect("new database should exist");
    let new_root = database
        .create_library(None, "root")
        .expect("root should be recreated");
    database
        .create_cell(new_root, "cell")
        .expect("cell should be recreated");
    database
        .create_technology("tech")
        .expect("technology should be recreated");
    assert_eq!(
        database.get_library_name(root),
        Err(DatabaseError::InvalidLibrary),
        "old library handle should not refer to a new database object"
    );
    assert_eq!(
        database.get_cell_name(cell),
        Err(DatabaseError::InvalidCell),
        "old cell handle should not refer to a new database object"
    );
    assert_eq!(
        database.get_technology_name(technology),
        Err(DatabaseError::InvalidTechnology),
        "old technology handle should not refer to a new database object"
    );
}

#[test]
fn direct_destruction_removes_database_from_context() {
    let mut context = DataBaseContext::new();
    context.create().expect("database should be created");
    context
        .get_db_mut()
        .expect("database should exist")
        .destroy()
        .expect("database should be destroyed");
    assert!(
        context.get_db().is_none(),
        "destroyed database should not be returned"
    );
    assert!(
        context.get_db_mut().is_none(),
        "destroyed database should not be mutable"
    );
    context
        .create()
        .expect("a destroyed database should allow recreation");
}

#[test]
fn contexts_are_independent_and_absent_destroy_is_reported() {
    let mut first = DataBaseContext::default();
    let mut second = DataBaseContext::new();
    assert!(
        matches!(first.destroy(), Err(DatabaseError::NoDatabase)),
        "destroying an empty context should be reported"
    );
    first.create().expect("first database should be created");
    assert!(
        second.get_db().is_none(),
        "second context should stay empty"
    );
    second.create().expect("second database should be created");
    assert!(
        !std::ptr::eq(
            first.get_db().expect("first database should exist"),
            second.get_db().expect("second database should exist"),
        ),
        "contexts should own distinct databases"
    );
    first.destroy().expect("first database should be destroyed");
    assert!(
        second.get_db().is_some(),
        "destroying one context should not affect another"
    );
}
