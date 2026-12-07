use maelstrom_concord::concord::beh::cst::{self, SetError, SortedSet};

fn set(values: &[u32]) -> SortedSet<u32> {
    values.iter().copied().collect()
}

fn values(set: &SortedSet<u32>) -> Vec<u32> {
    set.iter().copied().collect()
}

#[test]
fn status_constants_match_cst_h() {
    assert_eq!(
        [
            cst::SUCCEED,
            cst::FAILED,
            cst::WARNING,
            cst::ERROR,
            cst::BUG,
            cst::EXIT
        ],
        [0x00, 0x01, 0x80, 0x40, 0x20, 0x10],
        "CST_* status values"
    );
    assert_eq!(
        [
            cst::MESSAGE_BUG,
            cst::MESSAGE_ERROR,
            cst::MESSAGE_WARNING,
            cst::MESSAGE_PLAIN
        ],
        [1, 2, 4, 8],
        "CST_MSG__* values"
    );
}

#[test]
fn add_keeps_elements_sorted_without_duplicates() {
    let mut elements = SortedSet::new();
    for value in [5, 1, 5, 3] {
        elements.add(value);
    }
    assert_eq!(values(&elements), [1, 3, 5], "sorted and deduplicated");
}

#[test]
fn default_set_is_empty() {
    let elements: SortedSet<u32> = SortedSet::default();
    assert!(elements.is_empty(), "a default set has no element");
    assert_eq!(elements.len(), 0, "a default set has length zero");
}

#[test]
fn reference_iteration_walks_in_ascending_order() {
    let elements = set(&[2, 1]);
    assert_eq!(
        (&elements).into_iter().copied().collect::<Vec<_>>(),
        [1, 2],
        "ascending"
    );
}

#[test]
fn remove_deletes_the_element() {
    let mut elements = set(&[1, 2, 3]);
    elements.remove(&2).expect("2 is in the set");
    assert_eq!(values(&elements), [1, 3], "2 removed");
}

#[test]
fn remove_from_an_empty_set_fails() {
    let mut elements: SortedSet<u32> = SortedSet::new();
    assert_eq!(
        elements.remove(&1),
        Err(SetError::EmptySet),
        "cst_error code 2"
    );
}

#[test]
fn remove_of_an_absent_element_fails_and_keeps_the_set() {
    let mut elements = set(&[1, 3]);
    assert_eq!(
        elements.remove(&2),
        Err(SetError::ElementNotFound),
        "cst_error code 4"
    );
    assert_eq!(values(&elements), [1, 3], "set unchanged");
}

#[test]
fn contains_reports_membership() {
    let elements = set(&[1, 3]);
    assert_eq!(elements.contains(&3), Ok(true), "present element");
    assert_eq!(elements.contains(&2), Ok(false), "absent element");
}

#[test]
fn contains_on_an_empty_set_fails() {
    let elements: SortedSet<u32> = SortedSet::new();
    assert_eq!(
        elements.contains(&1),
        Err(SetError::EmptySet),
        "cst_error code 2"
    );
}

#[test]
fn first_and_last_return_the_extremes() {
    let elements = set(&[4, 2, 9]);
    assert_eq!(elements.first(), Some(&2), "smallest");
    assert_eq!(elements.last(), Some(&9), "largest");
}

#[test]
fn first_and_last_of_an_empty_set_are_none() {
    let elements: SortedSet<u32> = SortedSet::new();
    assert_eq!(
        (elements.first(), elements.last()),
        (None, None),
        "CST_FAILED"
    );
}

#[test]
fn next_returns_the_smallest_strictly_greater_element() {
    let elements = set(&[2, 4, 6]);
    assert_eq!(elements.next(&2), Ok(Some(&4)), "successor of a member");
    assert_eq!(elements.next(&3), Ok(Some(&4)), "successor of a non-member");
}

#[test]
fn next_after_the_last_element_is_none() {
    let elements = set(&[2, 4]);
    assert_eq!(elements.next(&4), Ok(None), "CST_FAILED");
}

#[test]
fn next_on_an_empty_set_fails() {
    let elements: SortedSet<u32> = SortedSet::new();
    assert_eq!(
        elements.next(&1),
        Err(SetError::EmptySet),
        "cst_error code 2"
    );
}

#[test]
fn previous_returns_the_largest_strictly_smaller_element() {
    let elements = set(&[2, 4, 6]);
    assert_eq!(
        elements.previous(&6),
        Ok(Some(&4)),
        "predecessor of a member"
    );
    assert_eq!(
        elements.previous(&5),
        Ok(Some(&4)),
        "predecessor of a non-member"
    );
}

#[test]
fn previous_before_the_first_element_is_none() {
    let elements = set(&[2, 4]);
    assert_eq!(elements.previous(&2), Ok(None), "CST_FAILED");
}

#[test]
fn previous_on_an_empty_set_fails() {
    let elements: SortedSet<u32> = SortedSet::new();
    assert_eq!(
        elements.previous(&1),
        Err(SetError::EmptySet),
        "cst_error code 2"
    );
}

#[test]
fn disjoint_sets_share_nothing() {
    assert!(set(&[1, 3]).is_disjoint(&set(&[2, 4])), "no common element");
    assert!(!set(&[1, 3]).is_disjoint(&set(&[3, 4])), "3 is shared");
}

#[test]
fn union_merges_both_sets() {
    assert_eq!(
        values(&set(&[1, 3]).union(&set(&[2, 3]))),
        [1, 2, 3],
        "union"
    );
}

#[test]
fn intersection_keeps_common_elements() {
    assert_eq!(
        values(&set(&[1, 2, 3]).intersection(&set(&[2, 3, 4]))),
        [2, 3],
        "intersection"
    );
}

#[test]
fn complement_returns_the_first_set_minus_the_second() {
    let complement = set(&[1, 2, 3]).complement(&set(&[2]));
    assert_eq!(values(&complement.remainder), [1, 3], "remainder");
    assert!(complement.excess.is_empty(), "nothing in excess");
}

#[test]
fn complement_reports_elements_missing_from_the_first_set() {
    let complement = set(&[1, 3]).complement(&set(&[0, 3, 5]));
    assert_eq!(
        values(&complement.remainder),
        [1],
        "remainder is still produced"
    );
    assert_eq!(
        values(&complement.excess),
        [0, 5],
        "cst_error code 5 elements"
    );
}

#[test]
fn set_equality_is_element_equality() {
    assert_eq!(set(&[2, 1]), set(&[1, 2]), "cst_SetCompare returns 0");
    assert_ne!(set(&[1]), set(&[1, 2]), "cst_SetCompare returns 1");
}

#[test]
fn errors_explain_themselves() {
    assert_eq!(
        SetError::EmptySet.to_string(),
        "the set is empty",
        "empty set message"
    );
    assert_eq!(
        SetError::ElementNotFound.to_string(),
        "the element is not in the set",
        "missing element message"
    );
}
