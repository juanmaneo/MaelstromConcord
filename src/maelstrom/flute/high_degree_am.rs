//! Helpers for the high-degree AM search (`flute_am`) in `flute_mst.cpp`.

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

use super::high_degree_mr::build_rmst;
use super::{Branch, Flute, FluteError, Tree};

#[derive(Debug, PartialEq, Eq)]
struct AmPartition {
    x: Vec<Unit>,
    y: Vec<Unit>,
    s: Vec<usize>,
    order: Vec<usize>,
}

#[derive(Debug, PartialEq, Eq)]
struct AmPartitions {
    trees: [AmPartition; 2],
    super_root: usize,
    child_root: usize,
}

/// Finds the incoming RMST edge whose child subtree is closest to half the
/// pins. The returned pair is `(parent, child)`.
///
/// This follows `flute_am`: subtree sizes start at one, each rooted edge is
/// accumulated in reverse order, and the first node with the smallest absolute
/// difference from integer `degree / 2` wins. The RMST root has no incoming
/// edge, so it cannot be returned as a cut.
fn balanced_rmst_cut(degree: usize, edges: &[usize]) -> Option<(usize, usize)> {
    assert!(degree >= 2);
    assert_eq!(edges.len(), 2 * degree - 2);

    let mut subtree_size = vec![1usize; degree];
    for edge in edges.as_chunks::<2>().0.iter().rev() {
        let [parent, child] = *edge;
        subtree_size[parent] += subtree_size[child];
    }

    let target = degree / 2;
    let mut selected = 0;
    let mut smallest_gap = subtree_size[0].abs_diff(target);
    for (node, &size) in subtree_size.iter().enumerate().skip(1) {
        let gap = size.abs_diff(target);
        if gap < smallest_gap {
            selected = node;
            smallest_gap = gap;
        }
    }

    edges
        .as_chunks::<2>()
        .0
        .iter()
        .rev()
        .find(|edge| edge[1] == selected)
        .map(|edge| (edge[0], edge[1]))
}

/// Builds the two AM subtree inputs after cutting the balanced RMST edge.
/// `tree_id` starts with the in-RMST markers produced by `build_rmst`.
fn partition_rmst(
    degree: usize,
    xs: &[Unit],
    ys: &[Unit],
    s: &[usize],
    edges: &[usize],
    mut tree_id: Vec<usize>,
) -> AmPartitions {
    assert!(xs.len() >= degree);
    assert!(ys.len() >= degree);
    assert!(s.len() >= degree);
    assert_eq!(tree_id.len(), degree);

    let (super_root, child_root) =
        balanced_rmst_cut(degree, edges).expect("the selected RMST cut has an incoming edge");
    let root = edges[0];
    let mut is_super_root = vec![false; degree];
    is_super_root[super_root] = true;

    let mut tree_size = vec![1usize; degree];
    for edge in edges.as_chunks::<2>().0.iter().rev() {
        let [parent, child] = *edge;
        tree_size[parent] += tree_size[child];
    }
    tree_size[root] -= tree_size[child_root];
    tree_size[child_root] += 1;

    tree_id[child_root] = 2;
    for edge in edges.as_chunks::<2>().0 {
        let [parent, child] = *edge;
        if tree_id[child] == 1 {
            tree_id[child] = tree_id[parent];
        }
    }

    let mut si = vec![0usize; degree];
    for i in 0..degree {
        si[s[i]] = i;
    }

    let sizes = [tree_size[root], tree_size[child_root]];
    let mut trees = [
        AmPartition {
            x: Vec::with_capacity(sizes[0]),
            y: Vec::with_capacity(sizes[0]),
            s: Vec::with_capacity(sizes[0]),
            order: Vec::with_capacity(sizes[0]),
        },
        AmPartition {
            x: Vec::with_capacity(sizes[1]),
            y: Vec::with_capacity(sizes[1]),
            s: Vec::with_capacity(sizes[1]),
            order: Vec::with_capacity(sizes[1]),
        },
    ];
    let mut xmap = vec![0usize; degree + 2];
    let mut idx = [0usize; 2];

    for i in 0..degree {
        let tid = tree_id[si[i]] - 1;
        let j = idx[tid];
        idx[tid] += 1;
        trees[tid].x.push(xs[i]);
        xmap[i] = j;

        if is_super_root[si[i]] {
            let child_j = idx[1];
            idx[1] += 1;
            trees[1].x.push(xs[i]);
            xmap[degree + 1] = child_j;
        }
    }

    idx.fill(0);
    for i in 0..degree {
        let tid = tree_id[i] - 1;
        idx[tid] += 1;
        trees[tid].y.push(ys[i]);
        trees[tid].s.push(xmap[s[i]]);
        trees[tid].order.push(i);

        if is_super_root[i] {
            idx[1] += 1;
            trees[1].y.push(ys[i]);
            trees[1].s.push(xmap[degree + 1]);
            trees[1].order.push(i);
        }
    }

    AmPartitions {
        trees,
        super_root,
        child_root,
    }
}

