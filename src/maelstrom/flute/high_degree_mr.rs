//! Iterative high-degree FLUTE search (`flutes_HD` / `flute_mr`) within the
//! upstream `D2` degree bound. The MST partition and window merge follow
//! `flute/src/3.1/flute_mst.cpp`; all work state is owned by this call.

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

use super::high_degree_mr_iter::{mst_from_heap, update_dist2};
use super::mst2::mst2;
use super::{Branch, Flute, MAXD, Tree};

const TAU_BASE: f64 = 8.0;
const TAU_PER_ACCURACY: f64 = 1.3;

impl Flute<'_> {
    /// High-degree FLUTE search (`flutes_HD` -> `flute_mr`).
    pub(super) fn flutes_hd_mr(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        acc: i32,
    ) -> Tree {
        assert!((2..=MAXD).contains(&d));
        assert!(acc >= 1);

        let first_round = if acc <= 6 { 0 } else { acc - 6 };
        let subtree_accuracy = if acc <= 6 {
            acc
        } else {
            6 + ((acc - 5) / 4) * 2
        };
        let early_quit_criteria = (3 * first_round + 2) / 4;
        let points: Vec<Point> = (0..d).map(|i| Point::new(xs[s[i]], ys[i])).collect();
        let (mut edges, mut tree_id) = build_rmst(&points);
        let mut distances = vec![vec![0 as Unit; d]; d];
        let mut neighbors = vec![Vec::<usize>::new(); d];
        let mut seed = (edges[0], edges[1]);
        let mut best: Option<Tree> = None;
        let mut best_round = 0;

        for round in (0..=first_round).rev() {
            if round != first_round {
                edges = mst_from_heap(d, &distances, seed, &neighbors);

                tree_id.fill(1);
            }

            let mut longest = 0;
            if round != 0 {
                for links in &mut neighbors {
                    links.clear();
                }
                for &[a, b] in edges.as_chunks::<2>().0 {
                    neighbors[a].push(b);
                    neighbors[b].push(a);
                    let length = (xs[s[a]] - xs[s[b]]).abs() + (ys[a] - ys[b]).abs();
                    distances[a][b] = length;
                    distances[b][a] = length;
                    longest = longest.max(length);
                }
            }

            let tree = self.flutes_hd_mr_round(
                d,
                xs,
                ys,
                s,
                subtree_accuracy,
                edges.clone(),
                tree_id.clone(),
            );

            match &best {
                Some(current) if current.length < tree.length => {
                    if best_round - round >= early_quit_criteria {
                        break;
                    }
                }
                Some(current) if current.length == tree.length => best_round = round,
                _ => {
                    best = Some(tree.clone());
                    best_round = round;
                }
            }

            if round > 0 {
                update_dist2(&tree, &mut distances, longest, &mut seed, &mut neighbors);
            }
        }
        best.expect("the first MR round always produces a tree")
    }

    #[allow(clippy::too_many_arguments)]
    fn flutes_hd_mr_round(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        acc: i32,
        edges: Vec<usize>,
        mut tree_id: Vec<usize>,
    ) -> Tree {
        let mut is_super_root = vec![false; d];
        let mut tree_size = vec![1usize; d];
        let mut subroot = vec![edges[0]];
        let mut suproot = vec![edges[0]];

        // Edges are stored parent-first in traversal order. Walking them
        // backwards reproduces flute_mr's bottom-up subtree-size accounting.
        let tau = TAU_BASE + TAU_PER_ACCURACY * f64::from(acc);
        let mut edge = 2 * d - 4;
        loop {
            let node2 = edges[edge + 1];
            let node1 = edges[edge];
            let size = tree_size[node1] + tree_size[node2];
            if size as f64 >= tau {
                is_super_root[node1] = true;
                suproot.push(node1);
                subroot.push(node2);
            } else {
                tree_size[node1] = size;
            }
            if edge == 0 {
                break;
            }
            edge -= 2;
        }
        let num_subtree = subroot.len();

        for i in 1..num_subtree {
            tree_id[subroot[i]] = i + 1;
            tree_size[subroot[i]] += 1;
        }
        for &[node1, node2] in edges.as_chunks::<2>().0 {
            if tree_id[node2] == 1 {
                tree_id[node2] = tree_id[node1];
            }
        }

        let mut si = vec![0usize; d];
        for i in 0..d {
            si[s[i]] = i;
        }

        // Subtree inputs contain each partition's pins, plus one duplicated
        // super-root pin for every child partition attached to it.
        let mut offset = vec![0usize; num_subtree + 1];
        for i in 1..num_subtree {
            offset[i + 1] = offset[i] + tree_size[subroot[i - 1]];
        }
        let total = offset[num_subtree] + tree_size[subroot[num_subtree - 1]];
        let mut x = vec![0 as Unit; total];
        let mut y = vec![0 as Unit; total];
        let mut new_s = vec![0usize; total];
        let mut xmap = vec![0usize; d + num_subtree + 1];
        let mut idx = vec![0usize; num_subtree + 1];
        let mut order = vec![Vec::<usize>::new(); num_subtree];
        for i in 0..num_subtree {
            order[i].reserve(tree_size[subroot[i]]);
        }

        for i in 0..d {
            let tid = tree_id[si[i]];
            let j = idx[tid];
            idx[tid] += 1;
            x[offset[tid] + j] = xs[i];
            xmap[i] = j;

            if is_super_root[si[i]] {
                for (k, &root) in suproot.iter().take(num_subtree).enumerate().skip(1) {
                    if root == si[i] {
                        let child_tid = k + 1;
                        let child_j = idx[child_tid];
                        idx[child_tid] += 1;
                        x[offset[child_tid] + child_j] = xs[i];
                        xmap[d - 1 + child_tid] = child_j;
                    }
                }
            }
        }

        idx.fill(0);
        for i in 0..d {
            let tid = tree_id[i];
            let j = idx[tid];
            idx[tid] += 1;
            let pos = offset[tid] + j;
            y[pos] = ys[i];
            new_s[pos] = xmap[s[i]];
            order[tid - 1].push(i);

            if is_super_root[i] {
                for (k, &root) in suproot.iter().take(num_subtree).enumerate().skip(1) {
                    if root == i {
                        let child_tid = k + 1;
                        let child_j = idx[child_tid];
                        idx[child_tid] += 1;
                        let child_pos = offset[child_tid] + child_j;
                        y[child_pos] = ys[i];
                        new_s[child_pos] = xmap[d - 1 + child_tid];
                        order[child_tid - 1].push(i);
                    }
                }
            }
        }

        let mut subtrees = Vec::with_capacity(num_subtree);
        for i in 0..num_subtree {
            let degree = tree_size[subroot[i]];
            if degree <= 1 {
                subtrees.push(Tree {
                    deg: 0,
                    length: 0,
                    branch: Vec::new(),
                });
            } else {
                let start = offset[i + 1];
                let end = start + degree;
                subtrees.push(self.flutes_lmd(
                    degree,
                    &x[start..end],
                    &y[start..end],
                    &new_s[start..end],
                    acc,
                ));
            }
        }

        for i in 1..num_subtree {
            let root_tree = tree_id[suproot[i]] - 1;
            let child_tree = tree_id[subroot[i]] - 1;
            let (merged, merged_order) = wmergetree(
                self,
                subtrees[root_tree].clone(),
                subtrees[child_tree].clone(),
                &order[root_tree],
                &order[child_tree],
                xs[s[suproot[i]]],
                ys[suproot[i]],
                acc,
            );
            subtrees[child_tree] = Tree {
                deg: 0,
                length: 0,
                branch: Vec::new(),
            };
            subtrees[root_tree] = merged;
            order[root_tree] = merged_order;
        }

        subtrees.remove(0)
    }
}

