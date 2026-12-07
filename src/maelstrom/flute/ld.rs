//! Low-degree search: `flutes_LD` in `flute/src/3.1/flute.cpp`. Builds the
//! tree of a net with 2 to [`DPARAM`] pins from the lookup tables.
//!
//! The input is the sorted pin layout of `flute()`: `xs[i]` and `ys[i]` are the
//! i-th smallest coordinates, and `s[i]` is the x-rank of the pin with the i-th
//! y. The medium-degree search and local refinement pass the same layout.

use crate::maelstrom::Unit;

use super::{Branch, DPARAM, Flute, MPOWV, Tree};

impl Flute<'_> {
    /// Builds the tree of a net with `d` pins (`flutes_LD`).
    pub(super) fn flutes_ld(&self, d: usize, xs: &[Unit], ys: &[Unit], s: &[usize]) -> Tree {
        if d <= 3 {
            return ld_trivial(d, xs, ys, s);
        }
        self.ld_lookup(d, xs, ys, s)
    }

    /// Degree-4 to [`DPARAM`] case: picks the pin-order group from `s`, then the
    /// cheapest of its solutions.
    fn ld_lookup(&self, d: usize, xs: &[Unit], ys: &[Unit], s: &[usize]) -> Tree {
        let mut k = usize::from(s[0] < s[2]) + usize::from(s[1] < s[2]);
        for i in 3..d {
            let below = (i + 1..d).filter(|&j| s[j] < s[i]).count();
            k = (s[i] - below) + (i + 1) * k;
        }

        // Gap tables: `dd[i]` for the y-gaps, `dd[d - 1 + i]` for the x-gaps.
        // A horizontally flipped group reads the x-gaps from the other end.
        let numgrp = self.lut.group_count(d);
        let hflip = k >= numgrp;
        if hflip {
            k = 2 * numgrp - 1 - k;
        }
        let mut dd = [0 as Unit; 2 * DPARAM - 2];
        for i in 1..=d - 3 {
            dd[i] = ys[i + 1] - ys[i];
            dd[d - 1 + i] = if hflip {
                xs[d - 1 - i] - xs[d - 2 - i]
            } else {
                xs[i + 1] - xs[i]
            };
        }

        let solutions = self.lut.solutions(d, k);
        let mut l = [0 as Unit; MPOWV + 1];
        l[0] = xs[d - 1] - xs[0] + ys[d - 1] - ys[0];
        let mut minl = l[0];
        for seg in solutions[0].seg.iter().take_while(|&&v| v > 0) {
            minl += dd[usize::from(*seg)];
        }
        l[1] = minl;

        let mut best = 0;
        for (j, rlist) in solutions.iter().enumerate().skip(1) {
            let mut sum = l[usize::from(rlist.parent)];
            for seg in rlist.seg.iter().take_while(|&&v| v > 0) {
                sum += dd[usize::from(*seg)];
            }
            for seg in rlist.seg.iter().rev().take_while(|&&v| v > 0) {
                sum -= dd[usize::from(*seg)];
            }
            if sum < minl {
                minl = sum;
                best = j;
            }
            l[j + 1] = sum;
        }

        let rlist = &solutions[best];
        let nb = |i: usize| usize::from(rlist.neighbor[i]);
        let mut branch = vec![Branch::default(); 2 * d - 2];
        for i in 0..d {
            branch[i].x = xs[s[i]];
            branch[i].y = ys[i];
        }
        for (i, b) in branch.iter_mut().enumerate().take(d - 2).skip(2) {
            b.neighbor = nb(i);
        }

        // Each end pin swaps its two neighbors when the table's order says so.
        let (swap_low, swap_high) = if hflip {
            (s[1] < s[0], s[d - 1] < s[d - 2])
        } else {
            (s[0] < s[1], s[d - 2] < s[d - 1])
        };
        (branch[0].neighbor, branch[1].neighbor) = if swap_low {
            (nb(1), nb(0))
        } else {
            (nb(0), nb(1))
        };
        (branch[d - 2].neighbor, branch[d - 1].neighbor) = if swap_high {
            (nb(d - 1), nb(d - 2))
        } else {
            (nb(d - 2), nb(d - 1))
        };

        for i in d..2 * d - 2 {
            let rc = usize::from(rlist.rowcol[i - d]);
            branch[i].x = if hflip {
                xs[d - 1 - rc % 16]
            } else {
                xs[rc % 16]
            };
            branch[i].y = ys[rc / 16];
            branch[i].neighbor = nb(i);
        }

        Tree {
            deg: d,
            length: minl,
            branch,
        }
    }
}

/// Degree-2 and degree-3 nets, which the table does not cover.
fn ld_trivial(d: usize, xs: &[Unit], ys: &[Unit], s: &[usize]) -> Tree {
    let mut branch = vec![Branch::default(); 2 * d - 2];
    if d == 2 {
        branch[0] = Branch {
            x: xs[s[0]],
            y: ys[0],
            neighbor: 1,
        };
        branch[1] = Branch {
            x: xs[s[1]],
            y: ys[1],
            neighbor: 1,
        };
        return Tree {
            deg: 2,
            length: xs[1] - xs[0] + ys[1] - ys[0],
            branch,
        };
    }
    for i in 0..3 {
        branch[i] = Branch {
            x: xs[s[i]],
            y: ys[i],
            neighbor: 3,
        };
    }
    branch[3] = Branch {
        x: xs[1],
        y: ys[1],
        neighbor: 3,
    };
    Tree {
        deg: 3,
        length: xs[2] - xs[0] + ys[2] - ys[0],
        branch,
    }
}
