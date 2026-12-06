use std::collections::HashMap;
use std::collections::hash_map::Entry;

pub const UPSTREAM_HEADERS: &[&str] = &["aut.h"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashElement {
    key: String,
    value: i64,
}

impl HashElement {
    pub fn key(&self) -> &str {
        &self.key
    }

    pub const fn value(&self) -> i64 {
        self.value
    }
}

#[derive(Debug, Default)]
pub struct HashTable {
    elements: HashMap<String, HashElement>,
}

impl HashTable {
    pub fn new(initial_capacity: usize) -> Self {
        Self {
            elements: HashMap::with_capacity(initial_capacity),
        }
    }

    pub fn add(&mut self, key: impl Into<String>, value: i64) -> &HashElement {
        let key = key.into();
        match self.elements.entry(key) {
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

    pub fn search(&self, key: &str) -> Option<&HashElement> {
        self.elements.get(key)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        self.elements.remove(key).is_some()
    }

    pub fn reset(&mut self) {
        self.elements.clear();
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}
