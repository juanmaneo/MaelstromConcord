//! Medium-degree search: `flutes_MD` in `flute/src/3.1/flute.cpp`. A net with
//! more than [`DPARAM`] pins is split either at a run of pins at the low end of
//! the x or y order, or at `acc` candidate break points whose halves are solved
//! recursively and merged.

use crate::maelstrom::Unit;

use super::merge::{dmergetree, hmergetree, slide_to_span, vmergetree};
use super::{DPARAM, Flute, MAXD, Tree, score_term};

/// Weight of the neighbor-gap term at the ends of the pin order (`AA` in
/// `flute.cpp`, which is twice `BB`).
const AA: f64 = 0.6;
/// Weight of the neighbor-gap term in the interior (`BB` in `flute.cpp`).
const BB: f64 = 0.3;

impl Flute<'_> {
    /// Tree of a net with `d` pins, dispatching to the lookup tables for
    /// `d <= DPARAM` and to [`Flute::flutes_md`] otherwise (`flutes_LMD`).
    pub(super) fn flutes_lmd(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        acc: i32,
    ) -> Tree {
        if d <= DPARAM {
            self.flutes_ld(d, xs, ys, s)
        } else {
            self.flutes_md(d, xs, ys, s, acc)
        }
    }

    /// Medium-degree tree of a net with `d` pins (`flutes_MD`).
    fn flutes_md(&self, d: usize, xs: &[Unit], ys: &[Unit], s: &[usize], mut acc: i32) -> Tree {
        if s[0] < s[d - 1] {
            let mut ms = s[0].max(s[1]);
            let mut i = 2;
            while i <= ms {
                ms = ms.max(s[i]);
                i += 1;
            }
            if ms + 3 <= d {
                let mut x1 = [0 as Unit; MAXD];
                let mut y1 = [0 as Unit; MAXD];
                let mut s1 = [0usize; MAXD];
                x1[..=ms].copy_from_slice(&xs[..=ms]);
                y1[..=ms].copy_from_slice(&ys[..=ms]);
                s1[..=ms].copy_from_slice(&s[..=ms]);
                x1[ms + 1] = xs[ms];
                y1[ms + 1] = ys[ms];
                s1[ms + 1] = ms + 1;

                let mut s2 = [0usize; MAXD];
                for i in 1..=d - 1 - ms {
                    s2[i] = s[i + ms] - ms;
                }

                let t1 = self.flutes_lmd(ms + 2, &x1, &y1, &s1, acc);
                let t2 = self.flutes_lmd(d - ms, &xs[ms..], &ys[ms..], &s2, acc);
                return dmergetree(&t1, &t2);
            }
        } else {
            let mut ms = s[0].min(s[1]);
            let mut i = 2;
            while i + ms < d {
                ms = ms.min(s[i]);
                i += 1;
            }
            if ms >= 2 {
                let mut x1 = [0 as Unit; MAXD];
                let mut y1 = [0 as Unit; MAXD];
                let mut s1 = [0usize; MAXD];
                x1[0] = xs[ms];
                y1[0] = ys[0];
                s1[0] = s[0] - ms + 1;
                for i in 1..=d - 1 - ms {
                    x1[i] = xs[i + ms - 1];
                    y1[i] = ys[i];
                    s1[i] = s[i] - ms + 1;
                }
                x1[d - ms] = xs[d - 1];
                y1[d - ms] = ys[d - 1 - ms];
                s1[d - ms] = 0;

                let mut s2 = [0usize; MAXD];
                s2[0] = ms;
                for i in 1..=ms {
                    s2[i] = s[i + d - 1 - ms];
                }

                let t1 = self.flutes_lmd(d + 1 - ms, &x1, &y1, &s1, acc);
                let t2 = self.flutes_lmd(ms + 1, xs, &ys[d - 1 - ms..], &s2, acc);
                return dmergetree(&t1, &t2);
            }
        }

        let mut si = [0usize; MAXD];
        for (r, &rank) in s.iter().enumerate().take(d) {
            si[rank] = r;
        }

        // Candidate break points lie in `lb..=ub`, two per point: even indices
        // break in x, odd indices break in y.
        let lb = ((d as i64 - 2 * i64::from(acc) + 2) / 4).max(2) as usize;
        let ub = d - 1 - lb;

        let cc = (7.4 / ((d as f64 + 10.0) * (d as f64 - 3.0))) as f32;
        let dd = (4.8 / (d as f64 - 1.0)) as f32;

        let mut penalty = [0f32; MAXD];
        let dx = cc * ((xs[d - 2] - xs[1]) as f32);
        let dy = cc * ((ys[d - 2] - ys[1]) as f32);
        let mut pnlty = 0f32;
        let mut r = d / 2;
        while r >= 2 {
            penalty[r] = pnlty;
            penalty[d - 1 - r] = pnlty;
            r -= 1;
            pnlty += dx;
        }
        penalty[1] = pnlty;
        penalty[d - 2] = pnlty;
        penalty[0] = pnlty;
        penalty[d - 1] = pnlty;
        pnlty = dy;
        let mut r = d / 2 - 1;
        while r >= 2 {
            penalty[s[r]] += pnlty;
            penalty[s[d - 1 - r]] += pnlty;
            r -= 1;
            pnlty += dy;
        }
        penalty[s[1]] += pnlty;
        penalty[s[d - 2]] += pnlty;
        penalty[s[0]] += pnlty;
        penalty[s[d - 1]] += pnlty;

        // `distx[r]` and `disty[r]` span the pins on the far side of break
        // point `r` from the pins at the ends of the order.
        let mut distx = [0 as Unit; MAXD];
        let mut disty = [0 as Unit; MAXD];
        let xydiff = (xs[d - 1] - xs[0]) - (ys[d - 1] - ys[0]);
        let (mut mins, mut maxs) = (s[0].min(s[1]), s[0].max(s[1]));
        let (mut minsi, mut maxsi) = (si[0].min(si[1]), si[0].max(si[1]));
        for r in 2..=ub {
            if s[r] < mins {
                mins = s[r];
            } else if s[r] > maxs {
                maxs = s[r];
            }
            distx[r] = xs[maxs] - xs[mins];
            if si[r] < minsi {
                minsi = si[r];
            } else if si[r] > maxsi {
                maxsi = si[r];
            }
            disty[r] = ys[maxsi] - ys[minsi] + xydiff;
        }

        let (mut mins, mut maxs) = (s[d - 2].min(s[d - 1]), s[d - 2].max(s[d - 1]));
        let (mut minsi, mut maxsi) = (si[d - 2].min(si[d - 1]), si[d - 2].max(si[d - 1]));
        for r in (lb..=d - 3).rev() {
            if s[r] < mins {
                mins = s[r];
            } else if s[r] > maxs {
                maxs = s[r];
            }
            distx[r] += xs[maxs] - xs[mins];
            if si[r] < minsi {
                minsi = si[r];
            } else if si[r] > maxsi {
                maxsi = si[r];
            }
            disty[r] += ys[maxsi] - ys[minsi];
        }

        let mut score = [0f32; 2 * MAXD];
        let mut nbp = 0;
        for r in lb..=ub {
            let delta = xs[r + 1] - xs[r - 1];
            score[nbp] = if si[r] <= 1 {
                score_term(delta, penalty[r], AA, ys[2] - ys[1], dd, disty[r])
            } else if si[r] >= d - 2 {
                score_term(delta, penalty[r], AA, ys[d - 2] - ys[d - 3], dd, disty[r])
            } else {
                let gap = ys[si[r] + 1] - ys[si[r] - 1];
                score_term(delta, penalty[r], BB, gap, dd, disty[r])
            };
            nbp += 1;

            let delta = ys[r + 1] - ys[r - 1];
            score[nbp] = if s[r] <= 1 {
                score_term(delta, penalty[s[r]], AA, xs[2] - xs[1], dd, distx[r])
            } else if s[r] >= d - 2 {
                score_term(
                    delta,
                    penalty[s[r]],
                    AA,
                    xs[d - 2] - xs[d - 3],
                    dd,
                    distx[r],
                )
            } else {
                let gap = xs[s[r] + 1] - xs[s[r] - 1];
                score_term(delta, penalty[s[r]], BB, gap, dd, distx[r])
            };
            nbp += 1;
        }

        let newacc = if acc <= 3 {
            1
        } else {
            if i64::from(acc) >= nbp as i64 {
                acc = (nbp - 1) as i32;
            }
            acc / 2
        };

        let mut best: Option<(Unit, usize, Tree, Tree)> = None;
        for _ in 0..acc {
            let maxbp = (1..nbp).fold(0, |b, bp| if score[b] < score[bp] { bp } else { b });
            score[maxbp] = -9e9;
            let p = maxbp / 2 + lb;
            let (ll, t1, t2) = if maxbp % 2 == 0 {
                self.break_in_x(d, xs, ys, s, p, newacc)
            } else {
                self.break_in_y(d, xs, ys, &si, p, newacc)
            };
            if best.as_ref().is_none_or(|b| ll < b.0) {
                best = Some((ll, maxbp, t1, t2));
            }
        }

        let (_, bestbp, t1, t2) =
            best.expect("accuracy is at least 1, so one break point is tried");
        let p = bestbp / 2 + lb;
        if bestbp % 2 == 0 {
            let mut t = hmergetree(&t1, &t2, s);
            if self.options.local_refinement {
                self.local_refinement(&mut t, si[p]);
            }
            t
        } else {
            let mut t = vmergetree(&t1, &t2);
            if self.options.local_refinement {
                self.local_refinement(&mut t, p);
            }
            t
        }
    }

    /// Solves the two halves of a net split by the vertical line through the
    /// pin of x rank `p` (the even break points of [`Flute::flutes_md`]).
    /// Returns the wirelength estimate of the merged tree with the two trees.
    fn break_in_x(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        p: usize,
        newacc: i32,
    ) -> (Unit, Tree, Tree) {
        let mut s1 = [0usize; MAXD];
        let mut s2 = [0usize; MAXD];
        let mut y1 = [0 as Unit; MAXD];
        let mut y2 = [0 as Unit; MAXD];
        let (mut n1, mut n2) = (0, 0);
        let (mut nn1, mut nn2) = (0, 0);
        for (r, &rank) in s.iter().enumerate().take(d) {
            if rank < p {
                s1[n1] = rank;
                y1[n1] = ys[r];
                n1 += 1;
            } else if rank > p {
                s2[n2] = rank - p;
                y2[n2] = ys[r];
                n2 += 1;
            } else {
                s1[n1] = p;
                s2[n2] = 0;
                y1[n1] = ys[r];
                y2[n2] = ys[r];
                nn1 = n1;
                nn2 = n2;
                n1 += 1;
                n2 += 1;
            }
        }

        let t1 = self.flutes_lmd(p + 1, xs, &y1, &s1, newacc);
        let t2 = self.flutes_lmd(d - p, &xs[p..], &y2, &s2, newacc);
        let coord1 = t1.branch[t1.branch[nn1].neighbor].y;
        let coord2 = t2.branch[t2.branch[nn2].neighbor].y;
        let shift = slide_to_span(t2.branch[nn2].y, coord1, coord2).1;
        (t1.length + t2.length - shift, t1, t2)
    }

    /// Solves the two halves of a net split by the horizontal line through the
    /// pin of y rank `p` (the odd break points of [`Flute::flutes_md`]).
    /// Returns the wirelength estimate of the merged tree with the two trees.
    fn break_in_y(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        si: &[usize],
        p: usize,
        newacc: i32,
    ) -> (Unit, Tree, Tree) {
        let mut s1 = [0usize; MAXD];
        let mut s2 = [0usize; MAXD];
        let mut x1 = [0 as Unit; MAXD];
        let mut x2 = [0 as Unit; MAXD];
        let (mut n1, mut n2) = (0, 0);
        for (r, &rank) in si.iter().enumerate().take(d) {
            if rank < p {
                s1[rank] = n1;
                x1[n1] = xs[r];
                n1 += 1;
            } else if rank > p {
                s2[rank - p] = n2;
                x2[n2] = xs[r];
                n2 += 1;
            } else {
                s1[p] = n1;
                s2[0] = n2;
                x1[n1] = xs[r];
                x2[n2] = xs[r];
                n1 += 1;
                n2 += 1;
            }
        }

        let t1 = self.flutes_lmd(p + 1, &x1, ys, &s1, newacc);
        let t2 = self.flutes_lmd(d - p, &x2, &ys[p..], &s2, newacc);
        let coord1 = t1.branch[t1.branch[p].neighbor].x;
        let coord2 = t2.branch[t2.branch[0].neighbor].x;
        let shift = slide_to_span(t2.branch[0].x, coord1, coord2).1;
        (t1.length + t2.length - shift, t1, t2)
    }
}
