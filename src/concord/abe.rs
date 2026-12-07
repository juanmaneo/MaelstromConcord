use std::collections::HashMap;

pub const UPSTREAM_HEADERS: &[&str] = &["abe.h"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BehaviorRecord {
    short_fields: [i16; 7],
    pointer_value: i64,
}

impl BehaviorRecord {
    fn write(&mut self, field: i64, value: i64) {
        let bytes = value.to_le_bytes();
        let short_value = i16::from_le_bytes([bytes[0], bytes[1]]);
        match field {
            0 => self.short_fields[0] = short_value,
            1 => self.short_fields[1] = short_value,
            2 => self.short_fields[2] = short_value,
            3 => self.short_fields[3] = short_value,
            4 => self.short_fields[4] = short_value,
            5 => self.short_fields[5] = short_value,
            6 => self.short_fields[6] = short_value,
            7 => self.pointer_value = value,
            _ => {}
        }
    }

    fn read(self, field: i32) -> i64 {
        match field {
            0 => i64::from(self.short_fields[0]),
            1 => i64::from(self.short_fields[1]),
            2 => i64::from(self.short_fields[2]),
            3 => i64::from(self.short_fields[3]),
            4 => i64::from(self.short_fields[4]),
            5 => i64::from(self.short_fields[5]),
            6 => i64::from(self.short_fields[6]),
            7 => self.pointer_value,
            _ => 0,
        }
    }
}

/// An owned replacement for Alliance's pointer-keyed behavior dictionary.
///
/// Key and context lookup uses Rust string value equality instead of C pointer identity.
#[derive(Debug, Default)]
pub struct BehaviorDictionary {
    entries: HashMap<String, HashMap<String, BehaviorRecord>>,
}

impl BehaviorDictionary {
    /// Creates an empty behavior dictionary.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores one value under a key, context, and field number.
    ///
    /// Fields 0 through 6 retain the low 16 bits as signed values; field 7 stores an `i64`.
    /// Other field numbers leave the record unchanged, although the key and context are created.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn add(&mut self, key: &str, context: &str, field: i64, value: i64) {
        self.entries
            .entry(key.to_owned())
            .or_default()
            .entry(context.to_owned())
            .or_default()
            .write(field, value);
    }

    /// Reads a stored field, returning zero for an absent key, context, or field.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn check(&self, key: &str, context: &str, field: i32) -> i64 {
        self.entries
            .get(key)
            .and_then(|contexts| contexts.get(context))
            .copied()
            .map_or(0, |record| record.read(field))
    }

    /// Removes all keys and contexts from the dictionary.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Returns whether the dictionary contains no keys.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
