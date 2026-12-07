//! Tree merges of the medium-degree search: `dmergetree`, `hmergetree` and
//! `vmergetree` in `flute/src/3.1/flute.cpp`. Each joins two subtrees solved on
//! either side of a break point.

use crate::maelstrom::Unit;

use super::{Branch, Tree};

/// Clamps `value` into the span between `a` and `b` and returns the clamped
/// value with the distance it moved. The C original shifts a coordinate out of
/// the span and charges that shift against the wirelength.
pub(super) fn slide_to_span(value: Unit, a: Unit, b: Unit) -> (Unit, Unit) {
    let v = value.clamp(a.min(b), a.max(b));
    (v, (value - v).abs())
}

/// Reverses the neighbor pointers along the path from `curr` to the root,
/// starting at `prev`, so that the tree is rooted at `prev`.
pub(super) fn reverse_path(branch: &mut [Branch], mut prev: usize, mut curr: usize) {
    let mut next = branch[curr].neighbor;
    while curr != next {
        branch[curr].neighbor = prev;
        prev = curr;
        curr = next;
        next = branch[curr].neighbor;
    }
    branch[curr].neighbor = prev;
}

/// `b` with its neighbor index moved by `offset`, which relocates a branch of
/// a subtree inside the merged tree.
fn shifted(b: Branch, offset: usize) -> Branch {
    Branch {
        neighbor: b.neighbor + offset,
        ..b
    }
}

/// Merges two trees that meet at a pin of each (`dmergetree`). The merged
/// degree is `t1.deg + t2.deg - 2`.
pub(super) fn dmergetree(t1: &Tree, t2: &Tree) -> Tree {
    let d = t1.deg + t2.deg - 2;
    let offset1 = t2.deg - 2;
    let offset2 = 2 * t1.deg - 4;
    let mut branch = vec![Branch::default(); 2 * d - 2];

    for i in 0..=t1.deg - 2 {
        branch[i] = shifted(t1.branch[i], offset1);
    }
    for i in t1.deg - 1..=d - 1 {
        branch[i] = shifted(t2.branch[i + 2 - t1.deg], offset2);
    }
    for i in d..=d + t1.deg - 3 {
        branch[i] = shifted(t1.branch[i - offset1], offset1);
    }
    for i in d + t1.deg - 2..=2 * d - 3 {
        branch[i] = shifted(t2.branch[i - offset2], offset2);
    }

    reverse_path(
        &mut branch,
        t2.branch[0].neighbor + offset2,
        t1.branch[t1.deg - 1].neighbor + offset1,
    );
    Tree {
        deg: d,
        length: t1.length + t2.length,
        branch,
    }
}

/// Merges two trees that break horizontally, i.e. at a pin whose y rank `s`
/// places it between the two halves (`hmergetree`). The merged degree is
/// `t1.deg + t2.deg - 1`.
pub(super) fn hmergetree(t1: &Tree, t2: &Tree, s: &[usize]) -> Tree {
    let deg = t1.deg + t2.deg - 1;
    let offset1 = t2.deg - 1;
    let offset2 = 2 * t1.deg - 3;
    let p = t1.deg - 1;
    let mut branch = vec![Branch::default(); 2 * deg - 2];

    let (mut n1, mut n2) = (0, 0);
    let (mut nn1, mut nn2, mut ii) = (0, 0, 0);
    for (i, &rank) in s.iter().enumerate().take(deg) {
        if rank < p {
            branch[i] = shifted(t1.branch[n1], offset1);
            n1 += 1;
        } else if rank > p {
            branch[i] = shifted(t2.branch[n2], offset2);
            n2 += 1;
        } else {
            branch[i] = shifted(t2.branch[n2], offset2);
            nn1 = n1;
            nn2 = n2;
            ii = i;
            n1 += 1;
            n2 += 1;
        }
    }
    for i in deg..=deg + t1.deg - 3 {
        branch[i] = shifted(t1.branch[i - offset1], offset1);
    }
    for i in deg + t1.deg - 2..=2 * deg - 4 {
        branch[i] = shifted(t2.branch[i - offset2], offset2);
    }

    let extra = 2 * deg - 3;
    let coord1 = t1.branch[t1.branch[nn1].neighbor].y;
    let coord2 = t2.branch[t2.branch[nn2].neighbor].y;
    let (y, shift) = slide_to_span(t2.branch[nn2].y, coord1, coord2);
    branch[extra] = Branch {
        x: t2.branch[nn2].x,
        y,
        neighbor: branch[ii].neighbor,
    };
    branch[ii].neighbor = extra;

    reverse_path(&mut branch, extra, t1.branch[nn1].neighbor + offset1);
    Tree {
        deg,
        length: t1.length + t2.length - shift,
        branch,
    }
}

/// Merges two trees that break vertically, i.e. at a pin whose x rank places
/// it between the two halves (`vmergetree`). The merged degree is
/// `t1.deg + t2.deg - 1`.
pub(super) fn vmergetree(t1: &Tree, t2: &Tree) -> Tree {
    let deg = t1.deg + t2.deg - 1;
    let offset1 = t2.deg - 1;
    let offset2 = 2 * t1.deg - 3;
    let mut branch = vec![Branch::default(); 2 * deg - 2];

    for i in 0..=t1.deg - 2 {
        branch[i] = shifted(t1.branch[i], offset1);
    }
    for i in t1.deg - 1..=deg - 1 {
        branch[i] = shifted(t2.branch[i + 1 - t1.deg], offset2);
    }
    for i in deg..=deg + t1.deg - 3 {
        branch[i] = shifted(t1.branch[i - offset1], offset1);
    }
    for i in deg + t1.deg - 2..=2 * deg - 4 {
        branch[i] = shifted(t2.branch[i - offset2], offset2);
    }

    let extra = 2 * deg - 3;
    let coord1 = t1.branch[t1.branch[t1.deg - 1].neighbor].x;
    let coord2 = t2.branch[t2.branch[0].neighbor].x;
    let (x, shift) = slide_to_span(t2.branch[0].x, coord1, coord2);
    branch[extra] = Branch {
        x,
        y: t2.branch[0].y,
        neighbor: branch[t1.deg - 1].neighbor,
    };
    branch[t1.deg - 1].neighbor = extra;

    reverse_path(&mut branch, extra, t1.branch[t1.deg - 1].neighbor + offset1);
    Tree {
        deg,
        length: t1.length + t2.length - shift,
        branch,
    }
}