impl Flute<'_> {
    /// High-degree FLUTE search (`flutes_HD` -> `flute_am`).
    pub(super) fn flutes_hd_am(
        &self,
        degree: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        accuracy: i32,
    ) -> Result<Tree, FluteError> {
        assert!((2..=super::MAXD).contains(&degree));
        let points: Vec<Point> = (0..degree).map(|i| Point::new(xs[s[i]], ys[i])).collect();
        let (edges, tree_id) = build_rmst(&points);
        let partitions = partition_rmst(degree, xs, ys, s, &edges, tree_id);
        let [partition1, partition2] = partitions.trees;

        let tree1 = if partition1.x.len() <= 1 {
            Tree {
                deg: 0,
                length: 0,
                branch: Vec::new(),
            }
        } else {
            self.flutes_alld(
                partition1.x.len(),
                &partition1.x,
                &partition1.y,
                &partition1.s,
                accuracy,
            )?
        };
        let tree2 = if partition2.x.len() <= 1 {
            Tree {
                deg: 0,
                length: 0,
                branch: Vec::new(),
            }
        } else {
            self.flutes_alld(
                partition2.x.len(),
                &partition2.x,
                &partition2.y,
                &partition2.s,
                accuracy,
            )?
        };

        let mut order1 = partition1.order;
        let order2 = partition2.order;
        let cx = xs[s[partitions.super_root]];
        let cy = ys[partitions.super_root];
        Ok(xmerge_trees(tree1, tree2, &mut order1, &order2, cx, cy))
    }
}

#[derive(Debug)]
struct AmNode {
    parent: Option<usize>,
    children: Vec<usize>,
    order: isize,
    id: usize,
    mark: usize,
    x: Unit,
    y: Unit,
    branch_len: Unit,
    longest_len: Unit,
    longest_edge: usize,
}

impl AmNode {
    fn new(x: Unit, y: Unit, order: isize, id: usize, mark: usize) -> Self {
        Self {
            parent: None,
            children: Vec::new(),
            order,
            id,
            mark,
            x,
            y,
            branch_len: 0,
            longest_len: 0,
            longest_edge: 0,
        }
    }
}

