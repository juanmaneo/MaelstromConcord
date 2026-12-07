//! Binary heap for Prim's algorithm (`flute/src/3.1/heap.cpp`).
//!
//! Heap positions are 1-based as in the C original. `elt` has one slot past the
//! largest position because `delete_min` compares against `elt[size + 1]` when
//! the hole has a single child. That slot holds the element being moved, which
//! makes the comparison harmless; the C code relies on the same behavior.

/// Position of a point relative to the heap, replacing the C `heap_idx` sentinels
/// (`0` never seen, `-1` already extracted, `> 0` heap position).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeapSlot {
    NeverSeen,
    Visited,
    InHeap(usize),
}

#[derive(Clone, Debug)]
pub struct Heap {
    key: Vec<i64>,
    slot: Vec<HeapSlot>,
    elt: Vec<usize>,
    size: usize,
}

impl Heap {
    /// Creates an empty heap over the points `0..n`.
    pub fn new(n: usize) -> Self {
        Self {
            key: vec![0; n],
            slot: vec![HeapSlot::NeverSeen; n],
            elt: vec![0; n + 2],
            size: 0,
        }
    }

    pub fn key(&self, p: usize) -> i64 {
        self.key[p]
    }

    pub fn slot(&self, p: usize) -> HeapSlot {
        self.slot[p]
    }

    pub fn in_heap(&self, p: usize) -> bool {
        matches!(self.slot[p], HeapSlot::InHeap(_))
    }

    pub fn never_seen(&self, p: usize) -> bool {
        self.slot[p] == HeapSlot::NeverSeen
    }

    pub fn insert(&mut self, p: usize, key: i64) {
        self.key[p] = key;

        if self.size == 0 {
            self.size = 1;
            self.elt[1] = p;
            self.slot[p] = HeapSlot::InHeap(1);
            return;
        }

        self.size += 1;
        let mut k = self.size;
        let mut j = k >> 1;
        while j > 0 && self.key[self.elt[j]] > key {
            let q = self.elt[j];
            self.elt[k] = q;
            self.slot[q] = HeapSlot::InHeap(k);
            k = j;
            j = k >> 1;
        }

        self.elt[k] = p;
        self.slot[p] = HeapSlot::InHeap(k);
    }

    /// Lowers the key of `p`, which must be in the heap.
    pub fn decrease_key(&mut self, p: usize, new_key: i64) {
        let HeapSlot::InHeap(mut k) = self.slot[p] else {
            unreachable!("decrease_key called on a point that is not in the heap");
        };
        self.key[p] = new_key;

        let mut j = k >> 1;
        if j > 0 && self.key[self.elt[j]] > new_key {
            loop {
                let q = self.elt[j];
                self.elt[k] = q;
                self.slot[q] = HeapSlot::InHeap(k);
                k = j;
                j = k >> 1;
                if j == 0 || self.key[self.elt[j]] <= new_key {
                    break;
                }
            }
            self.elt[k] = p;
            self.slot[p] = HeapSlot::InHeap(k);
        }
    }

    /// Removes and returns the point with the smallest key, marking it visited.
    pub fn delete_min(&mut self) -> Option<usize> {
        if self.size == 0 {
            return None;
        }

        let min = self.elt[1];
        let last = self.elt[self.size];
        self.size -= 1;
        let last_key = self.key[last];

        let mut k = 1;
        let mut j = 2;
        while j <= self.size {
            if self.key[self.elt[j]] > self.key[self.elt[j + 1]] {
                j += 1;
            }
            if self.key[self.elt[j]] >= last_key {
                break;
            }
            let moved = self.elt[j];
            self.elt[k] = moved;
            self.slot[moved] = HeapSlot::InHeap(k);
            k = j;
            j <<= 1;
        }

        self.elt[k] = last;
        self.slot[last] = HeapSlot::InHeap(k);
        self.slot[min] = HeapSlot::Visited;
        Some(min)
    }
}
