//! Public API tests derived from Alliance 683e3296471174273d4234f43550bf15b29e77ca,
//! elp/src/elp.c:51-65 and elp/src/Makefile.am:1.
use std::ffi::{OsStr, OsString};

use maelstrom_concord::concord::elp::ElpEnvironment;

#[test]
fn explicit_technology_file_wins_without_looking_up_alliance_top() {
    for file in [
        "custom.elp",
        "",
        "relative/../custom.elp",
        "/absolute/custom.elp",
    ] {
        let mut lookups = Vec::new();
        let settings = ElpEnvironment::from_lookup(OsStr::new("/compiled"), |name| {
            lookups.push(name.to_owned());
            assert_eq!(name, "ELP_TECHNO_NAME");
            Some(OsString::from(file))
        });
        assert_eq!(settings.technology_file, OsStr::new(file));
        assert_eq!(lookups, ["ELP_TECHNO_NAME"]);
    }
}

#[test]
fn environment_top_is_concatenated_literally_even_when_empty_or_trailing_slash() {
    for (top, expected) in [
        ("/installed", "/installed/etc/prol.elp"),
        ("", "/etc/prol.elp"),
        ("/installed/", "/installed//etc/prol.elp"),
        ("relative/..", "relative/../etc/prol.elp"),
        ("two words", "two words/etc/prol.elp"),
    ] {
        let mut lookups = Vec::new();
        let settings = ElpEnvironment::from_lookup(OsStr::new("/compiled"), |name| {
            lookups.push(name.to_owned());
            match name {
                "ELP_TECHNO_NAME" => None,
                "ALLIANCE_TOP" => Some(OsString::from(top)),
                _ => panic!("unexpected lookup: {name}"),
            }
        });
        assert_eq!(settings.technology_file, OsStr::new(expected));
        assert_eq!(lookups, ["ELP_TECHNO_NAME", "ALLIANCE_TOP"]);
    }
}

#[test]
fn absent_variables_use_the_callers_build_time_top() {
    for (top, expected) in [
        ("/compiled", "/compiled/etc/prol.elp"),
        ("", "/etc/prol.elp"),
        ("/compiled/", "/compiled//etc/prol.elp"),
    ] {
        let settings = ElpEnvironment::from_lookup(OsStr::new(top), |_| None);
        assert_eq!(settings.technology_file, OsStr::new(expected));
    }
}

#[test]
fn results_are_owned_snapshots_and_long_paths_do_not_overflow_a_c_buffer() {
    let file = "x".repeat(4096);
    let mut selected = OsString::from(&file);
    let first = ElpEnvironment::from_lookup(OsStr::new("/compiled"), |_| Some(selected.clone()));
    selected.clear();
    let second = ElpEnvironment::from_lookup(OsStr::new("/compiled"), |_| Some(selected.clone()));
    assert_eq!(first.technology_file, OsStr::new(&file));
    assert_eq!(second.technology_file, OsStr::new(""));
    let fallback = ElpEnvironment::from_lookup(OsStr::new(&file), |_| None);
    assert_eq!(
        fallback.technology_file,
        OsString::from(format!("{file}/etc/prol.elp"))
    );
}

#[cfg(unix)]
#[test]
fn non_utf8_environment_and_build_time_paths_are_preserved() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};

    let raw = OsString::from_vec(b"/tech/\xff".to_vec());
    let explicit = ElpEnvironment::from_lookup(OsStr::new("/compiled"), |name| {
        assert_eq!(name, "ELP_TECHNO_NAME");
        Some(raw.clone())
    });
    assert_eq!(explicit.technology_file.as_bytes(), b"/tech/\xff");
    let top = ElpEnvironment::from_lookup(OsStr::new("/compiled"), |name| {
        (name == "ALLIANCE_TOP").then(|| raw.clone())
    });
    assert_eq!(top.technology_file.as_bytes(), b"/tech/\xff/etc/prol.elp");
    let compiled = ElpEnvironment::from_lookup(&raw, |_| None);
    assert_eq!(compiled.technology_file, top.technology_file);
}

#[test]
fn process_environment_wrapper_matches_injected_lookup_without_mutating_environment() {
    let compiled_top = OsStr::new("/compiled");
    let expected = ElpEnvironment::from_lookup(compiled_top, |name| std::env::var_os(name));
    let actual = ElpEnvironment::from_environment(compiled_top);
    assert_eq!(actual.technology_file, expected.technology_file);
}