fn manhattan(a: &AmNode, b: &AmNode) -> Unit {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

/// Reverses the path from the matching pin to the current root, as `redirect`.
fn redirect(tree: &mut Tree, cx: Unit, cy: Unit) {
    let root = (1..tree.deg)
        .find(|&i| tree.branch[i].x == cx && tree.branch[i].y == cy)
        .unwrap_or(0);

    let mut previous = root;
    let mut current = tree.branch[root].neighbor;
    let mut next = tree.branch[current].neighbor;
    while current != next {
        tree.branch[current].neighbor = previous;
        previous = current;
        current = next;
        next = tree.branch[current].neighbor;
    }
    tree.branch[current].neighbor = previous;
    tree.branch[root].neighbor = root;
}

/// Creates an indexed rooted representation of a routing tree.
fn create_rooted_tree(
    tree: &Tree,
    order: &[usize],
    id: usize,
    mark: usize,
    nodes: &mut Vec<AmNode>,
) -> usize {
    let dd = 2 * tree.deg - 2;
    let mut mapping = vec![None; dd];
    let mut root = None;

    for (i, branch) in tree.branch.iter().enumerate() {
        if branch.neighbor == i && i >= tree.deg {
            continue;
        }
        let node = nodes.len();
        mapping[i] = Some(node);
        nodes.push(AmNode::new(
            branch.x,
            branch.y,
            if i < tree.deg { order[i] as isize } else { -1 },
            id,
            mark,
        ));
        if branch.neighbor == i {
            root = Some(node);
        }
    }

    for (i, branch) in tree.branch.iter().enumerate() {
        let Some(node) = mapping[i] else {
            continue;
        };
        if branch.neighbor != i {
            let parent = mapping[branch.neighbor].expect("branch parent exists in rooted tree");
            nodes[node].parent = Some(parent);
            nodes[parent].children.push(node);
        }
    }

    let root = root.expect("routing tree has a pin root");
    update_subtree(nodes, root, None);
    root
}

/// Recomputes edge lengths and each node's longest edge to its root.
fn update_subtree(nodes: &mut [AmNode], root: usize, id: Option<usize>) {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        nodes[node].longest_edge = node;
        let parent = nodes[node].parent;
        if let Some(parent) = parent {
            let edge_len = manhattan(&nodes[node], &nodes[parent]);
            nodes[node].branch_len = edge_len;
            nodes[node].longest_len = edge_len;
            if edge_len < nodes[parent].longest_len {
                nodes[node].longest_len = nodes[parent].longest_len;
                nodes[node].longest_edge = nodes[parent].longest_edge;
            }
        } else {
            nodes[node].longest_len = 0;
        }
        if let Some(id) = id {
            nodes[node].id = id;
        }
        pending.extend(nodes[node].children.iter().copied());
    }
}

fn remove_child(nodes: &mut [AmNode], parent: usize, child: usize) {
    let position = nodes[parent]
        .children
        .iter()
        .position(|&node| node == child)
        .expect("parent contains its child");
    nodes[parent].children.remove(position);
}

fn clean_tree(nodes: &mut [AmNode], root: usize) {
    let mut pending = vec![root];
    let mut next = 0;
    while next < pending.len() {
        let node = pending[next];
        next += 1;
        pending.extend(nodes[node].children.iter().copied());

        let Some(parent) = nodes[node].parent else {
            continue;
        };
        if nodes[node].order >= 0 {
            continue;
        }
        match nodes[node].children.as_slice() {
            [] => {
                remove_child(nodes, parent, node);
                nodes[node].parent = None;
            }
            [child] => {
                let child = *child;
                nodes[child].parent = Some(parent);
                nodes[parent].children.push(child);
                remove_child(nodes, parent, node);
                nodes[node].parent = None;
                nodes[node].children.clear();
            }
            _ => {}
        }
    }
}

fn collect_nodes(nodes: &[AmNode], root: usize, output: &mut Vec<usize>) {
    let start = output.len();
    output.push(root);
    let mut next = start;
    while next < output.len() {
        let node = output[next];
        next += 1;
        output.extend(nodes[node].children.iter().copied());
    }
}