/// Produces the rooted RMST edge sequence used by flute_mr, together with its
/// initial all-in-tree markers. Consecutive duplicate coordinates are retained
/// as a parent chain, matching build_rmst in the C implementation.
pub(super) fn build_rmst(points: &[Point]) -> (Vec<usize>, Vec<usize>) {
    let d = points.len();
    let mut unique = Vec::with_capacity(d);
    let mut original_to_unique = vec![0usize; d];
    let mut parent = vec![0usize; d];

    for (i, &point) in points.iter().enumerate() {
        if i > 0 && point == points[i - 1] {
            parent[i] = i - 1;
            original_to_unique[i] = original_to_unique[i - 1];
        } else {
            original_to_unique[i] = unique.len();
            unique.push(point);
        }
    }

    let unique_parent = mst2(&unique);
    for (u, &p) in unique_parent.iter().enumerate() {
        let original = original_to_unique
            .iter()
            .position(|&mapped| mapped == u)
            .expect("every unique RMST point has an original index");

        if u == p {
            parent[original] = original;
        } else {
            let parent_original = original_to_unique
                .iter()
                .position(|&mapped| mapped == p)
                .expect("every RMST parent has an original index");
            parent[original] = parent_original;
        }
    }

    let mut size = vec![1usize; d];
    for i in 0..d {
        size[parent[i]] += 1;
    }

    let mut in_mst = vec![false; d];
    let mut edges = vec![0usize; 2 * d - 2];
    let mut idx = (2 * d - 3) as isize;
    for i in 0..d {
        if in_mst[i] {
            continue;
        }
        let mut j = i;
        while size[j] <= 1 && idx > 0 {
            in_mst[j] = true;
            edges[idx as usize] = j;
            idx -= 1;
            edges[idx as usize] = parent[j];
            idx -= 1;
            j = parent[j];
            size[j] -= 1;
        }
    }
    in_mst[edges[0]] = true;
    (
        edges,
        in_mst
            .into_iter()
            .map(|is_in_tree| if is_in_tree { 1 } else { 0 })
            .collect(),
    )
}

