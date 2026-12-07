use std::cmp::Ordering;
use std::collections::HashSet;

/// Stores canonical MBK names for one Concord context.
///
/// Alliance's name allocator is process-global and uses pointer identity. Concord
/// scopes the table explicitly and exposes owned string values, so interned-name
/// identity is represented by string equality instead.
#[derive(Debug, Default)]
pub struct NameTable {
    names: HashSet<String>,
}

impl NameTable {
    /// Creates an empty name table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the canonical lowercase form of `name`, recording it in this table.
    #[must_use]
    pub fn intern(&mut self, name: &str) -> String {
        let canonical = name.to_ascii_lowercase();
        self.names.insert(canonical.clone());
        canonical
    }

    /// Finds the canonical name if it has already been interned.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<String> {
        let canonical = name.to_ascii_lowercase();
        self.names.get(&canonical).cloned()
    }

    /// Returns the number of distinct canonical names stored in this table.
    #[must_use]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// Returns whether this table contains no names.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// Creates and interns an MBK vector name in the form `radical index`.
#[must_use]
pub fn vectorize(names: &mut NameTable, radical: &str, index: i64) -> String {
    let vector_name = format!("{radical} {index}");
    names.intern(&vector_name)
}

/// Returns the radical before the first literal space, or the unchanged name.
#[must_use]
pub fn vector_radical(name: &str) -> String {
    match name.split_once(' ') {
        Some((radical, _)) => radical.to_ascii_lowercase(),
        None => name.to_owned(),
    }
}

/// Returns the integer prefix following the first space, matching `atoi` semantics.
///
/// `None` indicates that the name has no space or that its numeric prefix is outside
/// the range of an Alliance `int`. A present but nonnumeric suffix maps to zero.
#[must_use]
#[expect(
    clippy::manual_ok_err,
    reason = "The conversion error is deliberately mapped to a missing MBK index without discarding it through Result::ok."
)]
pub fn vector_index(name: &str) -> Option<i32> {
    let (_, suffix) = name.split_once(' ')?;
    let trimmed = suffix.trim_start_matches(|character: char| character.is_ascii_whitespace());
    let mut characters = trimmed.chars().peekable();
    let negative = match characters.peek() {
        Some('-') => {
            characters.next();
            true
        }
        Some('+') => {
            characters.next();
            false
        }
        _ => false,
    };
    let mut magnitude = 0_i64;
    let mut digit_count = 0_usize;
    for character in characters {
        if !character.is_ascii_digit() {
            break;
        }
        let digit = i64::from(character as u8 - b'0');
        magnitude = magnitude.checked_mul(10)?.checked_add(digit)?;
        digit_count += 1;
    }
    if digit_count == 0 {
        return Some(0);
    }
    let signed = if negative { -magnitude } else { magnitude };
    match i32::try_from(signed) {
        Ok(index) => Some(index),
        Err(_) => None,
    }
}

/// Compares MBK names by their first whitespace-delimited field, then by length and text.
#[must_use]
pub fn natural_cmp(left: &str, right: &str) -> Ordering {
    let left_field = left
        .split_once(char::is_whitespace)
        .map_or(left, |(field, _)| field);
    let right_field = right
        .split_once(char::is_whitespace)
        .map_or(right, |(field, _)| field);
    match left_field.cmp(right_field) {
        Ordering::Equal if left.len() != right.len() => left.len().cmp(&right.len()),
        Ordering::Equal => left.cmp(right),
        ordering => ordering,
    }
}
