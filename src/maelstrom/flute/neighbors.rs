//! Nearest neighbors in the eight half-open octants (`flute/src/3.1/neighbors.cpp`).
//!
//! The C original keeps its working arrays in globals. Here they are owned by
//! each call, and the `-1` "no neighbor" sentinel becomes `None`.
//!
//! Sorting uses the sheared `(x, y)` pair as a lexicographic key with a stable
//! sort. The C original calls `qsort`, which is only stable on some C libraries
//! (glibc's merge sort is). The sheared transform is injective, so this only
//! changes the order of points that are identical; see the `remove_duplicate_pin`
//! notes in the module inventory.

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

use super::dist::dist;

/// Nearest neighbor of a point in each of the eight octants, or `None`.
pub type NeighborArray = [Option<usize>; 8];

/// Shear matrices for the four octant pairs (`shear` in `dq_nearest_neighbors`).
const SHEAR: [[Unit; 4]; 4] = [[1, -1, 0, 2], [2, 0, -1, 1], [1, 1, -2, 0], [0, 2, -1, -1]];

/// Computes the nearest neighbor of every point in all eight octants with the
/// Guibas–Stolfi divide-and-conquer algorithm.
pub fn dq_nearest_neighbors(pts: &[Point]) -> Vec<NeighborArray> {
    let n = pts.len();
    let mut nn = vec![[None; 8]; n];
    if n == 0 {
        return nn;
    }
    let mut sheared = vec![Point::default(); n];
    let mut aux = vec![0; n];

    for (oct, shear) in SHEAR.iter().enumerate() {
        for (i, p) in pts.iter().enumerate() {
            sheared[i] = Point::new(
                shear[0] * p.get_x() + shear[1] * p.get_y(),
                shear[2] * p.get_x() + shear[3] * p.get_y(),
            );
        }

        let mut sorted: Vec<usize> = (0..n).collect();
        sorted.sort_by_key(|&i| (sheared[i].get_x(), sheared[i].get_y()));

        let mut ctx = Context {
            pt: &sheared,
            sorted: &mut sorted,
            aux: &mut aux,
            nn: &mut nn,
        };
        ctx.ne_sw_nearest_neighbors(0, n, oct);
    }

    nn
}

/// Octant of `to` relative to `from`, numbered anti-clockwise from `dx >= dy > 0`.
pub fn octant(from: Point, to: Point) -> usize {
    let dx = to.get_x() - from.get_x();
    let dy = to.get_y() - from.get_y();
    let sgn1 = dx.signum() * dy.signum();
    let sgn2 = (dx + dy).signum() * (dx - dy).signum();

    let mut oct = 0;
    if dy < 0 || (dy == 0 && dx > 0) {
        oct += 4;
    }
    if sgn1 < 0 || dy == 0 {
        oct += 2;
    }
    if sgn1 * sgn2 < 0 || dy == 0 || dx == 0 {
        oct += 1;
    }
    oct
}

/// O(n^2) reference implementation used to validate `dq_nearest_neighbors`.
pub fn brute_force_nearest_neighbors(pts: &[Point]) -> Vec<NeighborArray> {
    let n = pts.len();
    let mut nn = vec![[None; 8]; n];

    for i in 0..n {
        for j in i + 1..n {
            let d = dist(pts[i], pts[j]);

            let oct = octant(pts[i], pts[j]);
            if nn[i][oct].is_none_or(|c| d < dist(pts[i], pts[c])) {
                nn[i][oct] = Some(j);
            }

            let oct = (oct + 4) % 8;
            if nn[j][oct].is_none_or(|c| d < dist(pts[j], pts[c])) {
                nn[j][oct] = Some(i);
            }
        }
    }

    nn
}

struct Context<'a> {
    pt: &'a [Point],
    sorted: &'a mut [usize],
    aux: &'a mut [usize],
    nn: &'a mut [NeighborArray],
}

