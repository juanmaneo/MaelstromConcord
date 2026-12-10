use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::hash_map::Entry;
use std::sync::{Mutex, OnceLock};

use super::mbk::util::InternedName;

static AUT_NAMES: OnceLock<Mutex<HashSet<InternedName>>> = OnceLock::new();

/// The upstream header providing Concord's AUT surface.
pub const UPSTREAM_HEADERS: &[&str] = &["aut.h"];

/// Returns the POSIX basename, stripping a matching dot-prefixed extension as Alliance does.
/// Input strings are interpreted up to their first NUL byte, like C strings.
#[must_use]
pub fn aut_basename(path: &str, extension: Option<&str>) -> String {
    let c_path = truncate_at_nul(path);
    let trimmed = c_path.trim_end_matches('/');
    let base = if trimmed.is_empty() {
        if c_path.is_empty() { "." } else { "/" }
    } else {
        trimmed.rsplit('/').next().unwrap_or(trimmed)
    };
    extension
        .and_then(|ext| base.strip_suffix(truncate_at_nul(ext)))
        .and_then(|stem| stem.strip_suffix('.'))
        .unwrap_or(base)
        .to_owned()
}

/// Implements Alliance `autnamealloc`: interns the exact spelling of a name.
///
/// Unlike MBK `namealloc`, no case folding is applied. The input is read up to its first
/// NUL byte like a C string, and `None` (a NULL pointer) yields `None`. Equal spellings
/// share one allocation for the process lifetime, in a pool separate from MBK's.
#[must_use]
pub fn aut_namealloc(name: Option<&str>) -> Option<InternedName> {
    let text = truncate_at_nul(name?);
    let names = AUT_NAMES.get_or_init(|| Mutex::new(HashSet::new()));
    let mut names = names
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(interned) = names.get(text) {
        return Some(InternedName::clone(interned));
    }
    let interned = InternedName::from(text);
    names.insert(InternedName::clone(&interned));
    Some(interned)
}

/// Returns Alliance `sortautarray` indices ordered by descending value, using `sortautcompare`.
///
/// The comparison is overflow-free, unlike the C subtraction.
///
/// # Errors
///
/// This operation is infallible.
#[must_use]
pub fn sort_aut_array(values: &[i64]) -> Vec<usize> {
    sort_aut_array_by(values, i64::cmp)
}

/// Returns Alliance `sortautarray` indices for a custom comparison callback.
///
/// This reproduces the upstream two-phase heap sort, including its tie order: the
/// result lists indices from the greatest comparison value to the least. `values`
/// is never modified.
///
/// # Errors
///
/// This operation is infallible.
#[must_use]
pub fn sort_aut_array_by<T>(
    values: &[T],
    mut compare: impl FnMut(&T, &T) -> Ordering,
) -> Vec<usize> {
    let mut order_of = |left: usize, right: usize| compare(&values[left], &values[right]);
    let mut indices: Vec<usize> = Vec::with_capacity(values.len());

    for last in 0..values.len() {
        indices.push(last);
        let mut node = last;
        // HEAP_FATHER(node) is -1 for the root, which ends the sift-up.
        while node > 0 {
            let father = (node - 1) / 2;
            let father_index = indices[father];
            if order_of(father_index, last) != Ordering::Greater {
                break;
            }
            indices[father] = last;
            indices[node] = father_index;
            node = father;
        }
    }

    for last in (0..values.len()).rev() {
        let moved_index = indices[last];
        indices.swap(last, 0);
        let mut node = 0;
        loop {
            let left = 2 * node + 1;
            let right = left + 1;
            if left >= last {
                break;
            }
            let left_index = indices[left];
            let right_index = indices[right];
            let (child, child_index) =
                if right < last && order_of(right_index, left_index) == Ordering::Less {
                    (right, right_index)
                } else {
                    (left, left_index)
                };
            if order_of(moved_index, child_index) != Ordering::Greater {
                break;
            }
            indices[child] = moved_index;
            indices[node] = child_index;
            node = child;
        }
    }
    indices
}

fn truncate_at_nul(text: &str) -> &str {
    text.split('\0').next().unwrap_or_default()
}

/// An owned key-value item from an AUT hash table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashElement {
    key: String,
    value: i64,
}

impl HashElement {
    /// Returns the value-owned key.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Returns the stored signed value.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn value(&self) -> i64 {
        self.value
    }
}

