/// A BEH record that is looked up by an interned name.
///
/// Upstream `beh_rmv*` functions compare the `NAME` field of each record with
/// the requested name (the `LABEL` field for messages).
pub trait BehRecord {
    /// Returns the name used by `beh_rmv*` look-ups.
    fn name(&self) -> &str;
}

/// An owned replacement for the upstream singly linked BEH record lists.
///
/// Index zero is the list head, exactly like the C chains: [`BehList::add`]
/// inserts at the head, as every `beh_add*` function does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BehList<T> {
    items: Vec<T>,
}

impl<T> Default for BehList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> BehList<T> {
    /// Creates an empty list (a `NULL` head upstream).
    #[must_use]
    pub const fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Returns the number of records.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether the list has no record.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Iterates from the head to the tail.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// Iterates mutably from the head to the tail.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.items.iter_mut()
    }

    /// Returns the records from the head to the tail.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }

    /// Returns the record at a position counted from the head.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&T> {
        self.items.get(index)
    }

    /// Inserts a record at the head (`beh_add*`).
    pub fn add(&mut self, record: T) {
        self.items.insert(0, record);
    }

    /// Appends `tail` after the current records (`beh_apdbe*(tail, self)`).
    pub fn append(&mut self, mut tail: Self) {
        self.items.append(&mut tail.items);
    }

    /// Removes and returns the record at `index`, or `None` when the position
    /// does not exist (`beh_del*`, which leaves the list unchanged then).
    pub fn delete(&mut self, index: usize) -> Option<T> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }

    /// Drops every record (`beh_fre*`).
    pub fn clear(&mut self) {
        self.items.clear();
    }
}

impl<T: BehRecord> BehList<T> {
    /// Returns the first record with the exact name.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&T> {
        self.items.iter().find(|record| record.name() == name)
    }

    /// Returns the first record with the exact name, mutably.
    pub fn find_mut(&mut self, name: &str) -> Option<&mut T> {
        self.items.iter_mut().find(|record| record.name() == name)
    }

    /// Removes and returns the first record with the exact name (`beh_rmv*`).
    ///
    /// The list is unchanged when no record matches.
    pub fn remove_by_name(&mut self, name: &str) -> Option<T> {
        let index = self.items.iter().position(|record| record.name() == name)?;
        self.delete(index)
    }
}

impl<'list, T> IntoIterator for &'list BehList<T> {
    type Item = &'list T;
    type IntoIter = std::slice::Iter<'list, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T> FromIterator<T> for BehList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(records: I) -> Self {
        Self {
            items: records.into_iter().collect(),
        }
    }
}
