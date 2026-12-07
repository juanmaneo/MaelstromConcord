use maelstrom_concord::maelstrom::flute::dist::dist;
use maelstrom_concord::maelstrom::flute::heap::{Heap, HeapSlot};
use maelstrom_concord::maelstrom::flute::mst2::mst2;
use maelstrom_concord::maelstrom::flute::neighbors::{
    brute_force_nearest_neighbors, dq_nearest_neighbors,
};
use maelstrom_concord::maelstrom::point::Point;

/// One net from `tests/oracle/flute/leaves.cpp`.
struct LeafNet {
    points: Vec<Point>,
    neighbors: Vec<[Option<usize>; 8]>,
    parent: Vec<usize>,
}

fn parse_leaves(text: &str) -> Vec<LeafNet> {
    let mut nets = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(header) = line.strip_prefix("NET ") else {
            panic!("expected NET record, got {line:?}");
        };
        let n: usize = header
            .split("n=")
            .nth(1)
            .expect("n= field")
            .parse()
            .expect("point count");

        let points = (0..n)
            .map(|_| {
                let fields: Vec<i64> = lines
                    .next()
                    .expect("P record")
                    .strip_prefix("P ")
                    .expect("P prefix")
                    .split(' ')
                    .map(|f| f.parse().expect("coordinate"))
                    .collect();
                Point::new(fields[0], fields[1])
            })
            .collect();

        let neighbors = (0..n)
            .map(|i| {
                let fields: Vec<i64> = lines
                    .next()
                    .expect("NN record")
                    .strip_prefix("NN ")
                    .expect("NN prefix")
                    .split(' ')
                    .map(|f| f.parse().expect("neighbor"))
                    .collect();
                assert_eq!(fields[0], i as i64, "NN records out of order");
                let mut slots = [None; 8];
                for (slot, value) in slots.iter_mut().zip(&fields[1..]) {
                    *slot = usize::try_from(*value).ok();
                }
                slots
            })
            .collect();

        let parent = lines
            .next()
            .expect("PARENT record")
            .strip_prefix("PARENT")
            .expect("PARENT prefix")
            .split_whitespace()
            .map(|f| f.parse().expect("parent"))
            .collect();

        nets.push(LeafNet {
            points,
            neighbors,
            parent,
        });
    }
    nets
}

fn assert_matches_oracle(text: &str) {
    let nets = parse_leaves(text);
    assert!(!nets.is_empty());
    for (index, net) in nets.iter().enumerate() {
        assert_eq!(
            dq_nearest_neighbors(&net.points),
            net.neighbors,
            "nearest neighbors differ for net {index}"
        );
        assert_eq!(
            mst2(&net.points),
            net.parent,
            "MST parents differ for net {index}"
        );
    }
}

#[test]
fn nearest_neighbors_and_mst_match_oracle_on_tied_coordinates() {
    assert_matches_oracle(include_str!("fixtures/flute/oracle_leaves_ties.txt"));
}

#[test]
fn nearest_neighbors_and_mst_match_oracle_on_wide_coordinates() {
    assert_matches_oracle(include_str!("fixtures/flute/oracle_leaves_wide.txt"));
}

#[test]
fn dq_nearest_neighbors_agrees_with_brute_force_distances() {
    let nets = parse_leaves(include_str!("fixtures/flute/oracle_leaves_wide.txt"));
    for net in &nets {
        let brute = brute_force_nearest_neighbors(&net.points);
        for (i, slots) in net.neighbors.iter().enumerate() {
            for (oct, slot) in slots.iter().enumerate() {
                match (slot, brute[i][oct]) {
                    (None, None) => {}
                    (Some(j), Some(b)) => assert_eq!(
                        dist(net.points[i], net.points[*j]),
                        dist(net.points[i], net.points[b])
                    ),
                    other => panic!("neighbor presence differs: {other:?}"),
                }
            }
        }
    }
}

#[test]
fn dist_is_manhattan_distance() {
    assert_eq!(dist(Point::new(0, 0), Point::new(3, -4)), 7);
    assert_eq!(dist(Point::new(-2, 5), Point::new(-2, 5)), 0);
    assert_eq!(dist(Point::new(1, 1), Point::new(-1, -1)), 4);
}

#[test]
fn mst_of_empty_and_single_point_sets() {
    assert!(mst2(&[]).is_empty());
    assert_eq!(mst2(&[Point::new(5, 9)]), vec![0]);
    assert!(dq_nearest_neighbors(&[]).is_empty());
}

#[test]
fn heap_extracts_in_key_order_and_tracks_slots() {
    let mut heap = Heap::new(5);
    heap.insert(0, 40);
    heap.insert(1, 10);
    heap.insert(2, 30);
    heap.insert(3, 20);
    heap.decrease_key(0, 5);
    assert!(heap.in_heap(0));
    assert!(heap.never_seen(4));
    assert!(matches!(heap.slot(1), HeapSlot::InHeap(_)));

    let order: Vec<usize> = std::iter::from_fn(|| heap.delete_min()).collect();
    assert_eq!(order, vec![0, 1, 3, 2]);
    assert_eq!(heap.slot(0), HeapSlot::Visited);
    assert_eq!(heap.delete_min(), None);
}
