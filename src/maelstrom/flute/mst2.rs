//! Rectilinear minimum spanning tree over a point set (`flute/src/3.1/mst2.cpp`).
//!
//! Prim's algorithm runs on the nearest-neighbor graph from `neighbors`, which
//! contains a minimum spanning tree, so it runs in O(n log n) time.

use crate::maelstrom::point::Point;

use super::dist::dist;
use super::heap::Heap;
use super::neighbors::dq_nearest_neighbors;

/// Returns the parent of every point in a minimum spanning tree rooted at point 0.
///
/// `parent[0] == 0`. For `n == 0` the result is empty. Parents of points that
/// the nearest-neighbor graph does not reach are left at `0`; the C original
/// leaves them uninitialized there, and the graph is connected for every input
/// flute produces.
pub fn mst2(pts: &[Point]) -> Vec<usize> {
    let n = pts.len();
    let mut parent = vec![0; n];
    if n == 0 {
        return parent;
    }

    let nn = dq_nearest_neighbors(pts);

    let mut heap = Heap::new(n);
    let root = 0;
    heap.insert(root, 0);

    for _ in 0..n {
        let Some(i) = heap.delete_min() else {
            break;
        };

        for nb in nn[i].iter().flatten().copied() {
            let d = dist(pts[i], pts[nb]);
            if heap.in_heap(nb) && d < heap.key(nb) {
                heap.decrease_key(nb, d);
                parent[nb] = i;
            } else if heap.never_seen(nb) {
                heap.insert(nb, d);
                parent[nb] = i;
            }
        }
    }

    parent
}
