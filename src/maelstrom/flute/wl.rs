//! Wirelength-only search: `flutes_wl_LD`, `flutes_wl_MD` and `flutes_wl_RDP`
//! from `flute/src/3.1/flute.cpp`. Top-level dispatch lives in `flute.rs`.
//!
//! Recursive subproblems pass index arrays in the C layout: `xs[i]` and `ys[i]`
//! are the sorted coordinates and `s[i]` is the x-rank of the pin at y-rank `i`.

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

use super::{DPARAM, Flute, FluteError, MAXD, MPOWV, SortedPins, adiff, check_pins, score_term};

/// Coefficients of the wirelength-only score (`AAWL`, `BBWL` in `flute.cpp`).
const AAWL: f64 = 0.6;
const BBWL: f64 = 0.3;

impl Flute<'_> {
    /// `flutes_wl_RDP`: drops duplicate pins from the sorted arrays, then runs
    /// the wirelength search. The arrays are compacted in place.
    pub(super) fn flutes_wl_rdp(
        &self,
        mut d: usize,
        xs: &mut [Unit],
        ys: &mut [Unit],
        s: &mut [usize],
        acc: i32,
    ) -> Unit {
        let mut i = 0;
        while i + 1 < d {
            if xs[s[i]] == xs[s[i + 1]] && ys[i] == ys[i + 1] {
                let ss = if s[i] < s[i + 1] {
                    s[i + 1]
                } else {
                    let ss = s[i];
                    s[i] = s[i + 1];
                    ss
                };
                for j in i + 2..d {
                    ys[j - 1] = ys[j];
                    s[j - 1] = s[j];
                }
                for j in ss + 1..d {
                    xs[j - 1] = xs[j];
                }
                for sj in &mut s[..d - 1] {
                    if *sj > ss {
                        *sj -= 1;
                    }
                }
                d -= 1;
                continue;
            }
            i += 1;
        }
        self.flutes_wl_lmd(d, xs, ys, s, acc)
    }

    /// `flutes_wl_LMD`: low-degree table lookup or medium-degree search.
    pub(super) fn flutes_wl_lmd(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        acc: i32,
    ) -> Unit {
        if d <= DPARAM {
            self.flutes_wl_ld(d, xs, ys, s)
        } else {
            self.flutes_wl_md(d, xs, ys, s, acc)
        }
    }

    /// `flutes_wl_LD`: wirelength for 2 <= d <= `DPARAM` from the lookup table.
    pub(super) fn flutes_wl_ld(&self, d: usize, xs: &[Unit], ys: &[Unit], s: &[usize]) -> Unit {
        if d <= 3 {
            return xs[d - 1] - xs[0] + ys[d - 1] - ys[0];
        }

        let mut k = 0;
        if s[0] < s[2] {
            k += 1;
        }
        if s[1] < s[2] {
            k += 1;
        }
        for i in 3..d {
            let below = (i + 1..d).filter(|&j| s[j] < s[i]).count();
            let pi = s[i] - below;
            k = pi + (i + 1) * k;
        }

        let numgrp = self.lut.group_count(d);
        let mut dd = [0 as Unit; 2 * DPARAM - 2];
        if k < numgrp {
            for i in 1..=d - 3 {
                dd[i] = ys[i + 1] - ys[i];
                dd[d - 1 + i] = xs[i + 1] - xs[i];
            }
        } else {
            k = 2 * numgrp - 1 - k;
            for i in 1..=d - 3 {
                dd[i] = ys[i + 1] - ys[i];
                dd[d - 1 + i] = xs[d - 1 - i] - xs[d - 2 - i];
            }
        }

        let solutions = self.lut.solutions(d, k);
        let mut l = [0 as Unit; MPOWV + 1];
        l[0] = xs[d - 1] - xs[0] + ys[d - 1] - ys[0];
        let mut minl = l[0];
        for seg in solutions[0].seg.iter().take_while(|&&v| v > 0) {
            minl += dd[usize::from(*seg)];
        }
        l[1] = minl;

        for (j, rlist) in solutions.iter().enumerate().skip(1) {
            let mut sum = l[usize::from(rlist.parent)];
            for seg in rlist.seg.iter().take_while(|&&v| v > 0) {
                sum += dd[usize::from(*seg)];
            }
            for seg in rlist.seg.iter().rev().take_while(|&&v| v > 0) {
                sum -= dd[usize::from(*seg)];
            }
            minl = minl.min(sum);
            l[j + 1] = sum;
        }

        minl
    }

    /// `flutes_wl_MD`: wirelength for `DPARAM < d` by splitting at break points
    /// and recursing into the two halves.
    pub(super) fn flutes_wl_md(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        acc: i32,
    ) -> Unit {
        let mut x1 = [0 as Unit; MAXD];
        let mut x2 = [0 as Unit; MAXD];
        let mut y1 = [0 as Unit; MAXD];
        let mut y2 = [0 as Unit; MAXD];
        let mut si = [0usize; MAXD];
        let mut s1 = [0usize; MAXD];
        let mut s2 = [0usize; MAXD];
        let mut score = [0f32; 2 * MAXD];
        let mut penalty = [0f32; MAXD];
        let mut distx = [0 as Unit; MAXD];
        let mut disty = [0 as Unit; MAXD];

        if s[0] < s[d - 1] {
            let mut ms = s[0].max(s[1]);
            let mut i = 2;
            while i <= ms {
                ms = ms.max(s[i]);
                i += 1;
            }
            if ms + 3 <= d {
                x1[..=ms].copy_from_slice(&xs[..=ms]);
                y1[..=ms].copy_from_slice(&ys[..=ms]);
                s1[..=ms].copy_from_slice(&s[..=ms]);
                x1[ms + 1] = xs[ms];
                y1[ms + 1] = ys[ms];
                s1[ms + 1] = ms + 1;

                s2[0] = 0;
                for i in 1..=d - 1 - ms {
                    s2[i] = s[i + ms] - ms;
                }

                return self.flutes_wl_lmd(ms + 2, &x1, &y1, &s1, acc)
                    + self.flutes_wl_lmd(d - ms, &xs[ms..], &ys[ms..], &s2, acc);
            }
        } else {
            let mut ms = s[0].min(s[1]);
            let mut i = 2;
            while i <= d - 1 - ms {
                ms = ms.min(s[i]);
                i += 1;
            }
            if ms >= 2 {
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

                s2[0] = ms;
                for i in 1..=ms {
                    s2[i] = s[i + d - 1 - ms];
                }

                return self.flutes_wl_lmd(d + 1 - ms, &x1, &y1, &s1, acc)
                    + self.flutes_wl_lmd(ms + 1, xs, &ys[d - 1 - ms..], &s2, acc);
            }
        }

        for r in 0..d {
            si[s[r]] = r;
        }

        let mut lb = (d as i64 - 2 * i64::from(acc) + 2) / 4;
        if lb < 2 {
            lb = 2;
        }
        let lb = lb as usize;
        let ub = d - 1 - lb;

        let ccwl = (7.4 / ((d as f64 + 10.0) * (d as f64 - 3.0))) as f32;
        let ddwl = (4.8 / (d as f64 - 1.0)) as f32;

        let dx = ccwl * ((xs[d - 2] - xs[1]) as f32);
        let dy = ccwl * ((ys[d - 2] - ys[1]) as f32);
        let mut pnlty = 0f32;
        let mut r = d / 2;
        loop {
            penalty[r] = pnlty;
            penalty[d - 1 - r] = pnlty;
            if r == 0 {
                break;
            }
            r -= 1;
            pnlty += dx;
        }
        let mut r = d / 2 - 1;
        let mut pnlty = dy;
        loop {
            penalty[s[r]] += pnlty;
            penalty[s[d - 1 - r]] += pnlty;
            if r == 0 {
                break;
            }
            r -= 1;
            pnlty += dy;
        }

        let xydiff = (xs[d - 1] - xs[0]) - (ys[d - 1] - ys[0]);
        let (mut mins, mut maxs) = if s[0] < s[1] {
            (s[0], s[1])
        } else {
            (s[1], s[0])
        };
        let (mut minsi, mut maxsi) = if si[0] < si[1] {
            (si[0], si[1])
        } else {
            (si[1], si[0])
        };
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

        let (mut mins, mut maxs) = if s[d - 2] < s[d - 1] {
            (s[d - 2], s[d - 1])
        } else {
            (s[d - 1], s[d - 2])
        };
        let (mut minsi, mut maxsi) = if si[d - 2] < si[d - 1] {
            (si[d - 2], si[d - 1])
        } else {
            (si[d - 1], si[d - 2])
        };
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

        let mut nbp = 0;
        for r in lb..=ub {
            score[nbp] = if si[r] == 0 || si[r] == d - 1 {
                score_term(
                    xs[r + 1] - xs[r - 1],
                    penalty[r],
                    AAWL,
                    ys[d - 2] - ys[1],
                    ddwl,
                    disty[r],
                )
            } else {
                score_term(
                    xs[r + 1] - xs[r - 1],
                    penalty[r],
                    BBWL,
                    ys[si[r] + 1] - ys[si[r] - 1],
                    ddwl,
                    disty[r],
                )
            };
            nbp += 1;

            score[nbp] = if s[r] == 0 || s[r] == d - 1 {
                score_term(
                    ys[r + 1] - ys[r - 1],
                    penalty[s[r]],
                    AAWL,
                    xs[d - 2] - xs[1],
                    ddwl,
                    distx[r],
                )
            } else {
                score_term(
                    ys[r + 1] - ys[r - 1],
                    penalty[s[r]],
                    BBWL,
                    xs[s[r] + 1] - xs[s[r] - 1],
                    ddwl,
                    distx[r],
                )
            };
            nbp += 1;
        }

        let (newacc, iterations) = if acc <= 3 {
            (1, acc)
        } else {
            let nbp_i32 = nbp as i32;
            (acc / 2, if acc >= nbp_i32 { nbp_i32 - 1 } else { acc })
        };

        let mut minl = Unit::from(i32::MAX);
        for _ in 0..iterations.max(0) {
            let mut maxbp = 0;
            for bp in 1..nbp {
                if score[maxbp] < score[bp] {
                    maxbp = bp;
                }
            }
            score[maxbp] = -9e9;

            let p = maxbp / 2 + lb;
            let ll = if maxbp % 2 == 0 {
                let (mut n1, mut n2) = (0, 0);
                let mut extral = 0;
                for r in 0..d {
                    if s[r] < p {
                        s1[n1] = s[r];
                        y1[n1] = ys[r];
                        n1 += 1;
                    } else if s[r] > p {
                        s2[n2] = s[r] - p;
                        y2[n2] = ys[r];
                        n2 += 1;
                    } else {
                        s1[n1] = p;
                        s2[n2] = 0;
                        // The C original first sets the values for r >= d-2 and then
                        // lets the `else` below overwrite them. For d >= 4 that
                        // leaves only this branch, so it is kept alone.
                        if r == 0 || r == 1 {
                            y1[n1] = ys[r + 1];
                            y2[n2] = ys[r + 1];
                            extral = ys[r + 1] - ys[r];
                        } else {
                            y1[n1] = ys[r];
                            y2[n2] = ys[r];
                            extral = 0;
                        }
                        n1 += 1;
                        n2 += 1;
                    }
                }
                extral
                    + self.flutes_wl_lmd(p + 1, xs, &y1, &s1, newacc)
                    + self.flutes_wl_lmd(d - p, &xs[p..], &y2, &s2, newacc)
            } else {
                let (mut n1, mut n2) = (0, 0);
                let mut extral = 0;
                for r in 0..d {
                    if si[r] < p {
                        s1[si[r]] = n1;
                        x1[n1] = xs[r];
                        n1 += 1;
                    } else if si[r] > p {
                        s2[si[r] - p] = n2;
                        x2[n2] = xs[r];
                        n2 += 1;
                    } else {
                        s1[p] = n1;
                        s2[0] = n2;
                        if r == 0 || r == 1 {
                            x1[n1] = xs[r + 1];
                            x2[n2] = xs[r + 1];
                            extral = xs[r + 1] - xs[r];
                        } else {
                            x1[n1] = xs[r];
                            x2[n2] = xs[r];
                            extral = 0;
                        }
                        n1 += 1;
                        n2 += 1;
                    }
                }
                extral
                    + self.flutes_wl_lmd(p + 1, &x1, ys, &s1, newacc)
                    + self.flutes_wl_lmd(d - p, &x2, &ys[p..], &s2, newacc)
            };
            minl = minl.min(ll);
        }
        minl
    }
}

