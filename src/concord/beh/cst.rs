//! Ordered sets of the Alliance CST library (`cst.h`).
//!
//! Upstream sets are sorted `chain_list` values of pointer-sized keys compared
//! by unsigned subtraction. [`SortedSet`] keeps the same ordered-set behavior
//! over any `Ord` element. The global `CST_STATUS`, `CST_ERRCOD`, `CST_ERRCNT`,
//! `CST_MSGLVL` and `CST_MAXERR` variables and the printing `cst_error` are
//! replaced by typed [`SetError`] results.

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Bound::{Excluded, Unbounded};

/// Function call succeeded (`CST_SUCCEED`).
pub const SUCCEED: u8 = 0x00;
/// Function call failed (`CST_FAILED`).
pub const FAILED: u8 = 0x01;
/// Function call warning (`CST_WARNING`).
pub const WARNING: u8 = 0x80;
/// Function call error (`CST_ERROR`).
pub const ERROR: u8 = 0x40;
/// Function call bug (`CST_BUG`).
pub const BUG: u8 = 0x20;
/// Function call exit (`CST_EXIT`).
pub const EXIT: u8 = 0x10;
/// Bug message level (`CST_MSG__BUG`).
pub const MESSAGE_BUG: u8 = 0x01;
/// Error message level (`CST_MSG__ERR`).
pub const MESSAGE_ERROR: u8 = 0x02;
/// Warning message level (`CST_MSG__WARN`).
pub const MESSAGE_WARNING: u8 = 0x04;
/// Plain message level (`CST_MSG__MESG`).
pub const MESSAGE_PLAIN: u8 = 0x08;

/// A failed CST set operation (`cst_error` codes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SetError {
    /// The operation needs a non-empty set (`cst_error` code 2).
    EmptySet,
    /// The element is not in the set (`cst_error` code 4).
    ElementNotFound,
}

impl fmt::Display for SetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptySet => "the set is empty",
            Self::ElementNotFound => "the element is not in the set",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for SetError {}

/// The result of [`SortedSet::complement`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Complement<T> {
    /// Elements of the first set that are not in the second one.
    pub remainder: SortedSet<T>,
    /// Elements of the second set that are not in the first one; upstream
    /// reports each of them with `cst_error` code 5 but still returns the
    /// remainder.
    pub excess: SortedSet<T>,
}

/// A sorted set without duplicates (the CST `chain_list` sets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortedSet<T> {
    elements: BTreeSet<T>,
}

impl<T: Ord> Default for SortedSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> FromIterator<T> for SortedSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(elements: I) -> Self {
        Self {
            elements: elements.into_iter().collect(),
        }
    }
}

impl<T: Ord> SortedSet<T> {
    /// Creates an empty set.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            elements: BTreeSet::new(),
        }
    }

    /// Returns the number of elements.
    #[must_use]
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Returns whether the set has no element.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Iterates in ascending order.
    pub fn iter(&self) -> std::collections::btree_set::Iter<'_, T> {
        self.elements.iter()
    }

    /// Inserts an element in order; an existing element is kept
    /// (`cst_AddSetElement`).
    pub fn add(&mut self, element: T) {
        self.elements.insert(element);
    }

    /// Removes an element (`cst_RemSetElement`).
    ///
    /// # Errors
    ///
    /// Returns [`SetError::EmptySet`] for an empty set and
    /// [`SetError::ElementNotFound`] when the element is absent.
    pub fn remove(&mut self, element: &T) -> Result<(), SetError> {
        if self.elements.is_empty() {
            return Err(SetError::EmptySet);
        }
        if self.elements.remove(element) {
            Ok(())
        } else {
            Err(SetError::ElementNotFound)
        }
    }

    /// Tells whether an element is in the set (`cst_IsInSetElement`).
    ///
    /// # Errors
    ///
    /// Returns [`SetError::EmptySet`] for an empty set, as upstream does.
    pub fn contains(&self, element: &T) -> Result<bool, SetError> {
        if self.elements.is_empty() {
            Err(SetError::EmptySet)
        } else {
            Ok(self.elements.contains(element))
        }
    }

    /// Returns the smallest element, `None` for an empty set
    /// (`cst_GetFirstElement` with `CST_FAILED`).
    #[must_use]
    pub fn first(&self) -> Option<&T> {
        self.elements.first()
    }

    /// Returns the largest element, `None` for an empty set
    /// (`cst_GetLastElement` with `CST_FAILED`).
    #[must_use]
    pub fn last(&self) -> Option<&T> {
        self.elements.last()
    }

    /// Returns the smallest element strictly greater than `current`
    /// (`cst_GetNextElement`); `Ok(None)` is upstream's `CST_FAILED`.
    ///
    /// # Errors
    ///
    /// Returns [`SetError::EmptySet`] for an empty set.
    pub fn next(&self, current: &T) -> Result<Option<&T>, SetError> {
        if self.elements.is_empty() {
            return Err(SetError::EmptySet);
        }
        Ok(self.elements.range((Excluded(current), Unbounded)).next())
    }

    /// Returns the largest element strictly smaller than `current`
    /// (`cst_GetPreviousElement`); `Ok(None)` is upstream's `CST_FAILED`.
    ///
    /// # Errors
    ///
    /// Returns [`SetError::EmptySet`] for an empty set.
    pub fn previous(&self, current: &T) -> Result<Option<&T>, SetError> {
        if self.elements.is_empty() {
            return Err(SetError::EmptySet);
        }
        Ok(self.elements.range(..current).next_back())
    }

    /// Tells whether the sets share no element (`cst_DisjunctiveSet`).
    #[must_use]
    pub fn is_disjoint(&self, other: &Self) -> bool {
        self.elements.is_disjoint(&other.elements)
    }
}

impl<T: Ord + Clone> SortedSet<T> {
    /// Returns the union of two sets (`cst_CreateUnionSet`).
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        self.elements.union(&other.elements).cloned().collect()
    }

    /// Returns the intersection of two sets (`cst_CreateIntersectionSet`).
    #[must_use]
    pub fn intersection(&self, other: &Self) -> Self {
        self.elements
            .intersection(&other.elements)
            .cloned()
            .collect()
    }

    /// Returns the elements of `self` that are not in `other`
    /// (`cst_CreateComplementSet`), plus the elements of `other` that are not
    /// in `self`, which upstream reports as an error.
    #[must_use]
    pub fn complement(&self, other: &Self) -> Complement<T> {
        Complement {
            remainder: self.elements.difference(&other.elements).cloned().collect(),
            excess: other.elements.difference(&self.elements).cloned().collect(),
        }
    }
}

impl<'set, T: Ord> IntoIterator for &'set SortedSet<T> {
    type Item = &'set T;
    type IntoIter = std::collections::btree_set::Iter<'set, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