/// Merges the two MST subtrees at their shared super-root using FLUTE's window
/// heuristic. `order*` map subtree pin order back to the original y order.
#[allow(clippy::too_many_arguments)]
fn wmergetree(
    flute: &Flute<'_>,
    mut t1: Tree,
    mut t2: Tree,
    order1: &[usize],
    order2: &[usize],
    cx: Unit,
    cy: Unit,
    acc: i32,
) -> (Tree, Vec<usize>) {
    if t1.deg == 0 {
        return (t2, order2.to_vec());
    }
    if t2.deg == 0 {
        return (t1, order1.to_vec());
    }

    let (d1, in_win1) = pick_win(&mut t1, cx, cy);
    let (d2, in_win2) = pick_win(&mut t2, cx, cy);
    let d = d1 + d2;

    if d < t1.deg + t2.deg {
        let ci = (0..t2.deg)
            .find(|&i| t2.branch[i].x == cx && t2.branch[i].y == cy)
            .expect("the second subtree contains the shared super-root pin");
        let degree = d - 1;
        let mut x = Vec::with_capacity(degree);
        let mut y = Vec::with_capacity(degree);
        let mut order = Vec::with_capacity(degree);
        let mut i1 = 0;
        let mut i2 = 0;

        while i1 < t1.deg && !in_win1[i1] {
            i1 += 1;
        }
        while i2 < t2.deg && (!in_win2[i2] || i2 == ci) {
            i2 += 1;
        }
        while i1 < t1.deg || i2 < t2.deg {
            if i2 >= t2.deg {
                while i1 < t1.deg {
                    if in_win1[i1] {
                        x.push(t1.branch[i1].x);
                        y.push(t1.branch[i1].y);
                        order.push(order1[i1]);
                    }
                    i1 += 1;
                }
            } else if i1 >= t1.deg {
                while i2 < t2.deg {
                    if in_win2[i2] && i2 != ci {
                        x.push(t2.branch[i2].x);
                        y.push(t2.branch[i2].y);
                        order.push(order2[i2]);
                    }
                    i2 += 1;
                }
            } else if order1[i1] < order2[i2] {
                x.push(t1.branch[i1].x);
                y.push(t1.branch[i1].y);
                order.push(order1[i1]);
                i1 += 1;
                while i1 < t1.deg && !in_win1[i1] {
                    i1 += 1;
                }
            } else {
                x.push(t2.branch[i2].x);
                y.push(t2.branch[i2].y);
                order.push(order2[i2]);
                i2 += 1;
                while i2 < t2.deg && (!in_win2[i2] || i2 == ci) {
                    i2 += 1;
                }
            }
        }
        debug_assert_eq!(x.len(), degree);

        let mut xrank: Vec<usize> = (0..degree).collect();
        for i in 0..degree {
            let mut min = i;
            for j in i + 1..degree {
                if x[xrank[j]] < x[xrank[min]] {
                    min = j;
                }
            }
            xrank.swap(i, min);
        }
        let mut s = vec![0usize; degree];
        for (rank, &index) in xrank.iter().enumerate() {
            s[index] = rank;
        }
        let mut xs = vec![0 as Unit; degree];
        for i in 0..degree {
            xs[i] = x[xrank[i]];
        }
        let ys = y;
        let t3 = flute.flutes_lmd(degree, &xs, &ys, &s, acc);
        let (merged, merged_order) = merge_into(t3, t2, &in_win2, d2, &order, order2);
        merge_into(merged, t1, &in_win1, d1, &merged_order, order1)
    } else if t2.deg > 2 {
        smergetree(t2, t1, order2, order1, cx, cy)
    } else {
        smergetree(t1, t2, order1, order2, cx, cy)
    }
}