/// Joins two rooted trees at their common pin and emits the compact branch table.
fn merge_rooted_trees(
    nodes: &mut [AmNode],
    root1: usize,
    root2: usize,
    order1: &mut [usize],
) -> Tree {
    let children = std::mem::take(&mut nodes[root2].children);
    for child in children {
        nodes[child].parent = Some(root1);
        nodes[root1].children.push(child);
    }
    nodes[root2].parent = None;
    clean_tree(nodes, root1);

    let mut pending = vec![root1];
    let mut next = 0;
    let mut pins = Vec::new();
    let mut steiners = Vec::new();
    while next < pending.len() {
        let node = pending[next];
        next += 1;
        if nodes[node].order < 0 {
            match nodes[node].children.as_slice() {
                [child] => {
                    let child = *child;
                    nodes[child].parent = nodes[node].parent;
                    pending.push(child);
                    nodes[node].parent = None;
                    nodes[node].children.clear();
                    continue;
                }
                [] => {
                    nodes[node].parent = None;
                    continue;
                }
                _ => steiners.push(node),
            }
        } else {
            pins.push(node);
        }
        pending.extend(nodes[node].children.iter().copied());
    }
    pins.sort_by_key(|&node| nodes[node].order);

    for (id, &node) in pins.iter().chain(&steiners).enumerate() {
        nodes[node].id = id;
    }

    let degree = pins.len();
    let branch_count = 2 * degree - 2;
    let mut branch = vec![Branch::default(); branch_count];
    for (i, item) in branch.iter_mut().enumerate() {
        item.x = nodes[root1].x;
        item.y = nodes[root1].y;
        item.neighbor = i;
    }
    let mut redundant = pins.len() + steiners.len();
    branch[nodes[root1].id].neighbor = usize::MAX;

    for &node in &pins {
        let id = nodes[node].id;
        if nodes[node].order >= 0 {
            order1[id] = nodes[node].order as usize;
        }
        branch[id].x = nodes[node].x;
        branch[id].y = nodes[node].y;
        if let Some(parent) = nodes[node].parent {
            let parent_id = nodes[parent].id;
            if parent_id >= degree {
                branch[id].neighbor = parent_id;
            } else {
                branch[id].neighbor = redundant;
                branch[parent_id].neighbor = redundant;
                branch[redundant] = Branch {
                    x: nodes[parent].x,
                    y: nodes[parent].y,
                    neighbor: redundant,
                };
                redundant += 1;
            }
        }
    }

    for &node in &steiners {
        let id = nodes[node].id;
        branch[id].x = nodes[node].x;
        branch[id].y = nodes[node].y;
        let parent = nodes[node].parent.expect("Steiner node has a parent");
        let parent_id = nodes[parent].id;
        if parent_id < degree {
            if branch[parent_id].neighbor == usize::MAX {
                branch[parent_id].neighbor = id;
                branch[id].neighbor = id;
            } else {
                let existing = branch[parent_id].neighbor;
                if branch[parent_id].x == branch[existing].x
                    && branch[parent_id].y == branch[existing].y
                {
                    branch[id].neighbor = existing;
                } else {
                    branch[redundant] = Branch {
                        x: branch[parent_id].x,
                        y: branch[parent_id].y,
                        neighbor: branch[parent_id].neighbor,
                    };
                    branch[parent_id].neighbor = redundant;
                    branch[id].neighbor = redundant;
                    redundant += 1;
                }
            }
        } else {
            branch[id].neighbor = parent_id;
        }
    }

    let length = branch
        .iter()
        .map(|item| {
            let neighbor = branch[item.neighbor];
            (item.x - neighbor.x).abs() + (item.y - neighbor.y).abs()
        })
        .sum();
    Tree {
        deg: degree,
        length,
        branch,
    }
}

