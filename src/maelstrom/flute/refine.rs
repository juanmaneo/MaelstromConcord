//! Local refinement of a medium-degree tree (`local_refinement` in
//! `flute/src/3.1/flute.cpp`). Re-solves the subtree that hangs off the root
//! with the lookup tables, which can only shorten the tree.

use crate::maelstrom::Unit;

use super::merge::reverse_path;
use super::{Branch, DPARAM, Flute, MAXD, Tree, adiff};

/// Marks a node already collected into the subtree.
const COLLECTED: i64 = i64::MAX;

impl Flute<'_> {
    /// Re-roots `tp` at `branch[p].neighbor` and re-solves the subtree of the
    /// pins that connect to that root without passing through another pin.
    /// The subtree is replaced only when it has between 4 and [`DPARAM`] pins.
    pub(super) fn local_refinement(&self, tp: &mut Tree, p: usize) {
        let d = tp.deg;
        let branch = &mut tp.branch;

        let root = branch[p].neighbor;
        let first = branch[root].neighbor;
        reverse_path(branch, root, first);
        branch[root].neighbor = root;

        // `steiner_pin[n] == i` when node `n` sits at pin `i`, `p` for the root,
        // `COLLECTED` once a node has joined the subtree, and `-1` otherwise.
        // The C original leaves the pin entries uninitialized.
        let mut steiner_pin = [-1i64; 2 * MAXD];
        for i in 0..d {
            let next = branch[i].neighbor;
            if branch[i].x == branch[next].x && branch[i].y == branch[next].y {
                steiner_pin[next] = i as i64;
            }
        }
        steiner_pin[root] = p as i64;

        let mut x = [0 as Unit; MAXD];
        let mut index = [0usize; 2 * MAXD];
        let mut dd = 0;
        for i in 0..d {
            let mut curr = branch[i].neighbor;
            if steiner_pin[curr] == i as i64 {
                curr = branch[curr].neighbor;
            }
            while steiner_pin[curr] < 0 {
                curr = branch[curr].neighbor;
            }
            if curr == root {
                x[dd] = branch[i].x;
                let next = branch[i].neighbor;
                index[dd] = if steiner_pin[next] == i as i64 && next != root {
                    next
                } else {
                    i
                };
                dd += 1;
            }
        }

        if !(4..=DPARAM).contains(&dd) {
            return;
        }

        let mut ii = dd;
        for i in 0..dd {
            let mut curr = branch[index[i]].neighbor;
            while steiner_pin[curr] < 0 {
                index[ii] = curr;
                ii += 1;
                steiner_pin[curr] = COLLECTED;
                curr = branch[curr].neighbor;
            }
        }
        index[ii] = root;

        let mut xs = [0 as Unit; DPARAM];
        let mut ys = [0 as Unit; DPARAM];
        let mut ss = [0usize; DPARAM];
        for ii in 0..dd {
            let below = (0..ii).filter(|&j| x[j] < x[ii]).count();
            let not_above = (ii + 1..dd).filter(|&j| x[j] <= x[ii]).count();
            ss[ii] = below + not_above;
            xs[ss[ii]] = x[ii];
            ys[ii] = branch[index[ii]].y;
        }

        let tt = self.flutes_ld(dd, &xs, &ys, &ss);

        // The C loop stops at `2 * dd - 4`, so the last Steiner node's old edge is
        // not subtracted. Kept for parity with the oracle; see the tests.
        tp.length += tt.length;
        for &i in &index[..2 * dd - 3] {
            let j = branch[i].neighbor;
            tp.length -= adiff(branch[i].x, branch[j].x) + adiff(branch[i].y, branch[j].y);
        }

        for ii in 0..dd {
            branch[index[ii]].neighbor = index[tt.branch[ii].neighbor];
        }
        for ii in dd..=2 * dd - 3 {
            branch[index[ii]] = Branch {
                x: tt.branch[ii].x,
                y: tt.branch[ii].y,
                neighbor: index[tt.branch[ii].neighbor],
            };
        }
    }
}
