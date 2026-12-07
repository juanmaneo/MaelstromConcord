//! Iterative minimum-spanning-tree updates used by `flute_mr`.
//!
//! This ports `mst_from_heap` and `update_dist2` from the upstream FLUTE 3.1
//! implementation. All state is owned by a single routing call.

use crate::maelstrom::Unit;

use super::Tree;

#[derive(Clone, Copy)]
struct Edge {
    from: usize,
    to: usize,
}

/// Rebuilds the rooted MST from the retained candidate-edge graph.
pub(super) fn mst_from_heap(
    degree: usize,
    distances: &[Vec<Unit>],
    seed: (usize, usize),
    neighbors: &[Vec<usize>],
) -> Vec<usize> {
    let mut tree_id = vec![0usize; degree];
    let mut edges = Vec::with_capacity(2 * degree - 2);
    let mut heap = Vec::<Edge>::new();
    let mut node1 = seed.0;
    let mut node2 = seed.1;
    tree_id[node1] = 1;
    tree_id[node2] = 1;
    edges.extend([node1, node2]);
    push_edge(
        &mut heap,
        Edge {
            from: node1,
            to: node2,
        },
        distances,
    );

    for &neighbor in neighbors[node1].iter().rev() {
        if tree_id[neighbor] == 0 {
            push_edge(
                &mut heap,
                Edge {
                    from: node1,
                    to: neighbor,
                },
                distances,
            );
        }
    }

    for _ in 1..degree - 1 {
        for &neighbor in neighbors[node2].iter().rev() {
            if tree_id[neighbor] == 0 {
                push_edge(
                    &mut heap,
                    Edge {
                        from: node2,
                        to: neighbor,
                    },
                    distances,
                );
            }
        }

        let edge = loop {
            let edge = pop_edge(&mut heap, distances, &tree_id);
            if tree_id[edge.to] == 0 {
                break edge;
            }
        };
        node1 = edge.from;
        node2 = edge.to;
        tree_id[node2] = tree_id[node1];
        edges.extend([node1, node2]);
    }
    edges
}

fn push_edge(heap: &mut Vec<Edge>, edge: Edge, distances: &[Vec<Unit>]) {
    heap.push(edge);
    let mut i = heap.len() - 1;
    while i > 0 {
        let parent = (i - 1) / 2;
        if distances[heap[i].from][heap[i].to] >= distances[heap[parent].from][heap[parent].to] {
            break;
        }
        heap.swap(i, parent);
        i = parent;
    }
}

fn pop_edge(heap: &mut Vec<Edge>, distances: &[Vec<Unit>], tree_id: &[usize]) -> Edge {
    let root = heap[0];
    while heap.len() > 1 && tree_id[heap.last().unwrap().to] != 0 {
        heap.pop();
    }
    if heap.len() > 1 {
        let last = heap.pop().expect("MST candidate heap is nonempty");
        heap[0] = last;
        let mut i = 0;
        loop {
            let left = 2 * i + 1;
            if left >= heap.len() {
                break;
            }
            let right = left + 1;
            let child = if right < heap.len()
                && distances[heap[left].from][heap[left].to]
                    >= distances[heap[right].from][heap[right].to]
            {
                right
            } else {
                left
            };
            if distances[heap[child].from][heap[child].to] >= distances[heap[i].from][heap[i].to] {
                break;
            }
            heap.swap(i, child);
            i = child;
        }
    } else {
        heap.pop();
    }
    root
}

