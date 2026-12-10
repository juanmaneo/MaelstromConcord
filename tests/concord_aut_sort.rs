use maelstrom_concord::concord::aut::{sort_aut_array, sort_aut_array_by};

#[test]
fn sort_indices_are_descending_without_changing_values() {
    let values = [7, -3, 12, 0];
    assert_eq!(
        sort_aut_array(&values),
        vec![2, 0, 3, 1],
        "indices should order values descending"
    );
    assert_eq!(values, [7, -3, 12, 0], "sorting should not modify values");
}

#[test]
fn equal_values_follow_alliance_heap_order() {
    assert_eq!(
        sort_aut_array(&[5, 5, 5, 5]),
        vec![1, 2, 3, 0],
        "ties should follow Alliance heap swaps"
    );
}

#[test]
fn larger_input_matches_alliance_heap_order() {
    assert_eq!(
        sort_aut_array(&[3, 1, 4, 1, 5, 9, 2, 6]),
        vec![5, 7, 4, 2, 0, 6, 3, 1],
        "ties should follow the Alliance heap order recorded from C"
    );
}

#[test]
fn empty_and_singleton_arrays_are_supported() {
    assert_eq!(
        sort_aut_array(&[]),
        Vec::<usize>::new(),
        "empty input should produce no indices"
    );
    assert_eq!(
        sort_aut_array(&[42]),
        vec![0],
        "singleton input should produce its index"
    );
}

#[test]
fn default_comparison_handles_extreme_values() {
    assert_eq!(
        sort_aut_array(&[i64::MIN, 0, i64::MAX]),
        vec![2, 1, 0],
        "comparison should not overflow"
    );
}

#[test]
fn custom_comparator_controls_index_order() {
    let values = ["pear", "fig", "watermelon", "plum"];
    assert_eq!(
        sort_aut_array_by(&values, |left, right| left.len().cmp(&right.len())),
        vec![2, 0, 3, 1],
        "custom comparison should order by descending length with Alliance ties"
    );
}
