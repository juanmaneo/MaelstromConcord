use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// Alliance's missing-item sentinel from `mut.h`.
pub const EMPTY_HT: i64 = -1;
/// Alliance's deleted-item sentinel from `mut.h`.
pub const DELETE_HT: i64 = -2;

/// Failures while creating or updating an MBK hash table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashTableError {
    /// Alliance rejects a table with no slots.
    ZeroCapacity,
    /// Alliance reserves `EMPTY_HT` and `DELETE_HT` as table sentinels.
    ReservedValue(i64),
}

impl fmt::Display for HashTableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => f.write_str("MBK hash table capacity must be non-zero"),
            Self::ReservedValue(value) => {
                write!(f, "{value} is reserved by the MBK hash table")
            }
        }
    }
}

impl std::error::Error for HashTableError {}

/// An owned Rust replacement for Alliance's `ht` hash table.
///
/// Keys use their Rust `Hash`/`Eq` semantics, and values matching Alliance's
/// `EMPTY_HT` or `DELETE_HT` sentinels are rejected. To model Alliance's
/// pointer-identity keys, use a pointer or an ID type whose equality is based
/// on identity. Missing lookups and removals use `Option` rather than C
/// sentinels.
#[derive(Clone, Debug)]
pub struct HashTable<K> {
    entries: HashMap<K, i64>,
}

impl<K: Eq + Hash> HashTable<K> {
    /// Creates a table with an initial capacity (`addht`).
    ///
    /// Alliance treats a zero size as a fatal error; Rust reports it instead.
    pub fn with_capacity(capacity: usize) -> Result<Self, HashTableError> {
        if capacity == 0 {
            return Err(HashTableError::ZeroCapacity);
        }
        Ok(Self {
            entries: HashMap::with_capacity(capacity),
        })
    }

    /// Returns the number of stored key/value pairs.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the table has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Looks up a key (`gethtitem`), returning `None` when absent.
    #[must_use]
    pub fn get<Q>(&self, key: &Q) -> Option<i64>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries.get(key).copied()
    }

    /// Inserts or replaces an item (`addhtitem`) and returns its value.
    ///
    /// Replacing an existing key has the same value semantics as Alliance;
    /// its historical count bookkeeping is not observable through this API.
    pub fn add(&mut self, key: K, value: i64) -> Result<i64, HashTableError> {
        Self::validate_value(value)?;
        self.entries.insert(key, value);
        Ok(value)
    }

    /// Inserts an item or updates it, returning whether the key already existed
    /// (`sethtitem`).
    pub fn set(&mut self, key: K, value: i64) -> Result<bool, HashTableError> {
        Self::validate_value(value)?;
        Ok(self.entries.insert(key, value).is_some())
    }

    /// Removes an item (`delhtitem`), returning its previous value if present.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<i64>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries.remove(key)
    }

    /// Visits entries in the hash table's unspecified iteration order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &i64)> {
        self.entries.iter()
    }

    /// Writes a readable table view (`viewht`) using the caller's key formatter.
    ///
    /// Unlike Alliance, this does not print to process-global stdout or expose
    /// hash-slot indexes; the Rust hash table does not promise slot ordering.
    pub fn write_view(
        &self,
        output: &mut impl fmt::Write,
        mut format_key: impl FnMut(&K) -> String,
    ) -> fmt::Result {
        writeln!(output, "MBK hash table ({} entries)", self.entries.len())?;
        for (key, value) in &self.entries {
            writeln!(output, "{}: {value}", format_key(key))?;
        }
        Ok(())
    }

    fn validate_value(value: i64) -> Result<(), HashTableError> {
        if value == EMPTY_HT || value == DELETE_HT {
            Err(HashTableError::ReservedValue(value))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DELETE_HT, EMPTY_HT, HashTable, HashTableError};

    #[test]
    fn creates_and_looks_up_items_using_rust_key_equality() {
        let mut table = HashTable::with_capacity(4).unwrap();
        assert!(table.is_empty());
        assert_eq!(table.get("missing"), None);

        assert_eq!(table.add(String::from("VDD"), 7).unwrap(), 7);
        assert_eq!(table.get("VDD"), Some(7));
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn add_replaces_values_and_set_reports_prior_presence() {
        let mut table = HashTable::with_capacity(1).unwrap();
        assert_eq!(table.add("key", 1), Ok(1));
        assert_eq!(table.add("key", 2), Ok(2));
        assert_eq!(table.get("key"), Some(2));
        assert_eq!(table.set("new", 3), Ok(false));
        assert_eq!(table.set("key", 4), Ok(true));
        assert_eq!(table.get("key"), Some(4));
        assert_eq!(table.len(), 2);
    }

    #[test]
    fn rejects_zero_capacity_and_allows_growth_beyond_initial_capacity() {
        assert!(matches!(
            HashTable::<String>::with_capacity(0),
            Err(HashTableError::ZeroCapacity)
        ));

        let mut table = HashTable::with_capacity(1).unwrap();
        for value in 0..64 {
            table.add(value, value).unwrap();
        }
        assert_eq!(table.len(), 64);
        assert_eq!(table.get(&63), Some(63));
    }

    #[test]
    fn reserved_values_are_rejected_without_mutating_the_table() {
        let mut table = HashTable::with_capacity(2).unwrap();
        for value in [EMPTY_HT, DELETE_HT] {
            assert_eq!(
                table.add("add", value),
                Err(HashTableError::ReservedValue(value))
            );
            assert_eq!(
                table.set("set", value),
                Err(HashTableError::ReservedValue(value))
            );
        }
        assert!(table.is_empty());
    }

    #[test]
    fn removal_returns_old_value_and_absent_removal_is_empty() {
        let mut table = HashTable::with_capacity(2).unwrap();
        table.add("key", 11).unwrap();

        assert_eq!(table.remove("key"), Some(11));
        assert_eq!(table.remove("key"), None);
        assert_eq!(table.get("key"), None);
        assert!(table.is_empty());
    }

    #[test]
    fn write_view_formats_all_entries_without_assuming_an_order() {
        let mut table = HashTable::with_capacity(2).unwrap();
        table.add("first", 1).unwrap();
        table.add("second", 2).unwrap();
        let mut output = String::new();

        table
            .write_view(&mut output, |key| format!("<{}>", key))
            .unwrap();

        assert!(output.contains("MBK hash table (2 entries)"));
        assert!(output.contains("<first>: 1"));
        assert!(output.contains("<second>: 2"));
    }
}