/// Marks the connected component of a tree inside the window containing (cx,cy)
/// and redirects coincident pin/Steiner paths as in pickWin.
fn pick_win(t: &mut Tree, cx: Unit, cy: Unit) -> (usize, Vec<bool>) {
    let degree = t.deg;
    let dd = 2 * degree - 2;
    let mut in_win = vec![false; dd];
    if degree <= 3 {
        in_win.fill(true);
        return (degree, in_win);
    }

    let mut children = vec![Vec::new(); dd];
    let mut is_pin = vec![None; dd];
    for (i, branch) in t.branch.iter().enumerate().take(dd) {
        let n = branch.neighbor;
        if i != n {
            children[n].push(i);
        }
    }
    for i in 0..degree {
        let n = t.branch[i].neighbor;
        if is_pin[n].is_none() && t.branch[n].x == t.branch[i].x && t.branch[n].y == t.branch[i].y {
            is_pin[n] = Some(i);
        }
    }

    let mut stack = Vec::new();
    let mut count = 0;
    for i in 0..degree {
        let n = t.branch[i].neighbor;
        if t.branch[i].x == cx && t.branch[i].y == cy {
            in_win[i] = true;
            count += 1;
            if is_pin[n] == Some(i) {
                in_win[n] = true;
                stack.push(t.branch[n].neighbor);
                for &child in &children[n] {
                    if child != i {
                        stack.push(child);
                    }
                }
            } else {
                stack.push(n);
            }
        }
    }

    while let Some(i) = stack.pop() {
        if in_win[i] {
            continue;
        }
        in_win[i] = true;
        if i < degree {
            count += 1;
        } else if let Some(pin) = is_pin[i] {
            if !in_win[pin] {
                in_win[pin] = true;
                count += 1;
            }
        } else {
            let n = t.branch[i].neighbor;
            if n != i {
                stack.push(n);
            }
            stack.extend(children[i].iter().copied());
        }
    }

    for i in 0..degree {
        if !in_win[i] {
            continue;
        }
        let n = t.branch[i].neighbor;
        if is_pin[n] != Some(i) {
            continue;
        }
        let mut prev = n;
        let mut curr = t.branch[n].neighbor;
        let mut next = t.branch[curr].neighbor;
        while curr != next {
            t.branch[curr].neighbor = prev;
            prev = curr;
            curr = next;
            next = t.branch[curr].neighbor;
        }
        t.branch[curr].neighbor = prev;
        t.branch[n].neighbor = n;
    }
    debug_assert_eq!(
        count,
        in_win[..degree].iter().filter(|&&inside| inside).count(),
        "pick_win count must equal the number of selected pins"
    );
    (count, in_win)
}

