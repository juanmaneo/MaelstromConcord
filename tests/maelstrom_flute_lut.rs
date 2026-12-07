use std::fs;
use std::path::{Path, PathBuf};

use maelstrom_concord::maelstrom::flute::lut::Lut;
use maelstrom_concord::maelstrom::flute::{DPARAM, FluteError};

/// Pin-order group counts per degree, as in `numgrp` of `flute/src/3.1/flute.cpp`.
const EXPECTED_GROUPS: [(usize, usize); 6] =
    [(4, 6), (5, 30), (6, 180), (7, 1260), (8, 10080), (9, 90720)];

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/maelstrom/flute/data")
}

fn assert_all_degrees_match(lut: &Lut, other: &Lut) {
    for &(d, groups) in &EXPECTED_GROUPS {
        assert_eq!(lut.group_count(d), groups, "group count at d={d}");
        assert_eq!(other.group_count(d), groups, "group count at d={d}");
        for group in 0..groups {
            assert_eq!(
                lut.solutions(d, group),
                other.solutions(d, group),
                "solutions at d={d} group={group}"
            );
        }
    }
}

#[test]
fn embedded_tables_have_the_c_group_counts() {
    let lut = Lut::embedded();
    for &(d, groups) in &EXPECTED_GROUPS {
        assert_eq!(lut.group_count(d), groups, "group count at d={d}");
    }
    assert_eq!(lut.group_count(DPARAM), 90720);
    assert_eq!(lut.group_count(3), 0);
}

#[test]
fn every_embedded_group_has_at_least_one_solution() {
    let lut = Lut::embedded();
    for &(d, groups) in &EXPECTED_GROUPS {
        for group in 0..groups {
            assert!(
                !lut.solutions(d, group).is_empty(),
                "empty solution list at d={d} group={group}"
            );
        }
    }
}

#[test]
fn embedded_tables_start_with_the_documented_degree_four_solutions() {
    let lut = Lut::embedded();
    let first = lut.solutions(4, 0);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].seg, [0; 11]);
    assert_eq!(&first[0].neighbor[..6], &[4, 4, 5, 5, 5, 5]);

    // Group 1 is `00` in POWV9.dat, an alias of group 0.
    assert_eq!(lut.solutions(4, 1), first);
    assert_eq!(lut.solutions(4, 2).len(), 2);
}

#[test]
fn embedded_tables_are_a_singleton() {
    assert!(std::ptr::eq(Lut::embedded(), Lut::embedded()));
}

#[test]
fn bundled_files_parse_to_the_embedded_tables() {
    let lut = Lut::from_files(&data_dir().join("POWV9.dat"), &data_dir().join("POST9.dat"))
        .expect("bundled files must parse");
    assert_all_degrees_match(&lut, Lut::embedded());
}

#[test]
fn from_directory_reads_the_install_layout() {
    let root = std::env::temp_dir().join(format!("flute-lut-install-{}", std::process::id()));
    let install = root.join("share/flute/3.1");
    fs::create_dir_all(&install).unwrap();
    fs::copy(data_dir().join("POWV9.dat"), install.join("POWV9.dat")).unwrap();
    fs::copy(data_dir().join("POST9.dat"), install.join("POST9.dat")).unwrap();

    let result = Lut::from_directory(&root);
    fs::remove_dir_all(&root).unwrap();

    assert_all_degrees_match(&result.expect("install layout must parse"), Lut::embedded());
}

#[test]
fn missing_table_file_reports_its_path() {
    let root = Path::new("/nonexistent-flute-dir");
    let error = Lut::from_directory(root).unwrap_err();
    match &error {
        FluteError::LutRead { path, .. } => {
            assert_eq!(path, &root.join("share/flute/3.1/POWV9.dat"));
        }
        other => panic!("expected LutRead, got {other}"),
    }
    assert!(std::error::Error::source(&error).is_some());
    assert!(error.to_string().contains("POWV9.dat"));
}

#[test]
fn corrupt_table_file_reports_the_file_name() {
    let error = Lut::from_bytes(b"d=4\n1\n0", b"d=4\n").unwrap_err();
    let message = error.to_string();
    assert!(message.contains("POWV9.dat"), "{message}");
    assert!(message.contains("unexpected end of data"), "{message}");
}
