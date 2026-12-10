/// Header files installed by the upstream Alliance `ctl` package.
pub const UPSTREAM_HEADERS: &[&str] = &["ctl.h"];

use std::ffi::c_long;

/// One source location used by a CTL declaration, type, or formula.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLine {
    source: Option<String>,
    line: c_long,
}

impl SourceLine {
    /// Returns the optional source name; `None` represents an unqualified CTL line.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    /// Returns the source line number.
    #[must_use]
    pub const fn line(&self) -> c_long {
        self.line
    }
}

/// Ordered, deduplicating equivalent of Alliance's `ctlline_list`.
///
/// Repeated source-line pairs return the existing entry. Entries for each source are maintained
/// in ascending line order; entries belonging to other sources retain their relative order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceLineList {
    entries: Vec<SourceLine>,
}

impl SourceLineList {
    /// Creates an empty source-line list.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Adds a source location, returning the existing entry when the pair is already present.
    pub fn add(&mut self, source: Option<&str>, line: c_long) -> &SourceLine {
        let mut insertion_index = 0;
        let mut matching_index = None;

        for (entry_position, entry) in self.entries.iter().enumerate() {
            if entry.source.as_deref() == source {
                if entry.line == line {
                    matching_index = Some(entry_position);
                    break;
                }
                if entry.line < line {
                    insertion_index = entry_position + 1;
                }
            }
        }

        if let Some(existing_position) = matching_index {
            return &self.entries[existing_position];
        }

        self.entries.insert(
            insertion_index,
            SourceLine {
                source: source.map(str::to_owned),
                line,
            },
        );
        &self.entries[insertion_index]
    }

    /// Removes the entry with the matching source and line, returning whether it existed.
    ///
    /// Unlike `delctlline`, which identifies a node by pointer, this uses the
    /// list's unique source-line key.
    pub fn delete(&mut self, source: Option<&str>, line: c_long) -> bool {
        if let Some(position) = self
            .entries
            .iter()
            .position(|entry| entry.source.as_deref() == source && entry.line == line)
        {
            self.entries.remove(position);
            true
        } else {
            false
        }
    }

    /// Returns the entries in linked-list order.
    #[must_use]
    pub fn entries(&self) -> &[SourceLine] {
        &self.entries
    }

    /// Returns whether the list has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