/// Merges a tree containing a window with another subtree, retaining only the
/// non-common nodes and remapping the latter's branch indices.
fn merge_into(
    mut t1: Tree,
    t2: Tree,
    common: &[bool],
    common_pin_count: usize,
    order1: &[usize],
    order2: &[usize],
) -> (Tree, Vec<usize>) {
    if t2.deg <= common_pin_count {
        return (t1, order1.to_vec());
    }

    let degree = t1.deg + t2.deg - common_pin_count;
    let offset = t2.deg - common_pin_count;
    let dd1 = 2 * t1.deg - 2;
    let dd2 = 2 * t2.deg - 2;
    let mut branch = vec![Branch::default(); 2 * degree - 2];
    for i in t1.deg..dd1 {
        branch[i + offset] = Branch {
            neighbor: t1.branch[i].neighbor + offset,
            ..t1.branch[i]
        };
    }

    let mut reachable = vec![false; dd2];
    for i in (0..dd2).rev() {
        if !common[i] && t2.branch[i].neighbor != i {
            reachable[t2.branch[i].neighbor] = true;
        }
    }
    let mut map = vec![None; dd2];
    let mut next = dd1;

    for i in 0..t2.deg {
        if !common[i] {
            continue;
        }
        let n = t2.branch[i].neighbor;
        if map[n].is_some() || !reachable[n] {
            continue;
        }
        if t2.branch[i].x != t2.branch[n].x || t2.branch[i].y != t2.branch[n].y {
            continue;
        }
        let j = (0..t1.deg)
            .find(|&j| t1.branch[j].x == t2.branch[i].x && t1.branch[j].y == t2.branch[i].y)
            .expect("a shared pin in the window must exist in the first tree");
        let n1 = t1.branch[j].neighbor;
        let mapped = if t1.branch[j].x == t1.branch[n1].x && t1.branch[j].y == t1.branch[n1].y {
            n1
        } else {
            branch[next + offset] = Branch {
                neighbor: t1.branch[j].neighbor + offset,
                ..t1.branch[j]
            };
            t1.branch[j].neighbor = next;
            let idx = next;
            next += 1;
            idx
        };
        map[i] = Some(mapped);
        map[n] = Some(mapped);
    }

    for i in t2.deg..dd2 {
        if map[i].is_none() && !common[i] && reachable[i] {
            map[i] = Some(next);
            next += 1;
        }
    }

    let mut result_order = Vec::with_capacity(degree);
    let mut i = 0;
    let mut k = 0;
    while k < t2.deg && common[k] {
        k += 1;
    }
    while i < t1.deg || k < t2.deg {
        if k >= t2.deg {
            while i < t1.deg {
                branch[result_order.len()] = Branch {
                    neighbor: t1.branch[i].neighbor + offset,
                    ..t1.branch[i]
                };
                result_order.push(order1[i]);
                i += 1;
            }
        } else if i >= t1.deg {
            while k < t2.deg {
                if !common[k] {
                    let n = t2.branch[k].neighbor;
                    branch[result_order.len()] = Branch {
                        neighbor: map[n].expect("reachable pin neighbor has a mapping") + offset,
                        ..t2.branch[k]
                    };
                    result_order.push(order2[k]);
                }
                k += 1;
            }
        } else if order1[i] < order2[k] {
            branch[result_order.len()] = Branch {
                neighbor: t1.branch[i].neighbor + offset,
                ..t1.branch[i]
            };
            result_order.push(order1[i]);
            i += 1;
        } else {
            let n = t2.branch[k].neighbor;
            branch[result_order.len()] = Branch {
                neighbor: map[n].expect("reachable pin neighbor has a mapping") + offset,
                ..t2.branch[k]
            };
            result_order.push(order2[k]);
            k += 1;
            while k < t2.deg && common[k] {
                k += 1;
            }
        }
    }

    for i in t2.deg..dd2 {
        if !common[i] && reachable[i] {
            let mapped = map[i].expect("reachable Steiner node has a mapping");
            let n = t2.branch[i].neighbor;
            assert!(
                mapped + offset < branch.len(),
                "mapped Steiner index out of range: mapped={mapped}, offset={offset}, branch_len={}, t1deg={}, t2deg={}, common={common_pin_count}, degree={degree}, next={next}, i={i}",
                branch.len(),
                t1.deg,
                t2.deg
            );
            branch[mapped + offset] = Branch {
                neighbor: map[n].expect("reachable Steiner parent has a mapping") + offset,
                ..t2.branch[i]
            };
        }
    }
    for (j, branch) in branch
        .iter_mut()
        .enumerate()
        .take(2 * degree - 2)
        .skip(next + offset)
    {
        *branch = Branch {
            neighbor: j,
            ..t2.branch[0]
        };
    }

    let tree = Tree {
        deg: degree,
        length: 0,
        branch,
    };
    let length = tree.wirelength();
    (Tree { length, ..tree }, result_order)
}

