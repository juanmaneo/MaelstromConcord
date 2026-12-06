use std::collections::HashMap;

pub const UPSTREAM_HEADERS: &[&str] = &["abe.h"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BehaviorRecord {
    short_fields: [i16; 7],
    pointer_value: i64,
}

impl BehaviorRecord {
    fn write(&mut self, field: i64, value: i64) {
        match field {
            0..=6 => self.short_fields[field as usize] = value as i16,
            7 => self.pointer_value = value,
            _ => {}
        }
    }

    fn read(self, field: i32) -> i64 {
        match field {
            0..=6 => i64::from(self.short_fields[field as usize]),
            7 => self.pointer_value,
            _ => 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct BehaviorDictionary {
    entries: HashMap<String, HashMap<String, BehaviorRecord>>,
}

impl BehaviorDictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, key: &str, context: &str, field: i64, value: i64) {
        self.entries
            .entry(key.to_owned())
            .or_default()
            .entry(context.to_owned())
            .or_default()
            .write(field, value);
    }

    pub fn check(&self, key: &str, context: &str, field: i32) -> i64 {
        self.entries
            .get(key)
            .and_then(|contexts| contexts.get(context))
            .copied()
            .map_or(0, |record| record.read(field))
    }

    pub fn clear(&mut self) {
        self.entries = HashMap::new();
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