/// An owned replacement for Alliance's single-key AUT hash table.
///
/// Rust string value equality replaces Alliance's interned-pointer key identity.
#[derive(Debug, Default)]
pub struct HashTable {
    elements: HashMap<String, HashElement>,
}

impl HashTable {
    /// Creates a hash table with the requested initial capacity.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn new(initial_capacity: usize) -> Self {
        Self {
            elements: HashMap::with_capacity(initial_capacity),
        }
    }

    /// Inserts or updates an element and returns the stored entry.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn add(&mut self, key: impl Into<String>, value: i64) -> &HashElement {
        let owned_key = key.into();
        match self.elements.entry(owned_key) {
            Entry::Occupied(entry) => {
                let element = entry.into_mut();
                element.value = value;
                element
            }
            Entry::Vacant(entry) => {
                let key = entry.key().clone();
                entry.insert(HashElement { key, value })
            }
        }
    }

    /// Finds an element by string value.
    ///
    /// # Errors
    ///
    /// This lookup is infallible; missing keys are represented by `None`.
    pub fn search(&self, key: &str) -> Option<&HashElement> {
        self.elements.get(key)
    }

    /// Removes an element and reports whether a key was present.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn delete(&mut self, key: &str) -> bool {
        self.elements.remove(key).is_some()
    }

    /// Removes every element while retaining the table for reuse.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn reset(&mut self) {
        self.elements.clear();
    }

    /// Returns the number of stored elements.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Returns an iterator over stored elements for read-only table views.
    pub fn iter(&self) -> impl Iterator<Item = &HashElement> {
        self.elements.values()
    }

    /// Returns whether the table contains no elements.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

/// An owned item from Alliance's two-key AUT hash table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashElement2 {
    key1: String,
    key2: String,
    value: i64,
}

impl HashElement2 {
    /// Returns the first value-owned key.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn key1(&self) -> &str {
        &self.key1
    }

    /// Returns the second value-owned key.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn key2(&self) -> &str {
        &self.key2
    }

    /// Returns the stored signed value.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn value(&self) -> i64 {
        self.value
    }
}

/// An owned replacement for Alliance's two-key AUT hash table.
///
/// Both keys use Rust string value equality instead of Alliance's interned-pointer identity.
#[derive(Debug, Default)]
pub struct HashTable2 {
    elements: HashMap<String, HashMap<String, HashElement2>>,
}

impl HashTable2 {
    /// Creates a two-key hash table with the requested initial capacity.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn new(initial_capacity: usize) -> Self {
        Self {
            elements: HashMap::with_capacity(initial_capacity),
        }
    }

    /// Inserts or updates an element and returns the stored entry.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn add(
        &mut self,
        input_key1: impl Into<String>,
        input_key2: impl Into<String>,
        value: i64,
    ) -> &HashElement2 {
        let owned_key1 = input_key1.into();
        let owned_key2 = input_key2.into();
        let contexts = self.elements.entry(owned_key1.clone()).or_default();
        match contexts.entry(owned_key2) {
            Entry::Occupied(entry) => {
                let element = entry.into_mut();
                element.value = value;
                element
            }
            Entry::Vacant(entry) => {
                let key2_for_element = entry.key().clone();
                entry.insert(HashElement2 {
                    key1: owned_key1,
                    key2: key2_for_element,
                    value,
                })
            }
        }
    }

    /// Finds an element by the value of both keys.
    ///
    /// # Errors
    ///
    /// This lookup is infallible; missing key pairs are represented by `None`.
    pub fn search(&self, key1: &str, key2: &str) -> Option<&HashElement2> {
        self.elements
            .get(key1)
            .and_then(|contexts| contexts.get(key2))
    }

    /// Removes an element and reports whether the key pair was present.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn delete(&mut self, key1: &str, key2: &str) -> bool {
        let mut removed = false;
        let mut remove_key1 = false;
        if let Some(contexts) = self.elements.get_mut(key1) {
            removed = contexts.remove(key2).is_some();
            remove_key1 = contexts.is_empty();
        }
        if remove_key1 {
            self.elements.remove(key1);
        }
        removed
    }

    /// Removes every element while retaining the table for reuse.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn reset(&mut self) {
        self.elements.clear();
    }

    /// Returns the number of stored key pairs.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn len(&self) -> usize {
        self.elements.values().map(HashMap::len).sum()
    }

    /// Returns an iterator over stored key pairs for read-only table views.
    pub fn iter(&self) -> impl Iterator<Item = &HashElement2> {
        self.elements.values().flat_map(HashMap::values)
    }

    /// Returns whether the table contains no key pairs.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}