/// Joins two trees sharing exactly one pin at (cx,cy).
fn smergetree(
    mut t1: Tree,
    mut t2: Tree,
    order1: &[usize],
    order2: &[usize],
    cx: Unit,
    cy: Unit,
) -> (Tree, Vec<usize>) {
    let degree = t1.deg + t2.deg - 1;
    let offset = t2.deg - 1;
    let dd1 = 2 * t1.deg - 2;
    let dd2 = 2 * t2.deg - 2;
    let mut branch = vec![Branch::default(); 2 * degree - 2];
    let mut map = vec![None; dd2];

    let ci = (0..t1.deg)
        .find(|&i| t1.branch[i].x == cx && t1.branch[i].y == cy)
        .expect("the first tree contains the shared pin");
    let n = t1.branch[ci].neighbor;
    let (mapped_cn, added_common_node) = if t1.branch[n].x == cx && t1.branch[n].y == cy {
        (n, false)
    } else {
        branch[dd1 + offset] = Branch {
            neighbor: t1.branch[ci].neighbor + offset,
            ..t1.branch[ci]
        };
        t1.branch[ci].neighbor = dd1;
        (dd1, true)
    };

    let ci2 = (0..t2.deg)
        .find(|&i| t2.branch[i].x == cx && t2.branch[i].y == cy)
        .expect("the second tree contains the shared pin");
    let n2 = t2.branch[ci2].neighbor;
    let cn = if t2.branch[n2].x == cx && t2.branch[n2].y == cy {
        n2
    } else {
        ci2
    };

    let mut prev = n2;
    let mut curr = t2.branch[n2].neighbor;
    let mut next = t2.branch[curr].neighbor;
    while curr != next {
        t2.branch[curr].neighbor = prev;
        prev = curr;
        curr = next;
        next = t2.branch[curr].neighbor;
    }
    t2.branch[curr].neighbor = prev;
    t2.branch[n2].neighbor = cn;

    let mut next_index = dd1 + usize::from(added_common_node);
    for (i, mapped) in map.iter_mut().enumerate().take(dd2).skip(t2.deg) {
        if i != cn {
            *mapped = Some(next_index);
            next_index += 1;
        }
    }
    map[cn] = Some(mapped_cn);

    let mut result_order = Vec::with_capacity(degree);
    let mut i = 0;
    let mut k = 0;
    if k == ci2 {
        k += 1;
    }
    while i < t1.deg || k < t2.deg {
        if k >= t2.deg {
            while i < t1.deg {
                branch[result_order.len()] = Branch {
                    neighbor: t1.branch[i].neighbor + offset,
                    ..t1.branch[i]
                };
                result_order.push(order1[i]);
                i += 1;
            }
        } else if i >= t1.deg {
            while k < t2.deg {
                if k != ci2 {
                    let n = t2.branch[k].neighbor;
                    branch[result_order.len()] = Branch {
                        neighbor: map[n].expect("second-tree pin neighbor has a mapping") + offset,
                        ..t2.branch[k]
                    };
                    result_order.push(order2[k]);
                }
                k += 1;
            }
        } else if order1[i] < order2[k] {
            branch[result_order.len()] = Branch {
                neighbor: t1.branch[i].neighbor + offset,
                ..t1.branch[i]
            };
            result_order.push(order1[i]);
            i += 1;
        } else {
            let n = t2.branch[k].neighbor;
            branch[result_order.len()] = Branch {
                neighbor: map[n].expect("second-tree pin neighbor has a mapping") + offset,
                ..t2.branch[k]
            };
            result_order.push(order2[k]);
            k += 1;
            if k == ci2 {
                k += 1;
            }
        }
    }

    for i in t1.deg..dd1 {
        branch[i + offset] = Branch {
            neighbor: t1.branch[i].neighbor + offset,
            ..t1.branch[i]
        };
    }
    for i in t2.deg..dd2 {
        if i != cn {
            let mapped = map[i].expect("second-tree Steiner node has a mapping");
            let n = t2.branch[i].neighbor;
            branch[mapped + offset] = Branch {
                neighbor: map[n].expect("second-tree Steiner parent has a mapping") + offset,
                ..t2.branch[i]
            };
        }
    }
    for (i, branch) in branch
        .iter_mut()
        .enumerate()
        .take(2 * degree - 2)
        .skip(next_index + offset)
    {
        *branch = Branch {
            neighbor: i,
            ..t2.branch[0]
        };
    }

    let tree = Tree {
        deg: degree,
        length: 0,
        branch,
    };
    let length = tree.wirelength();
    (Tree { length, ..tree }, result_order)
}
