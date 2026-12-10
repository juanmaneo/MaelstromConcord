use maelstrom_concord::maelstrom::crlcore::catalog::State;
use maelstrom_concord::maelstrom::database::{CellId, DataBase, DatabaseError, LibraryId};

fn cell(database: &mut DataBase) -> (LibraryId, CellId) {
    let library = database
        .create_library(None, "root")
        .expect("the root library is created");
    let cell = database
        .create_cell(library, "cell")
        .expect("the cell is created");
    (library, cell)
}

#[test]
fn flag_constants_match_cpp_including_the_non_python_pad_bit_and_views_mask() {
    assert_eq!(
        [
            State::TERMINAL_NETLIST,
            State::FEED,
            State::PAD,
            State::GDS,
            State::DELETE,
            State::LOGICAL,
            State::PHYSICAL,
            State::IN_MEMORY,
            State::FOREIGN,
            State::VST_USE_CONCAT,
            State::VST_NO_LOWER_CASE,
            State::VST_UNIQUIFY_UPPER_CASE,
            State::VST_NO_LINKAGE,
        ],
        [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096]
    );
    assert_eq!(State::VIEWS, State::PHYSICAL | State::LOGICAL);
    assert_eq!(State::VIEWS, 96);
}

#[test]
fn construction_and_default_start_with_zero_flags_depth_one_and_null_associations() {
    for state in [State::new(), State::default()] {
        assert_eq!(state.get_flags(u32::MAX), 0);
        assert_eq!(state.get_depth(), 1);
        assert_eq!(state.get_cell(), None);
        assert_eq!(state.get_library(), None);
        assert!(!state.is_terminal_netlist());
        assert!(!state.is_feed());
        assert!(!state.is_pad());
        assert!(!state.is_gds());
        assert!(!state.is_delete());
        assert!(!state.is_physical());
        assert!(!state.is_logical());
        assert!(!state.is_in_memory());
    }
}

#[test]
fn get_flags_intersects_the_mask_and_preserves_unknown_bits() {
    let mut state = State::new();
    let unknown = 1 << 31;
    assert!(state.set_flags(State::LOGICAL | State::FEED | unknown, true));

    assert_eq!(state.get_flags(0), 0);
    assert_eq!(state.get_flags(State::VIEWS), State::LOGICAL);
    assert_eq!(state.get_flags(State::PAD | State::GDS), 0);
    assert_eq!(state.get_flags(unknown), unknown);
    assert_eq!(
        state.get_flags(u32::MAX),
        State::LOGICAL | State::FEED | unknown
    );
}

#[test]
fn set_flags_returns_the_masked_post_state_not_a_changed_or_success_indicator() {
    let mut state = State::new();
    assert!(state.set_flags(State::FEED, true));
    assert!(
        state.set_flags(State::FEED, true),
        "unchanged but still set"
    );
    assert!(!state.set_flags(State::GDS, false), "already clear");
    assert!(!state.set_flags(0, true), "zero mask has no set bit");
    assert!(!state.set_flags(0, false));
    assert!(state.is_feed(), "zero and unrelated masks preserve Feed");

    assert!(state.set_flags(State::VIEWS, true));
    assert!(!state.set_flags(State::VIEWS, false));
    assert_eq!(state.get_flags(u32::MAX), State::FEED);
    assert!(
        !state.set_flags(State::FEED, false),
        "a cleared bit returns false"
    );
    assert_eq!(state.get_flags(u32::MAX), 0);

    assert!(state.set_flags(u32::MAX, true));
    assert_eq!(state.get_flags(u32::MAX), u32::MAX);
    assert!(!state.set_flags(u32::MAX, false));
    assert_eq!(state.get_flags(u32::MAX), 0);
}

#[test]
fn every_flag_predicate_and_boolean_setter_uses_only_its_own_bit() {
    type FlagCase = (u32, fn(&State) -> bool, fn(&mut State, bool) -> bool);
    let cases: [FlagCase; 8] = [
        (
            State::TERMINAL_NETLIST,
            State::is_terminal_netlist,
            State::set_terminal_netlist,
        ),
        (State::FEED, State::is_feed, State::set_feed),
        (State::PAD, State::is_pad, State::set_pad),
        (State::GDS, State::is_gds, State::set_gds),
        (State::DELETE, State::is_delete, State::set_delete),
        (State::PHYSICAL, State::is_physical, State::set_physical),
        (State::LOGICAL, State::is_logical, State::set_logical),
        (State::IN_MEMORY, State::is_in_memory, State::set_in_memory),
    ];
    for (bit, predicate, setter) in cases {
        let mut state = State::new();
        assert!(state.set_flags(!bit, true));
        assert!(!predicate(&state));
        assert!(setter(&mut state, true));
        assert!(predicate(&state));
        assert!(
            setter(&mut state, true),
            "an unchanged set bit returns true"
        );
        assert_eq!(state.get_flags(u32::MAX), u32::MAX);
        assert!(!setter(&mut state, false));
        assert!(!predicate(&state));
        assert!(!setter(&mut state, false));
        assert_eq!(state.get_flags(u32::MAX), !bit, "other bits are untouched");
    }
}

