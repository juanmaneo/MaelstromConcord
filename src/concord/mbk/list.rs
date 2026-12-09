use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_CHAIN_NODE_ID: AtomicU64 = AtomicU64::new(1);

fn next_chain_node_id() -> ChainNodeId {
    let id = NEXT_CHAIN_NODE_ID
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            current.checked_add(1)
        })
        .expect("MBK chain node ID space exhausted");
    ChainNodeId(id)
}

/// Opaque identity for one node in a [`Chain`].
///
/// Alliance's `delchain` receives the node pointer itself. Rust callers retain
/// this token from [`Chain::add`] and pass it to [`Chain::delete`] instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChainNodeId(u64);

#[derive(Clone, Debug)]
struct ChainNode<T> {
    id: ChainNodeId,
    data: T,
}

/// An owned, head-first replacement for Alliance's `chain_list`.
///
/// Values are owned by the list and dropped when removed or cleared. This
/// replaces the C node-pool allocator; it does not reinterpret payloads as
/// unowned pointers.
#[derive(Debug)]
pub struct Chain<T> {
    nodes: VecDeque<ChainNode<T>>,
}

impl<T: Clone> Clone for Chain<T> {
    fn clone(&self) -> Self {
        Self {
            nodes: self
                .nodes
                .iter()
                .map(|node| ChainNode {
                    id: next_chain_node_id(),
                    data: node.data.clone(),
                })
                .collect(),
        }
    }
}

impl<T> Default for Chain<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Chain<T> {
    /// Creates an empty chain (`NULL` head in Alliance).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            nodes: VecDeque::new(),
        }
    }

    /// Returns the number of nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns whether the chain has no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Inserts `data` at the head (`addchain`) and returns its identity token.
    pub fn add(&mut self, data: T) -> ChainNodeId {
        let id = next_chain_node_id();
        self.nodes.push_front(ChainNode { id, data });
        id
    }

    /// Returns a node's payload by its identity token.
    #[must_use]
    pub fn get(&self, id: ChainNodeId) -> Option<&T> {
        self.nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| &node.data)
    }

    /// Removes the exact node identified by `id` (`delchain`).
    ///
    /// Returns `None` and leaves the chain unchanged if the token is stale or
    /// belongs to another chain.
    pub fn delete(&mut self, id: ChainNodeId) -> Option<T> {
        let index = self.nodes.iter().position(|node| node.id == id)?;
        self.nodes.remove(index).map(|node| node.data)
    }

    /// Appends `tail` after this chain (`append`), consuming the tail list.
    pub fn append(&mut self, mut tail: Self) {
        self.nodes.append(&mut tail.nodes);
    }

    /// Reverses the node order in place (`reverse`).
    pub fn reverse(&mut self) {
        self.nodes.make_contiguous().reverse();
    }

    /// Iterates over payloads from head to tail.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
        self.nodes.iter().map(|node| &node.data)
    }

    /// Iterates mutably over payloads from head to tail.
    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut T> + ExactSizeIterator {
        self.nodes.iter_mut().map(|node| &mut node.data)
    }

    /// Drops all nodes and their owned payloads (`freechain`).
    pub fn clear(&mut self) {
        self.nodes.clear();
    }
}

impl<T: PartialEq> PartialEq for Chain<T> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for Chain<T> {}

/// Owned Rust equivalent of Alliance's `num_list` (`addnum`/`freenum`).
///
/// `i64` matches Alliance's `long` on this project's supported LP64 targets.
/// Insertion uses [`Chain::add`] and freeing uses [`Chain::clear`]; unlike the
/// C implementation, storage is retained by each list rather than a global pool.
pub type NumberChain = Chain<i64>;

/// One typed-pointer-list node (`ptype_list`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedEntry<T> {
    /// Alliance `TYPE` value.
    pub type_code: i64,
    /// Owned replacement for Alliance's `DATA` pointer.
    pub data: T,
}

/// An owned, head-first replacement for Alliance's `ptype_list`.
///
/// Duplicate type codes are allowed. Lookup and deletion select the first
/// matching entry from the head, as `getptype` and `delptype` do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedChain<T> {
    entries: VecDeque<TypedEntry<T>>,
}