fn critical_edge(
    nodes: &mut [AmNode],
    n1: usize,
    n2: usize,
    current_mark: &mut usize,
) -> (usize, Unit, bool) {
    if nodes[n1].id != nodes[n2].id {
        let parent = nodes[n1].parent;
        if let Some(parent) = parent
            && nodes[parent].longest_len > nodes[n2].longest_len
        {
            return (nodes[parent].longest_edge, nodes[parent].longest_len, false);
        }
        return (nodes[n2].longest_edge, nodes[n2].longest_len, true);
    }

    *current_mark += 1;
    let mark = *current_mark;
    let mut current = Some(n1);
    while let Some(node) = current {
        nodes[node].mark = mark;
        current = nodes[node].parent;
    }

    let mut lca = Some(n2);
    while let Some(node) = lca {
        if nodes[node].mark == mark {
            break;
        }
        nodes[node].mark = mark;
        lca = nodes[node].parent;
    }

    let Some(lca) = lca else {
        let parent = nodes[n1].parent;
        if let Some(parent) = parent
            && nodes[parent].longest_len > nodes[n2].longest_len
        {
            return (nodes[parent].longest_edge, nodes[parent].longest_len, false);
        }
        return (nodes[n2].longest_edge, nodes[n2].longest_len, true);
    };

    if lca == n1 || nodes[n1].parent == Some(lca) || lca == n2 {
        let (mut length, mut edge, mut current, n2_to_n1) = if lca != n2 {
            (nodes[n2].branch_len, n2, nodes[n2].parent, true)
        } else {
            (nodes[n1].branch_len, n1, nodes[n1].parent, false)
        };
        while current != Some(lca) {
            let node = current.expect("LCA lies on the current ancestor chain");
            if length < nodes[node].branch_len {
                length = nodes[node].branch_len;
                edge = node;
            }
            current = nodes[node].parent;
        }
        return (edge, length, n2_to_n1);
    }

    let first_edge = nodes[n1].parent.expect("LCA is above n1");
    let mut length = nodes[first_edge].branch_len;
    let mut edge = first_edge;
    let mut n2_to_n1 = false;
    for (path, mut current) in [(0, first_edge), (1, n2)] {
        while current != lca {
            if length < nodes[current].branch_len {
                n2_to_n1 = path == 1;
                length = nodes[current].branch_len;
                edge = current;
            }
            current = nodes[current].parent.expect("LCA lies above both nodes");
        }
    }
    (edge, length, n2_to_n1)
}

fn splice2(nodes: &mut [AmNode], n1: usize, n2: usize, edge: usize) {
    let mut previous = n2;
    let mut current = nodes[n2].parent.expect("splice endpoint has a parent");
    let mut next = nodes[current].parent;
    while previous != edge {
        remove_child(nodes, current, previous);
        nodes[current].parent = Some(previous);
        nodes[previous].children.push(current);
        previous = current;
        current = next.expect("critical edge lies on the n2 ancestor chain");
        next = nodes[current].parent;
    }
    remove_child(nodes, current, previous);

    nodes[n2].parent = Some(n1);
    nodes[n1].children.push(n2);
    let id = nodes[n1]
        .parent
        .map(|parent| nodes[parent].id)
        .expect("splice target has a parent");
    update_subtree(nodes, n1, Some(id));
}