#[test]
fn depth_accepts_the_full_unsigned_int_range_and_setter_returns_unit() {
    let mut state = State::new();
    state.set_depth(0);
    assert_eq!(state.get_depth(), 0);
    let (): () = state.set_depth(u32::MAX);
    assert_eq!(state.get_depth(), u32::MAX);
}

#[test]
fn library_assignment_returns_the_new_value_including_null_without_changing_the_cell() {
    let mut database = DataBase::create();
    let (library, id) = cell(&mut database);
    let other_library = database
        .create_library(Some(library), "other")
        .expect("a child library is created");
    let mut state = State::new();
    assert_eq!(state.set_cell(&database, Some(id)), Ok(Some(id)));

    assert_eq!(state.set_library(Some(other_library)), Some(other_library));
    assert_eq!(state.get_library(), Some(other_library));
    assert_eq!(state.get_cell(), Some(id));
    assert_eq!(state.set_library(None), None);
    assert_eq!(state.get_library(), None);
    assert_eq!(state.get_cell(), Some(id));
}

#[test]
fn cell_assignment_returns_the_new_id_and_derives_its_library_without_changing_flags_or_depth() {
    let mut database = DataBase::create();
    let (root, first) = cell(&mut database);
    let child = database
        .create_library(Some(root), "child")
        .expect("a child library is created");
    let second = database
        .create_cell(child, "cell")
        .expect("a second cell is created");
    let mut state = State::new();
    state.set_terminal_netlist(true);
    state.set_flags(State::VIEWS | (1 << 31), true);
    state.set_depth(7);
    let flags = state.get_flags(u32::MAX);

    assert_eq!(state.set_cell(&database, Some(first)), Ok(Some(first)));
    assert_eq!(state.get_cell(), Some(first));
    assert_eq!(state.get_library(), Some(root));
    assert_eq!(state.set_cell(&database, Some(second)), Ok(Some(second)));
    assert_eq!(state.get_cell(), Some(second));
    assert_eq!(state.get_library(), Some(child));
    assert_eq!(state.get_flags(u32::MAX), flags);
    assert_eq!(state.get_depth(), 7);
    assert_eq!(database.is_cell_terminal_netlist(first), Ok(false));
    assert_eq!(database.is_cell_terminal_netlist(second), Ok(false));
}

#[test]
fn clearing_the_cell_retains_the_library_flags_and_depth() {
    let mut database = DataBase::create();
    let (library, id) = cell(&mut database);
    let mut state = State::new();
    state
        .set_cell(&database, Some(id))
        .expect("a valid cell is associated");
    state.set_in_memory(true);
    state.set_depth(0);

    assert_eq!(state.set_cell(&database, None), Ok(None));
    assert_eq!(state.get_cell(), None);
    assert_eq!(state.get_library(), Some(library));
    assert_eq!(state.get_flags(u32::MAX), State::IN_MEMORY);
    assert_eq!(state.get_depth(), 0);
}

