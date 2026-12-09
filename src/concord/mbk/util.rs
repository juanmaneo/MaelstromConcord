use std::cmp::Ordering;
use std::collections::HashSet;
use std::ffi::{CStr, CString};
use std::sync::{Arc, Mutex, OnceLock};

/// An immutable, process-interned string suitable for storing an Alliance name.
pub type InternedName = Arc<str>;

static INTERNED_NAMES: OnceLock<Mutex<HashSet<InternedName>>> = OnceLock::new();

/// Interns the exact spelling of `name`, returning the process-wide shared allocation.
///
/// The pool intentionally keeps names alive for the process lifetime, matching Alliance's
/// `namealloc` storage lifetime. Use [`namealloc`] for Alliance's lowercase canonicalization.
#[must_use]
pub fn intern_name(name: &str) -> InternedName {
    let names = INTERNED_NAMES.get_or_init(|| Mutex::new(HashSet::new()));
    let mut names = names
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(interned) = names.get(name) {
        return Arc::clone(interned);
    }
    let interned: InternedName = Arc::from(name);
    names.insert(Arc::clone(&interned));
    interned
}

/// Runs `f` on the ASCII-lowercase spelling of `name` without heap allocation for short names.
///
/// Names up to 64 bytes are lowercased in a stack buffer; longer names fall back to a heap
/// copy. This is the allocation-free way to build a lookup key for canonical-name maps.
pub fn with_canonical<R>(name: &str, f: impl FnOnce(&str) -> R) -> R {
    const STACK_LIMIT: usize = 64;
    if name.len() > STACK_LIMIT {
        return f(&lowercase(name));
    }
    let mut buffer = [0_u8; STACK_LIMIT];
    let canonical = &mut buffer[..name.len()];
    canonical.copy_from_slice(name.as_bytes());
    canonical.make_ascii_lowercase();
    let canonical =
        std::str::from_utf8(canonical).expect("ASCII lowercasing preserves UTF-8 validity");
    f(canonical)
}

/// Implements Alliance `namealloc`: canonicalizes to ASCII lowercase and interns globally.
///
/// Short names are lowercased on the stack so that a lookup hit allocates nothing.
#[must_use]
pub fn namealloc(name: &str) -> InternedName {
    with_canonical(name, intern_name)
}

/// Looks up a canonical name in Alliance's process-wide pool without interning it.
///
/// Short names use stack-only ASCII lowercasing, and a miss does not initialize the pool.
#[must_use]
pub fn namefind(name: &str) -> Option<InternedName> {
    with_canonical(name, |canonical| {
        let names = INTERNED_NAMES.get()?;
        let names = names
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        names.get(canonical).cloned()
    })
}

/// Stores canonical MBK names for a Concord context, sharing their process-wide allocations.
#[derive(Debug, Default)]
pub struct NameTable {
    names: HashSet<InternedName>,
}

impl NameTable {
    /// Creates an empty name table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the canonical lowercase form of `name`, recording it in this table.
    #[must_use]
    pub fn intern(&mut self, name: &str) -> InternedName {
        let canonical = namealloc(name);
        self.names.insert(Arc::clone(&canonical));
        canonical
    }

    /// Finds the canonical name if it has already been interned in this table.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<InternedName> {
        with_canonical(name, |canonical| self.names.get(canonical).cloned())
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

/// Copies a nullable C string into an owned Rust C string.
///
/// This is the ownership-safe equivalent of Alliance `mbkstrdup`; `None` represents a null
/// pointer, and the returned `CString` uses Rust's allocator and drop semantics.
#[must_use]
pub fn duplicate_c_string(value: Option<&CStr>) -> Option<CString> {
    value.map(CStr::to_owned)
}

/// Returns the ASCII-lowercase spelling used by MBK's `downstr` helper.
#[must_use]
pub fn lowercase(name: &str) -> String {
    name.to_ascii_lowercase()
}

/// Returns the ASCII-uppercase spelling used by MBK's `upstr` helper.
#[must_use]
pub fn uppercase(name: &str) -> String {
    name.to_ascii_uppercase()
}

/// Finds a substring in the final separator-delimited name field.
///
/// The result is the byte offset into `name`, matching `instr`'s pointer result.
/// `None` represents the C helper's null result when no match exists.
#[must_use]
pub fn find_in_segment(name: &str, needle: &str, separator: Option<char>) -> Option<usize> {
    let segment = match separator {
        Some(delimiter) => name
            .rsplit_once(delimiter)
            .map_or(name, |(_, suffix)| suffix),
        None => name,
    };
    let segment_start = name.len() - segment.len();
    segment.find(needle).map(|index| segment_start + index)
}

/// Joins two MBK names with their configured separator and interns the result.
#[must_use]
pub fn concat_name(
    names: &mut NameTable,
    first: &str,
    second: &str,
    separator: char,
) -> InternedName {
    names.intern(&format!("{first}{separator}{second}"))
}

/// Creates an Alliance `nameindex` value using an explicit separator.
#[must_use]
pub fn name_index(name: &str, index: i64, separator: char) -> InternedName {
    namealloc(&format!("{name}{separator}{index}"))
}

/// Creates and interns an MBK vector name in the form `radical index`.
#[must_use]
pub fn vectorize(names: &mut NameTable, radical: &str, index: i64) -> InternedName {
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

#[cfg(test)]
mod tests {
    use super::{InternedName, duplicate_c_string, name_index, namealloc, namefind};
    use std::ffi::CString;
    use std::sync::Arc;

    #[test]
    fn duplicate_c_string_copies_bytes_and_preserves_null_input() {
        let source = CString::new([b'm', b'b', b'k', 0xff]).expect("valid C string bytes");
        let copy = duplicate_c_string(Some(source.as_c_str())).expect("non-null input");

        assert_eq!(copy.as_bytes(), source.as_bytes());
        assert_ne!(copy.as_ptr(), source.as_ptr());
        assert_eq!(duplicate_c_string(None), None);
    }

    #[test]
    fn namefind_looks_up_without_allocating_a_miss_and_returns_shared_names() {
        let name = "ConcordNameFindRegression_47c51a";
        assert!(namefind(name).is_none());

        let allocated = namealloc(name);
        let found = namefind(name).expect("namealloc should intern the canonical spelling");
        assert_eq!(&*found, "concordnamefindregression_47c51a");
        assert!(Arc::ptr_eq(&allocated, &found));
    }

    #[test]
    fn name_index_uses_explicit_separator_and_process_interning() {
        let indexed: InternedName = name_index("Top/Cell", -9, '/');
        let repeated = namealloc("TOP/CELL/-9");

        assert_eq!(&*indexed, "top/cell/-9");
        assert!(Arc::ptr_eq(&indexed, &repeated));
    }
}