/// Adds promising inter-component links from pairs of tree edges, updating the
/// next seed edge exactly when a strictly shorter candidate is discovered.
pub(super) fn update_dist2(
    tree: &Tree,
    distances: &mut [Vec<Unit>],
    longest: Unit,
    seed: &mut (usize, usize),
    neighbors: &mut [Vec<usize>],
) {
    let degree = tree.deg;
    let branch_count = 2 * degree - 2;
    let mut is_pin = vec![None; branch_count];
    let mut host = vec![None; branch_count];

    for i in 0..degree {
        let n = tree.branch[i].neighbor;
        if is_pin[n].is_none()
            && tree.branch[n].x == tree.branch[i].x
            && tree.branch[n].y == tree.branch[i].y
        {
            is_pin[n] = Some(i);
        }
        host[i] = Some(i);
        if is_pin[n] == Some(i) {
            host[n] = host[i];
        }
    }

    let mut component = (0..branch_count).collect::<Vec<_>>();
    for i in 0..branch_count {
        let n = tree.branch[i].neighbor;
        if is_pin[n].is_some() || n == i {
            continue;
        }
        if component[i] < component[n] {
            component[n] = component[i];
        } else {
            component[i] = component[n];
        }
    }
    for i in 0..branch_count {
        while component[i] != component[component[i]] {
            component[i] = component[component[i]];
        }
    }

    let mut min_x = tree.branch[0].x;
    let mut max_x = min_x;
    let mut min_y = tree.branch[0].y;
    let mut max_y = min_y;
    for branch in tree.branch.iter().take(degree) {
        min_x = min_x.min(branch.x);
        max_x = max_x.max(branch.x);
        min_y = min_y.min(branch.y);
        max_y = max_y.max(branch.y);
    }
    let threshold_x = ((max_x - min_x) / 4).min(longest);
    let threshold_y = ((max_y - min_y) / 4).min(longest);

    let mut ordered = (0..branch_count).collect::<Vec<_>>();
    ordered.sort_by_key(|&i| tree.branch[i].x.min(tree.branch[tree.branch[i].neighbor].x));

    let mut min_distance = distances[seed.0][seed.1];
    for u in 0..branch_count {
        let i = ordered[u];
        let n = tree.branch[i].neighbor;
        let (node1, node2) = (host[i], host[n]);
        if node1.is_none() && node2.is_none() {
            continue;
        }
        let (x3, x4) = ordered_pair(tree.branch[i].x, tree.branch[n].x);
        let (y3, y4) = ordered_pair(tree.branch[i].y, tree.branch[n].y);

        for &j in ordered.iter().skip(u + 1) {
            if component[i] == component[j]
                || (tree.branch[i].x - tree.branch[j].x).abs() > threshold_x
                || (tree.branch[i].y - tree.branch[j].y).abs() > threshold_y
            {
                continue;
            }
            let m = tree.branch[j].neighbor;
            let (node3, node4) = (host[j], host[m]);
            if node3.is_none() && node4.is_none() {
                continue;
            }
            let (x1, x2) = ordered_pair(tree.branch[j].x, tree.branch[m].x);
            let (y1, y2) = ordered_pair(tree.branch[j].y, tree.branch[m].y);
            let mut gap = if x2 < x3 {
                x3 - x2
            } else if x4 < x1 {
                x1 - x4
            } else {
                0
            };
            if gap >= threshold_x {
                break;
            }
            gap += if y2 < y3 {
                y3 - y2
            } else if y4 < y1 {
                y1 - y4
            } else {
                0
            };
            if gap >= longest {
                continue;
            }

            let (p1, p2) = closest_hosts(tree, distances, (node1, node2), (node3, node4));
            if gap < distances[p1][p2] {
                distances[p1][p2] = gap;
                distances[p2][p1] = gap;
                neighbors[p1].push(p2);
                neighbors[p2].push(p1);
                if gap < min_distance {
                    min_distance = gap;
                    *seed = (p1, p2);
                }
            }
        }
    }
}

fn ordered_pair(a: Unit, b: Unit) -> (Unit, Unit) {
    if a <= b { (a, b) } else { (b, a) }
}

fn closest_hosts(
    tree: &Tree,
    distances: &mut [Vec<Unit>],
    first: (Option<usize>, Option<usize>),
    second: (Option<usize>, Option<usize>),
) -> (usize, usize) {
    let first_host = match first {
        (Some(a), None) | (None, Some(a)) => Some(a),
        (Some(_), Some(_)) => None,
        (None, None) => unreachable!("candidate edge has a real endpoint"),
    };
    let second_host = match second {
        (Some(a), None) | (None, Some(a)) => Some(a),
        (Some(_), Some(_)) => None,
        (None, None) => unreachable!("candidate edge has a real endpoint"),
    };

    match (first_host, second_host) {
        (Some(a), None) => {
            let (Some(c), Some(d)) = second else {
                unreachable!("second edge has two real endpoints")
            };
            set_manhattan(tree, distances, a, c);
            set_manhattan(tree, distances, a, d);
            (
                a,
                if distances[a][c] <= distances[a][d] {
                    c
                } else {
                    d
                },
            )
        }
        (None, Some(c)) => {
            let (Some(a), Some(b)) = first else {
                unreachable!("first edge has two real endpoints")
            };
            set_manhattan(tree, distances, a, c);
            set_manhattan(tree, distances, b, c);
            (
                if distances[a][c] <= distances[b][c] {
                    a
                } else {
                    b
                },
                c,
            )
        }
        (None, None) => {
            let (Some(a), Some(b)) = first else {
                unreachable!("first edge has two real endpoints")
            };
            let (Some(c), Some(d)) = second else {
                unreachable!("second edge has two real endpoints")
            };
            for (p, q) in [(a, c), (a, d), (b, c), (b, d)] {
                set_manhattan(tree, distances, p, q);
            }
            let mut pair = (a, c);
            let mut smallest = distances[a][c];
            if distances[b][c] < smallest {
                pair = (b, c);
                smallest = distances[b][c];
            }
            if distances[a][d] < smallest {
                pair = (a, d);
                smallest = distances[a][d];
            }
            if distances[b][d] < smallest {
                pair = (b, d);
            }
            pair
        }
        (Some(a), Some(c)) => {
            set_manhattan(tree, distances, a, c);
            (a, c)
        }
    }
}

fn set_manhattan(tree: &Tree, distances: &mut [Vec<Unit>], a: usize, b: usize) {
    distances[a][b] =
        (tree.branch[a].x - tree.branch[b].x).abs() + (tree.branch[a].y - tree.branch[b].y).abs();
}