#[test]
fn foreign_and_stale_cell_ids_are_rejected_without_changing_the_state() {
    let mut database = DataBase::create();
    let (library, valid) = cell(&mut database);
    let stale = database
        .create_cell(library, "stale")
        .expect("a cell is created");
    database.destroy_cell(stale).expect("the cell is destroyed");
    let mut foreign_database = DataBase::create();
    let (_, foreign) = cell(&mut foreign_database);
    let mut state = State::new();
    state
        .set_cell(&database, Some(valid))
        .expect("a valid cell is associated");
    state.set_logical(true);
    state.set_depth(9);

    for invalid in [stale, foreign] {
        assert_eq!(
            state.set_cell(&database, Some(invalid)),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(state.get_cell(), Some(valid));
        assert_eq!(state.get_library(), Some(library));
        assert_eq!(state.get_flags(u32::MAX), State::LOGICAL);
        assert_eq!(state.get_depth(), 9);
    }
}

#[test]
fn destroyed_database_rejects_non_null_assignment_but_null_does_not_resolve_the_database() {
    let mut database = DataBase::create();
    let (library, id) = cell(&mut database);
    let mut state = State::new();
    state
        .set_cell(&database, Some(id))
        .expect("a valid cell is associated");
    database.destroy().expect("the database is destroyed");

    assert_eq!(
        state.set_cell(&database, Some(id)),
        Err(DatabaseError::Destroyed)
    );
    assert_eq!(
        state.get_cell(),
        Some(id),
        "no property lifecycle callback is modeled"
    );
    assert_eq!(state.get_library(), Some(library));
    assert_eq!(state.set_cell(&database, None), Ok(None));
    assert_eq!(state.get_cell(), None);
    assert_eq!(state.get_library(), Some(library));
}

#[test]
fn merge_ors_all_bits_takes_maximum_depth_and_does_not_modify_the_source() {
    let mut state = State::new();
    state.set_flags(State::VIEWS, true);
    state.set_depth(10);
    let mut other = State::new();
    other.set_flags(State::FEED | (1 << 31), true);
    other.set_depth(3);
    let (): () = state.merge(&other);
    assert_eq!(
        state.get_flags(u32::MAX),
        State::VIEWS | State::FEED | (1 << 31)
    );
    assert_eq!(state.get_depth(), 10);
    assert_eq!(state.get_cell(), None);
    assert_eq!(state.get_library(), None);
    assert_eq!(other.get_flags(u32::MAX), State::FEED | (1 << 31));
    assert_eq!(other.get_depth(), 3);
    other.set_depth(u32::MAX);
    state.merge(&other);
    assert_eq!(state.get_depth(), u32::MAX);
}

#[test]
fn merge_fills_missing_associations_but_retains_existing_ones() {
    let mut database = DataBase::create();
    let (library, id) = cell(&mut database);
    let child = database
        .create_library(Some(library), "child")
        .expect("a child library is created");
    let other_cell = database
        .create_cell(child, "other")
        .expect("another cell is created");
    let mut other = State::new();
    other
        .set_cell(&database, Some(id))
        .expect("a valid cell is associated");

    let mut empty = State::new();
    empty.merge(&other);
    assert_eq!(empty.get_cell(), Some(id));
    assert_eq!(empty.get_library(), Some(library));

    let mut populated = State::new();
    populated
        .set_cell(&database, Some(other_cell))
        .expect("a valid cell is associated");
    populated.merge(&other);
    assert_eq!(populated.get_cell(), Some(other_cell));
    assert_eq!(populated.get_library(), Some(child));
    assert_eq!(other.get_cell(), Some(id));
    assert_eq!(other.get_library(), Some(library));
}

#[test]
fn merge_copies_cell_and_library_independently_without_normalizing_them() {
    let mut database = DataBase::create();
    let (library, id) = cell(&mut database);
    let child = database
        .create_library(Some(library), "child")
        .expect("a child library is created");
    let mut other = State::new();
    other
        .set_cell(&database, Some(id))
        .expect("a valid cell is associated");

    let mut library_only = State::new();
    library_only.set_library(Some(child));
    library_only.merge(&other);
    assert_eq!(library_only.get_cell(), Some(id));
    assert_eq!(
        library_only.get_library(),
        Some(child),
        "merge does not call setCell"
    );

    let mut cell_only = State::new();
    cell_only
        .set_cell(&database, Some(id))
        .expect("a valid cell is associated");
    cell_only.set_library(None);
    let mut source_library_only = State::new();
    source_library_only.set_library(Some(child));
    cell_only.merge(&source_library_only);
    assert_eq!(cell_only.get_cell(), Some(id));
    assert_eq!(cell_only.get_library(), Some(child));

    let mut empty = State::new();
    other.set_library(None);
    empty.merge(&other);
    assert_eq!(empty.get_cell(), Some(id));
    assert_eq!(
        empty.get_library(),
        None,
        "the library is copied, not derived from the cell"
    );
}

#[test]
fn string_summary_has_cpp_flag_order_and_ignores_views_and_option_bits() {
    let mut state = State::new();
    assert_eq!(state.to_string(), "------");
    for (mask, expected) in [
        (State::TERMINAL_NETLIST, "C-----"),
        (State::FEED, "-F----"),
        (State::PAD, "--P---"),
        (State::GDS, "---G--"),
        (State::DELETE, "----D-"),
        (State::IN_MEMORY, "-----m"),
    ] {
        state.set_flags(u32::MAX, false);
        state.set_flags(mask, true);
        assert_eq!(state.to_string(), expected);
    }
    state.set_flags(u32::MAX, true);
    assert_eq!(state.to_string(), "CFPGDm");
    state.set_flags(
        State::TERMINAL_NETLIST
            | State::FEED
            | State::PAD
            | State::GDS
            | State::DELETE
            | State::IN_MEMORY,
        false,
    );
    assert_ne!(state.get_flags(u32::MAX), 0);
    assert_eq!(state.to_string(), "------");
}
