use std::sync::Arc;

use maelstrom_concord::concord::aut::aut_namealloc;
use maelstrom_concord::concord::mbk::util::InternedName;

fn alloc(name: &str) -> InternedName {
    aut_namealloc(Some(name)).expect("a non-null name should be interned")
}

#[test]
fn aut_names_are_reused_for_equal_spelling() {
    let first = alloc("ConcordAutName");
    let second = alloc("ConcordAutName");
    assert_eq!(first.as_ref(), "ConcordAutName");
    assert!(
        Arc::ptr_eq(&first, &second),
        "equal spellings should share one allocation"
    );
}

#[test]
fn aut_names_are_shared_across_threads() {
    let first = alloc("concordautthreadshared");
    let second = std::thread::spawn(|| alloc("concordautthreadshared"))
        .join()
        .expect("the allocation thread should finish");
    assert!(
        Arc::ptr_eq(&first, &second),
        "equal names should share an allocation across threads"
    );
}

#[test]
fn aut_names_are_case_sensitive() {
    let upper = alloc("ConcordAutCase");
    let lower = alloc("concordautcase");
    assert_eq!(upper.as_ref(), "ConcordAutCase");
    assert_eq!(lower.as_ref(), "concordautcase");
    assert!(
        !Arc::ptr_eq(&upper, &lower),
        "autnamealloc must not lowercase, unlike MBK namealloc"
    );
}

#[test]
fn null_name_returns_null() {
    assert!(
        aut_namealloc(None).is_none(),
        "a NULL input should return NULL"
    );
}

#[test]
fn names_end_at_the_first_nul_like_c_strings() {
    let prefix = alloc("concordautprefix");
    let terminated = alloc("concordautprefix\0suffix");
    assert!(
        Arc::ptr_eq(&prefix, &terminated),
        "text after NUL should be ignored"
    );
    let empty = alloc("");
    let nul_empty = alloc("\0ignored");
    assert_eq!(empty.as_ref(), "");
    assert!(
        Arc::ptr_eq(&empty, &nul_empty),
        "a leading NUL should intern the empty string"
    );
}

#[test]
fn aut_names_do_not_enter_the_mbk_name_pool() {
    let aut = alloc("concordautisolated");
    assert!(
        maelstrom_concord::concord::mbk::util::namefind("concordautisolated").is_none(),
        "AUT keeps a pool separate from MBK, so namefind must miss"
    );
    let mbk = maelstrom_concord::concord::mbk::util::namealloc("concordautisolated");
    assert!(
        !Arc::ptr_eq(&aut, &mbk),
        "an AUT name and an MBK name never share an allocation"
    );
}
