//! Translation of arbitrary names into legal VHDL identifiers
//! (`beh_vhdlname`, `beh_vhvector`).
//!
//! Upstream keeps its dictionaries in function-local statics; [`VhdlNames`]
//! owns them instead.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::concord::mbk::util::lowercase;

const KEYWORDS: [&str; 93] = [
    "abs",
    "access",
    "after",
    "alias",
    "all",
    "and",
    "architecture",
    "array",
    "assert",
    "attribute",
    "begin",
    "bit",
    "bit_vector",
    "block",
    "body",
    "buffer",
    "bus",
    "case",
    "component",
    "configuration",
    "constant",
    "disconnect",
    "downto",
    "else",
    "elsif",
    "end",
    "entity",
    "error",
    "exit",
    "file",
    "for",
    "function",
    "generate",
    "generic",
    "guarded",
    "if",
    "in",
    "inout",
    "is",
    "label",
    "library",
    "linkage",
    "loop",
    "map",
    "mod",
    "mux_bit",
    "mux_vector",
    "nand",
    "natural",
    "new",
    "next",
    "nor",
    "not",
    "null",
    "of",
    "on",
    "open",
    "or",
    "others",
    "out",
    "package",
    "port",
    "procedure",
    "process",
    "range",
    "record",
    "reg_bit",
    "reg_vector",
    "register",
    "rem",
    "report",
    "return",
    "select",
    "severity",
    "signal",
    "stable",
    "subtype",
    "then",
    "to",
    "transport",
    "type",
    "units",
    "until",
    "use",
    "variable",
    "wait",
    "warning",
    "when",
    "while",
    "with",
    "wor_bit",
    "wor_vector",
    "xor",
];

/// A failed VHDL name translation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VhdlNameError {
    /// The name to translate is empty; upstream reads before its buffer then.
    EmptyName,
}

impl fmt::Display for VhdlNameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyName => "an empty name has no VHDL translation",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for VhdlNameError {}

/// The VHDL name dictionary behind `beh_vhdlname` and `beh_vhvector`.
///
/// Each distinct name keeps the translation it received first, and no two
/// names share a translation or take a VHDL keyword.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VhdlNames {
    used: HashSet<String>,
    translations: HashMap<String, String>,
}

impl Default for VhdlNames {
    fn default() -> Self {
        Self::new()
    }
}

impl VhdlNames {
    /// Creates a dictionary that already reserves the 93 VHDL keywords.
    #[must_use]
    pub fn new() -> Self {
        Self {
            used: KEYWORDS
                .iter()
                .map(|keyword| (*keyword).to_owned())
                .collect(),
            translations: HashMap::new(),
        }
    }

    /// Returns the legal VHDL identifier of a name (`beh_vhdlname`).
    ///
    /// The name is interned (lower-cased) first. Every illegal character, and
    /// every digit in first position, becomes `_`, prefixed with `v` when it
    /// follows another illegal character or opens the name; a trailing `_`
    /// gets a `0`. A result that was already given out gets `_0`, `_1`, ...
    /// appended until it is unique.
    ///
    /// # Errors
    ///
    /// Returns [`VhdlNameError::EmptyName`] for an empty name.
    pub fn vhdl_name(&mut self, name: &str) -> Result<String, VhdlNameError> {
        if name.is_empty() {
            return Err(VhdlNameError::EmptyName);
        }
        let interned = lowercase(name);
        if let Some(translation) = self.translations.get(&interned) {
            return Ok(translation.clone());
        }
        let base = legalize(&interned);
        let mut candidate = base.clone();
        let mut number = 0_u32;
        while self.used.contains(&candidate) {
            candidate = format!("{base}_{number}");
            number += 1;
        }
        self.used.insert(candidate.clone());
        self.translations.insert(interned, candidate.clone());
        Ok(candidate)
    }

    /// Returns the legal VHDL name of a vector element such as `bus 3` or
    /// `sig'attr` (`beh_vhvector`).
    ///
    /// The part before the first space or quote goes through
    /// [`VhdlNames::vhdl_name`]; a space then turns the rest into `(rest)` and
    /// a quote keeps it after `'`. The result is interned.
    ///
    /// # Errors
    ///
    /// Returns [`VhdlNameError::EmptyName`] when nothing precedes the first
    /// space or quote.
    pub fn vector_name(&mut self, name: &str) -> Result<String, VhdlNameError> {
        let (head, tail) = split_vector(name);
        let translated = self.vhdl_name(head)?;
        Ok(match tail {
            None => translated,
            Some((open, close, rest)) => lowercase(&format!("{translated}{open}{rest}{close}")),
        })
    }
}

fn legalize(name: &str) -> String {
    let mut legal = String::new();
    let mut after_illegal = true;
    for (position, byte) in name.bytes().enumerate() {
        if byte.is_ascii_alphabetic() || (byte.is_ascii_digit() && position != 0) {
            legal.push(char::from(byte));
            after_illegal = false;
        } else {
            if after_illegal {
                legal.push('v');
            }
            legal.push('_');
            after_illegal = true;
        }
    }
    if after_illegal {
        legal.push('0');
    }
    legal
}

// Returns the head before the first space or quote and, when there is one, the
// text to put before and after the remainder.
fn split_vector(name: &str) -> (&str, Option<(&'static str, &'static str, &str)>) {
    match (name.split_once(' '), name.split_once('\'')) {
        (None, None) => (name, None),
        (Some((head, rest)), None) => (head, Some((" (", ")", rest))),
        (None, Some((head, rest))) => (head, Some(("'", "", rest))),
        (Some((space_head, space_rest)), Some((quote_head, quote_rest))) => {
            if space_head.len() < quote_head.len() {
                (space_head, Some((" (", ")", space_rest)))
            } else {
                (quote_head, Some(("'", "", quote_rest)))
            }
        }
    }
}