#[allow(clippy::too_many_arguments)]
fn cut_and_splice(
    nodes: &mut Vec<AmNode>,
    n1: usize,
    mut n2: usize,
    new_x: Unit,
    new_y: Unit,
    bounds: &mut [Unit; 4],
    mut edge: usize,
    n2_to_n1: bool,
    mark: usize,
) {
    let parent = nodes[n1].parent.expect("cut endpoint has a parent");
    remove_child(nodes, parent, n1);
    let new_node = nodes.len();
    nodes.push(AmNode::new(new_x, new_y, -1, nodes[n1].id, mark));
    nodes[new_node].parent = Some(parent);
    nodes[parent].children.push(new_node);
    nodes[n1].parent = Some(new_node);
    nodes[new_node].children.push(n1);
    nodes[new_node].longest_edge = nodes[n1].longest_edge;

    let (x1, y1) = (bounds[0], bounds[1]);
    if x1 == nodes[n1].x {
        bounds[2] = new_x;
    } else {
        bounds[0] = new_x;
    }
    if y1 == nodes[n1].y {
        bounds[3] = new_y;
    } else {
        bounds[1] = new_y;
    }

    if nodes[n2].order >= 0 {
        let mut shared = nodes[n2].parent.expect("pin endpoint has a parent");
        if nodes[shared].x != nodes[n2].x || nodes[shared].y != nodes[n2].y {
            let duplicate = nodes.len();
            let mut node = AmNode::new(nodes[n2].x, nodes[n2].y, -1, nodes[n2].id, mark);
            node.longest_edge = if nodes[n2].longest_edge == n2 {
                duplicate
            } else {
                nodes[n2].longest_edge
            };
            node.longest_len = nodes[n2].longest_len;
            node.branch_len = nodes[n2].branch_len;
            if edge == n2 {
                edge = duplicate;
            }
            nodes[n2].branch_len = 0;
            nodes.push(node);
            remove_child(nodes, shared, n2);
            nodes[shared].children.push(duplicate);
            nodes[duplicate].parent = Some(shared);
            nodes[n2].parent = Some(duplicate);
            nodes[duplicate].children.push(n2);
            shared = duplicate;
        }
        n2 = shared;
    }

    if n2_to_n1 {
        splice2(nodes, new_node, n2, edge);
    } else {
        splice2(nodes, n2, new_node, edge);
    }
}

/// Performs one ordered branch-exchange scan. `exchange_x` selects candidates
/// along x while visiting rows sorted by y; false swaps the axes.
#[allow(clippy::too_many_arguments)]
fn exchange_branches(
    nodes: &mut Vec<AmNode>,
    node_ids: &[usize],
    threshold_x: Unit,
    threshold_y: Unit,
    max_len: Unit,
    exchange_x: bool,
    current_mark: &mut usize,
) -> Unit {
    let row_coord = |node: usize, nodes: &[AmNode]| {
        if exchange_x {
            nodes[node].y
        } else {
            nodes[node].x
        }
    };
    let search_coord = |node: usize, nodes: &[AmNode]| {
        if exchange_x {
            nodes[node].x
        } else {
            nodes[node].y
        }
    };
    let mut header = vec![0usize];
    for i in 1..node_ids.len() {
        if row_coord(node_ids[i], nodes) != row_coord(node_ids[i - 1], nodes) {
            header.push(i);
        }
    }
    header.push(node_ids.len());
    let num_rows = header.len() - 1;

    let mut current_row = 0;
    let mut next_header = header[1];
    let mut gain = 0;
    for i in 0..node_ids.len() {
        while i >= next_header {
            current_row += 1;
            next_header = header[current_row + 1];
        }
        let n1 = node_ids[i];
        let Some(parent) = nodes[n1].parent else {
            continue;
        };
        if nodes[parent].x == nodes[n1].x && nodes[parent].y == nodes[n1].y {
            continue;
        }

        let (x1, x2) = if nodes[n1].x <= nodes[parent].x {
            (nodes[n1].x, nodes[parent].x)
        } else {
            (nodes[parent].x, nodes[n1].x)
        };
        let (y1, y2) = if nodes[n1].y <= nodes[parent].y {
            (nodes[n1].y, nodes[parent].y)
        } else {
            (nodes[parent].y, nodes[n1].y)
        };
        let (row_min, row_threshold) = if exchange_x {
            (y1, threshold_y)
        } else {
            (x1, threshold_x)
        };
        let mut bounds = [x1, y1, x2, y2];

        let mut row = 0;
        if current_row > 0 {
            row = current_row - 1;
            while row > 0 {
                if row_min - row_threshold > row_coord(node_ids[header[row]], nodes) {
                    row += 1;
                    break;
                }
                row -= 1;
            }
        }

        while row < num_rows
            && row_coord(node_ids[header[row]], nodes)
                <= (if exchange_x { bounds[3] } else { bounds[2] }) + row_threshold
        {
            let mut start = header[row];
            let mut end = header[row + 1];
            while start < end {
                let middle = (start + end) / 2;
                if search_coord(node_ids[middle], nodes)
                    <= (if exchange_x { bounds[0] } else { bounds[1] })
                {
                    start = middle + 1;
                } else {
                    end = middle;
                }
            }
            if start >= header[row + 1] {
                row += 1;
                continue;
            }
            let n2 = node_ids[start];
            let Some(_) = nodes[n2].parent else {
                row += 1;
                continue;
            };

            let (perpendicular_gap, perpendicular_threshold) = if exchange_x {
                (nodes[n2].x - bounds[2], threshold_x)
            } else {
                (nodes[n2].y - bounds[3], threshold_y)
            };
            if perpendicular_gap.abs() > perpendicular_threshold {
                row += 1;
                continue;
            }

            let (min_dist, new_x, new_y) = if exchange_x {
                let (gap, new_x) = if perpendicular_gap < 0 {
                    (0, nodes[n2].x)
                } else {
                    (perpendicular_gap, bounds[2])
                };
                let (min_dist, new_y) = if nodes[n2].y < bounds[1] {
                    (gap + bounds[1] - nodes[n2].y, bounds[1])
                } else if nodes[n2].y > bounds[3] {
                    (gap + nodes[n2].y - bounds[3], bounds[3])
                } else {
                    (gap, nodes[n2].y)
                };
                (min_dist, new_x, new_y)
            } else {
                let (gap, new_y) = if perpendicular_gap < 0 {
                    (0, nodes[n2].y)
                } else {
                    (perpendicular_gap, bounds[3])
                };
                let (min_dist, new_x) = if nodes[n2].x < bounds[0] {
                    (gap + bounds[0] - nodes[n2].x, bounds[0])
                } else if nodes[n2].x > bounds[2] {
                    (gap + nodes[n2].x - bounds[2], bounds[2])
                } else {
                    (gap, nodes[n2].x)
                };
                (min_dist, new_x, new_y)
            };
            if min_dist == 0 || min_dist > max_len {
                row += 1;
                continue;
            }

            let (edge, length, n2_to_n1) = critical_edge(nodes, n1, n2, current_mark);
            if min_dist < length && edge != n1 {
                gain += length - min_dist;
                cut_and_splice(
                    nodes,
                    n1,
                    n2,
                    new_x,
                    new_y,
                    &mut bounds,
                    edge,
                    n2_to_n1,
                    *current_mark,
                );
            }
            row += 1;
        }
    }
    gain
}