impl<T> Default for TypedChain<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TypedChain<T> {
    /// Creates an empty typed chain (`NULL` head in Alliance).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: VecDeque::new(),
        }
    }

    /// Returns the number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the typed chain has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Inserts an entry at the head (`addptype`).
    pub fn add(&mut self, type_code: i64, data: T) {
        self.entries.push_front(TypedEntry { type_code, data });
    }

    /// Returns the first entry with `type_code` (`getptype`).
    #[must_use]
    pub fn get(&self, type_code: i64) -> Option<&TypedEntry<T>> {
        self.entries
            .iter()
            .find(|entry| entry.type_code == type_code)
    }

    /// Removes and returns the first entry with `type_code` (`delptype`).
    ///
    /// Returns `None` without changing the chain when the type is absent.
    pub fn delete(&mut self, type_code: i64) -> Option<TypedEntry<T>> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.type_code == type_code)?;
        self.entries.remove(index)
    }

    /// Iterates over entries from head to tail.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &TypedEntry<T>> + ExactSizeIterator {
        self.entries.iter()
    }

    /// Drops all entries and their owned payloads (`freeptype`).
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

impl<'chain, T> IntoIterator for &'chain TypedChain<T> {
    type Item = &'chain TypedEntry<T>;
    type IntoIter = std::collections::vec_deque::Iter<'chain, TypedEntry<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::{Chain, NumberChain, TypedChain};

    #[test]
    fn chain_adds_at_head_and_deletes_by_node_identity() {
        let mut chain = Chain::new();
        let older = chain.add("same");
        let newer = chain.add("same");

        assert_eq!(chain.iter().copied().collect::<Vec<_>>(), ["same", "same"]);
        assert_eq!(chain.get(older), Some(&"same"));
        assert_eq!(chain.delete(older), Some("same"));
        assert_eq!(chain.get(older), None);
        assert_eq!(chain.get(newer), Some(&"same"));

        let mut other: Chain<&str> = Chain::new();
        assert_eq!(other.delete(newer), None);
        assert_eq!(chain.delete(older), None);
        assert_eq!(chain.len(), 1);
    }

    #[test]
    fn chain_append_and_reverse_preserve_node_identity_and_order() {
        let mut chain = Chain::new();
        let head = chain.add(2);
        chain.add(1);

        let mut tail = Chain::new();
        let appended = tail.add(4);
        tail.add(3);
        chain.append(tail);

        assert_eq!(chain.iter().copied().collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!(chain.delete(appended), Some(4));

        chain.reverse();
        assert_eq!(chain.iter().copied().collect::<Vec<_>>(), [3, 2, 1]);
        assert_eq!(chain.delete(head), Some(2));
        assert_eq!(chain.iter().copied().collect::<Vec<_>>(), [3, 1]);
    }

    #[test]
    fn number_chain_adds_at_head_and_clears_all_values() {
        let mut numbers = NumberChain::new();
        numbers.add(i64::MIN);
        numbers.add(17);
        numbers.add(i64::MAX);

        assert_eq!(
            numbers.iter().copied().collect::<Vec<_>>(),
            [i64::MAX, 17, i64::MIN]
        );

        numbers.clear();
        assert!(numbers.is_empty());
        numbers.add(-9);
        assert_eq!(numbers.iter().copied().collect::<Vec<_>>(), [-9]);
    }

    #[test]
    fn typed_chain_adds_at_head_and_selects_first_duplicate_type() {
        let mut chain = TypedChain::new();
        chain.add(7, "older");
        chain.add(7, "newer");
        chain.add(9, "other");

        assert_eq!(
            chain
                .iter()
                .map(|entry| (entry.type_code, entry.data))
                .collect::<Vec<_>>(),
            [(9, "other"), (7, "newer"), (7, "older")]
        );
        assert_eq!(chain.get(7).map(|entry| entry.data), Some("newer"));
        assert_eq!(chain.delete(7).map(|entry| entry.data), Some("newer"));
        assert_eq!(chain.get(7).map(|entry| entry.data), Some("older"));
        assert_eq!(chain.delete(42), None);
        assert_eq!(chain.len(), 2);
    }
}