impl Flute<'_> {
    /// Wirelength of the sorted pins (`flutes_wl` in `flute.cpp`). The macro
    /// maps to the duplicate-removing search only when `REMOVE_DUPLICATE_PIN`
    /// is set.
    fn flutes_wl_top(&self, d: usize, xs: &mut [Unit], ys: &mut [Unit], s: &mut [usize]) -> Unit {
        let acc = self.options.accuracy;
        if self.options.remove_duplicate_pin {
            self.flutes_wl_rdp(d, xs, ys, s, acc)
        } else {
            self.flutes_wl_lmd(d, xs, ys, s, acc)
        }
    }

    /// Wirelength of a net (`flute_wl` in `flute.cpp`). Pins may be given in any
    /// order; duplicate pins are dropped first when `remove_duplicate_pin` is set.
    pub fn wirelength(&self, pins: &[Point]) -> Result<Unit, FluteError> {
        check_pins(pins, 1)?;
        match pins.len() {
            1 => return Ok(0),
            2 => {
                let (p, q) = (pins[0], pins[1]);
                return Ok(adiff(p.get_x(), q.get_x()) + adiff(p.get_y(), q.get_y()));
            }
            3 => return Ok(half_perimeter(pins)),
            _ => {}
        }

        let SortedPins {
            d,
            mut xs,
            mut ys,
            mut s,
        } = self.sort_pins(pins);
        Ok(self.flutes_wl_top(d, &mut xs, &mut ys, &mut s))
    }
}

/// Half-perimeter of the bounding box of three pins. The C original spells this
/// out as a case split on `x[0] > x[1]` (and `y[0] > y[1]`); both forms give the
/// same bounding box for every input.
fn half_perimeter(pins: &[Point]) -> Unit {
    let (mut xl, mut xh, mut yl, mut yh) = (Unit::MAX, Unit::MIN, Unit::MAX, Unit::MIN);
    for pin in pins {
        xl = xl.min(pin.get_x());
        xh = xh.max(pin.get_x());
        yl = yl.min(pin.get_y());
        yh = yh.max(pin.get_y());
    }
    (xh - xl) + (yh - yl)
}