fn compare_nodes_by_yx(left: usize, right: usize, nodes: &[AmNode]) -> std::cmp::Ordering {
    (nodes[left].y, nodes[left].x).cmp(&(nodes[right].y, nodes[right].x))
}

fn compare_nodes_by_xy(left: usize, right: usize, nodes: &[AmNode]) -> std::cmp::Ordering {
    (nodes[left].x, nodes[left].y).cmp(&(nodes[right].x, nodes[right].y))
}

/// Cross-exchanges branches and merges two trees rooted at their common pin.
fn xmerge_trees(
    mut tree1: Tree,
    mut tree2: Tree,
    order1: &mut Vec<usize>,
    order2: &[usize],
    cx: Unit,
    cy: Unit,
) -> Tree {
    if tree1.deg == 0 {
        order1.clear();
        order1.extend_from_slice(&order2[..tree2.deg]);
        return tree2;
    }
    if tree2.deg == 0 {
        return tree1;
    }

    redirect(&mut tree1, cx, cy);
    redirect(&mut tree2, cx, cy);

    let mut nodes = Vec::new();
    let root1 = create_rooted_tree(&tree1, order1, 1, 1, &mut nodes);
    let root2 = create_rooted_tree(&tree2, order2, 2, 2, &mut nodes);
    let mut current_mark = 2;
    let mut node_ids = Vec::with_capacity(nodes.len());
    collect_nodes(&nodes, root1, &mut node_ids);
    collect_nodes(&nodes, root2, &mut node_ids);
    node_ids.sort_by(|&left, &right| compare_nodes_by_yx(left, right, &nodes));

    let mut max_len = 0;
    let mut min_x = nodes[node_ids[0]].x;
    let mut max_x = min_x;
    for &node in &node_ids {
        if let Some(parent) = nodes[node].parent {
            max_len = max_len.max(manhattan(&nodes[node], &nodes[parent]));
        }
        if nodes[node].x < min_x {
            min_x = nodes[node].x;
        } else if nodes[node].x > max_x {
            max_x = nodes[node].x;
        }
    }
    let threshold_x = ((max_x - min_x) / 4).min(max_len);
    let threshold_y =
        ((nodes[*node_ids.last().unwrap()].y - nodes[node_ids[0]].y) / 4).min(max_len);

    let mut exchange_x = true;
    let mut rounds = (tree1.deg + tree2.deg) / 2;
    while rounds > 0 {
        let gain = exchange_branches(
            &mut nodes,
            &node_ids,
            threshold_x,
            threshold_y,
            max_len,
            exchange_x,
            &mut current_mark,
        );
        if gain <= 0 && !exchange_x {
            break;
        }
        rounds -= 1;
        if rounds == 0 {
            break;
        }

        node_ids.clear();
        collect_nodes(&nodes, root1, &mut node_ids);
        let root1_count = node_ids.len();
        if root1_count <= 1 {
            break;
        }
        collect_nodes(&nodes, root2, &mut node_ids);
        if node_ids.len() - root1_count <= 1 {
            break;
        }
        if exchange_x {
            node_ids.sort_by(|&left, &right| compare_nodes_by_xy(left, right, &nodes));
        } else {
            node_ids.sort_by(|&left, &right| compare_nodes_by_yx(left, right, &nodes));
        }
        exchange_x = !exchange_x;
    }

    order1.resize(tree1.deg + tree2.deg, 0);
    merge_rooted_trees(&mut nodes, root1, root2, order1)
}