impl Context<'_> {
    fn ne_sw_nearest_neighbors(&mut self, left: usize, right: usize, oct: usize) {
        if right == left + 1 {
            let p = self.sorted[left];
            self.nn[p][oct] = None;
            self.nn[p][(oct + 4) % 8] = None;
        } else {
            let mid = (left + right) / 2;
            self.ne_sw_nearest_neighbors(left, mid, oct);
            self.ne_sw_nearest_neighbors(mid, right, oct);
            self.ne_sw_combine(left, mid, right, oct);
        }
    }

    /// Combine step: updates NE neighbors of the left half and SW neighbors of
    /// the right half across the mid-line, then merges both halves by y.
    fn ne_sw_combine(&mut self, left: usize, mid: usize, right: usize, oct: usize) {
        self.update_north_east(left, mid, right, oct);
        self.update_south_west(left, mid, right, (oct + 4) % 8);

        let (mut i, mut j, mut k) = (left, mid, left);
        while i < mid && j < right {
            if self.pt[self.sorted[i]].get_y() >= self.pt[self.sorted[j]].get_y() {
                self.aux[k] = self.sorted[i];
                i += 1;
            } else {
                self.aux[k] = self.sorted[j];
                j += 1;
            }
            k += 1;
        }
        while i < mid {
            self.aux[k] = self.sorted[i];
            i += 1;
            k += 1;
        }
        while j < right {
            self.aux[k] = self.sorted[j];
            j += 1;
            k += 1;
        }
        self.sorted[left..right].copy_from_slice(&self.aux[left..right]);
    }

    fn update_north_east(&mut self, left: usize, mid: usize, right: usize, oct: usize) {
        let mut i1 = left;
        let mut i2 = mid;
        let y2 = self.pt[self.sorted[i2]].get_y();

        while i1 < mid && self.pt[self.sorted[i1]].get_y() >= y2 {
            i1 += 1;
        }
        if i1 >= mid {
            return;
        }

        let mut best_i2 = i2;
        let mut best_dist = self.dist_sorted(i1, best_i2);
        i2 += 1;

        while i1 < mid && i2 < right {
            if self.pt[self.sorted[i1]].get_y() < self.pt[self.sorted[i2]].get_y() {
                let d = self.dist_sorted(i1, i2);
                if d < best_dist {
                    best_i2 = i2;
                    best_dist = d;
                }
                i2 += 1;
            } else {
                self.offer(i1, best_i2, best_dist, oct);
                i1 += 1;
                if i1 < mid {
                    best_dist = self.dist_sorted(i1, best_i2);
                }
            }
        }

        while i1 < mid {
            self.offer_exact(i1, best_i2, oct);
            i1 += 1;
        }
    }

    fn update_south_west(&mut self, left: usize, mid: usize, right: usize, oct: usize) {
        let mut i1 = right as isize - 1;
        let mut i2 = mid as isize - 1;
        let (left, mid_s) = (left as isize, mid as isize);
        let y2 = self.pt[self.sorted[i2 as usize]].get_y();

        while i1 >= mid_s && self.pt[self.sorted[i1 as usize]].get_y() <= y2 {
            i1 -= 1;
        }
        if i1 < mid_s {
            return;
        }

        let mut best_i2 = i2;
        let mut best_dist = self.dist_sorted(i1 as usize, best_i2 as usize);
        i2 -= 1;

        while i1 >= mid_s && i2 >= left {
            if self.pt[self.sorted[i1 as usize]].get_y() > self.pt[self.sorted[i2 as usize]].get_y()
            {
                let d = self.dist_sorted(i1 as usize, i2 as usize);
                if d < best_dist {
                    best_i2 = i2;
                    best_dist = d;
                }
                i2 -= 1;
            } else {
                self.offer(i1 as usize, best_i2 as usize, best_dist, oct);
                i1 -= 1;
                if i1 >= mid_s {
                    best_dist = self.dist_sorted(i1 as usize, best_i2 as usize);
                }
            }
        }

        while i1 >= mid_s {
            self.offer_exact(i1 as usize, best_i2 as usize, oct);
            i1 -= 1;
        }
    }

    fn dist_sorted(&self, a: usize, b: usize) -> i64 {
        dist(self.pt[self.sorted[a]], self.pt[self.sorted[b]])
    }

    /// Sets the neighbor of `sorted[cur]` in `oct` to `sorted[best]` if there is no
    /// neighbor yet or `best_dist` (the distance to `sorted[best]`) is smaller than
    /// the distance to the current neighbor.
    fn offer(&mut self, cur: usize, best: usize, best_dist: i64, oct: usize) {
        let p = self.sorted[cur];
        let better = match self.nn[p][oct] {
            None => true,
            Some(c) => best_dist < dist(self.pt[p], self.pt[c]),
        };
        if better {
            self.nn[p][oct] = Some(self.sorted[best]);
        }
    }

    /// Like `offer`, but measures the candidate distance directly. The C code
    /// uses this form after the merge loop has exhausted one side.
    fn offer_exact(&mut self, cur: usize, best: usize, oct: usize) {
        let p = self.sorted[cur];
        let cand = self.sorted[best];
        let better = match self.nn[p][oct] {
            None => true,
            Some(c) => dist(self.pt[p], self.pt[cand]) < dist(self.pt[p], self.pt[c]),
        };
        if better {
            self.nn[p][oct] = Some(cand);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: Unit, y: Unit) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn octant_covers_all_directions() {
        let origin = p(0, 0);
        assert_eq!(octant(origin, p(2, 1)), 0);
        assert_eq!(octant(origin, p(1, 2)), 1);
        assert_eq!(octant(origin, p(-1, 2)), 2);
        assert_eq!(octant(origin, p(-2, 1)), 3);
        assert_eq!(octant(origin, p(-2, -1)), 4);
        assert_eq!(octant(origin, p(-1, -2)), 5);
        assert_eq!(octant(origin, p(1, -2)), 6);
        assert_eq!(octant(origin, p(2, -1)), 7);
    }
}