#[cfg(test)]
mod tests {
    use super::{AmPartition, AmPartitions, balanced_rmst_cut, partition_rmst};

    #[test]
    fn balanced_cut_keeps_the_first_node_on_equal_gaps() {
        // Subtree sizes are [6, 4, 1, 2, 1, 1]. Nodes 1 and 3 are both
        // one pin away from half the degree; the oracle keeps node 1.
        let edges = [0, 1, 0, 2, 1, 3, 1, 4, 3, 5];
        assert_eq!(balanced_rmst_cut(6, &edges), Some((0, 1)));
    }

    #[test]
    fn balanced_cut_uses_integer_half_for_odd_degrees() {
        // With root 4, subtree sizes are [3, 2, 1, 1, 5]. `d / 2` is
        // integer 2 in the C source, so node 1 is selected rather than node 0.
        let edges = [4, 0, 4, 3, 0, 1, 1, 2];
        assert_eq!(balanced_rmst_cut(5, &edges), Some((0, 1)));
    }

    #[test]
    fn am_partition_duplicates_the_super_root_and_preserves_pin_mappings() {
        let edges = [4, 0, 4, 3, 0, 1, 1, 2];
        let result = partition_rmst(
            5,
            &[10, 20, 30, 40, 50],
            &[1, 2, 3, 4, 5],
            &[2, 0, 3, 1, 4],
            &edges,
            vec![1; 5],
        );

        assert_eq!(
            result,
            AmPartitions {
                trees: [
                    AmPartition {
                        x: vec![20, 30, 50],
                        y: vec![1, 4, 5],
                        s: vec![1, 0, 2],
                        order: vec![0, 3, 4],
                    },
                    AmPartition {
                        x: vec![10, 30, 40],
                        y: vec![1, 2, 3],
                        s: vec![1, 0, 2],
                        order: vec![0, 1, 2],
                    },
                ],
                super_root: 0,
                child_root: 1,
            }
        );
    }
}
