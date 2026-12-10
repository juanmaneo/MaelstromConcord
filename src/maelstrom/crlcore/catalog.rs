//! The `CRL::Catalog::State` value from Coriolis v2.5.4 (`crlcore/Catalog.{h,cpp}`).
//!
//! Flags and depth retain their C++ `unsigned int` representation, including unknown flag bits.
//! The flag setters return the C++ boolean result, not the Python wrappers' `None`.
//! Associations use Hurricane's database-scoped [`CellId`] and [`LibraryId`] handles.
//!
//! This slice does not implement the Catalog registry, file I/O, JSON, or CatalogProperty lifecycle.
//! In particular, [`State::set_cell`] cannot yet propagate Pad/Feed flags to a Hurricane cell:
//! those cell attributes are not available in the Rust database. Dropping a state does not remove
//! a cell property, and destroying a cell does not automatically clear the stored ID. Python
//! address-based repr/comparison/hash are not modeled; [`std::fmt::Display`] is the upstream
//! six-character state string, while `Debug` is ordinary Rust field-oriented output.

use std::fmt;

use crate::maelstrom::database::{CellId, DataBase, DatabaseError, LibraryId};

/// Catalog metadata for a cell, independent of any Catalog registry.
///
/// All flag predicates and setters act on this state alone. `setCell` in C++ propagates Pad and
/// Feed only when associating a non-null cell, not when subsequently changing the state flags.
#[derive(Debug)]
pub struct State {
    flags: u32,
    depth: u32,
    cell: Option<CellId>,
    library: Option<LibraryId>,
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    /// `TerminalNetlist`: do not explore the cell's hierarchy.
    pub const TERMINAL_NETLIST: u32 = 1 << 0;
    /// `Feed`: feed-through cell.
    pub const FEED: u32 = 1 << 1;
    /// `Pad`: IO pad cell (C++ only; not registered by `PyCatalogState`).
    pub const PAD: u32 = 1 << 2;
    /// `GDS`: GDSII import.
    pub const GDS: u32 = 1 << 3;
    /// `Delete`: Catalog Delete attribute.
    pub const DELETE: u32 = 1 << 4;
    /// `Logical`: a logical/netlist view is present.
    pub const LOGICAL: u32 = 1 << 5;
    /// `Physical`: a physical/layout view is present.
    pub const PHYSICAL: u32 = 1 << 6;
    /// `InMemory`: the cell is loaded in memory.
    pub const IN_MEMORY: u32 = 1 << 7;
    /// `Foreign`: search foreign Hurricane libraries.
    pub const FOREIGN: u32 = 1 << 8;
    /// `VstUseConcat`: VST concatenation option.
    pub const VST_USE_CONCAT: u32 = 1 << 9;
    /// `VstNoLowerCase`: VST case-handling option.
    pub const VST_NO_LOWER_CASE: u32 = 1 << 10;
    /// `VstUniquifyUpperCase`: VST uppercase-name uniquification option.
    pub const VST_UNIQUIFY_UPPER_CASE: u32 = 1 << 11;
    /// `VstNoLinkage`: VST linkage option.
    pub const VST_NO_LINKAGE: u32 = 1 << 12;
    /// `Views`: the physical and logical view bits, not a separate bit.
    pub const VIEWS: u32 = Self::PHYSICAL | Self::LOGICAL;

    /// Constructs a state with no flags, depth one, and no cell or library (`State()`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            flags: 0,
            depth: 1,
            cell: None,
            library: None,
        }
    }

    /// Tests `TerminalNetlist` (`isTerminalNetlist`).
    #[must_use]
    pub const fn is_terminal_netlist(&self) -> bool {
        self.flags & Self::TERMINAL_NETLIST != 0
    }

    /// Tests `Feed` (`isFeed`).
    #[must_use]
    pub const fn is_feed(&self) -> bool {
        self.flags & Self::FEED != 0
    }

    /// Tests `Pad` (`isPad`, C++ only).
    #[must_use]
    pub const fn is_pad(&self) -> bool {
        self.flags & Self::PAD != 0
    }

    /// Tests `GDS` (`isGds`).
    #[must_use]
    pub const fn is_gds(&self) -> bool {
        self.flags & Self::GDS != 0
    }

    /// Tests `Delete` (`isDelete`).
    #[must_use]
    pub const fn is_delete(&self) -> bool {
        self.flags & Self::DELETE != 0
    }

    /// Tests `Physical` (`isPhysical`).
    #[must_use]
    pub const fn is_physical(&self) -> bool {
        self.flags & Self::PHYSICAL != 0
    }

    /// Tests `Logical` (`isLogical`).
    #[must_use]
    pub const fn is_logical(&self) -> bool {
        self.flags & Self::LOGICAL != 0
    }

    /// Tests `InMemory` (`isInMemory`).
    #[must_use]
    pub const fn is_in_memory(&self) -> bool {
        self.flags & Self::IN_MEMORY != 0
    }

    /// Returns the intersection of the stored flags and `mask` (`getFlags`).
    ///
    /// Pass `u32::MAX` for C++'s omitted-mask default `(unsigned int)-1`.
    #[must_use]
    pub const fn get_flags(&self, mask: u32) -> u32 {
        self.flags & mask
    }

    /// Sets or clears every bit in `mask`, preserving all other bits (`setFlags`).
    ///
    /// Returns whether **any** masked bit is set afterward, not whether the state changed.
    /// A zero mask always returns false; unknown bits are accepted and retained.
    pub const fn set_flags(&mut self, mask: u32, value: bool) -> bool {
        if value {
            self.flags |= mask;
        } else {
            self.flags &= !mask;
        }
        self.flags & mask != 0
    }

    /// Sets/clears `TerminalNetlist` and returns its resulting value (`setTerminalNetlist`).
    pub const fn set_terminal_netlist(&mut self, value: bool) -> bool {
        self.set_flags(Self::TERMINAL_NETLIST, value)
    }

    /// Sets/clears `Feed` and returns its resulting value (`setFeed`).
    pub const fn set_feed(&mut self, value: bool) -> bool {
        self.set_flags(Self::FEED, value)
    }

    /// Sets/clears `Pad` and returns its resulting value (`setPad`, C++ only).
    pub const fn set_pad(&mut self, value: bool) -> bool {
        self.set_flags(Self::PAD, value)
    }

    /// Sets/clears `GDS` and returns its resulting value (`setGds`).
    pub const fn set_gds(&mut self, value: bool) -> bool {
        self.set_flags(Self::GDS, value)
    }

    /// Sets/clears `Delete` and returns its resulting value (`setDelete`).
    pub const fn set_delete(&mut self, value: bool) -> bool {
        self.set_flags(Self::DELETE, value)
    }

    /// Sets/clears `Physical` and returns its resulting value (`setPhysical`).
    pub const fn set_physical(&mut self, value: bool) -> bool {
        self.set_flags(Self::PHYSICAL, value)
    }

    /// Sets/clears `Logical` and returns its resulting value (`setLogical`).
    pub const fn set_logical(&mut self, value: bool) -> bool {
        self.set_flags(Self::LOGICAL, value)
    }

    /// Sets/clears `InMemory` and returns its resulting value (`setInMemory`).
    pub const fn set_in_memory(&mut self, value: bool) -> bool {
        self.set_flags(Self::IN_MEMORY, value)
    }

    /// Returns the stored cell association without resolving its ID (`getCell`).
    #[must_use]
    pub const fn get_cell(&self) -> Option<CellId> {
        self.cell
    }

    /// Returns the stored library association without resolving its ID (`getLibrary`).
    #[must_use]
    pub const fn get_library(&self) -> Option<LibraryId> {
        self.library
    }

    /// Returns the hierarchy exploration depth (`getDepth`).
    #[must_use]
    pub const fn get_depth(&self) -> u32 {
        self.depth
    }

    /// Associates a cell and returns the newly stored ID (`setCell`).
    ///
    /// A non-null cell also replaces the library with that cell's library. Passing `None`
    /// clears only the cell, preserving the library. Neither flags nor depth are changed.
    /// Unlike the active Python wrapper, this preserves C++'s null argument and returned cell.
    ///
    /// # Limitations
    ///
    /// C++ also sets the cell's Pad/Feed attributes to true when the corresponding state bits
    /// are set. That propagation is omitted until the database exposes those attributes. No
    /// CatalogProperty is attached or detached by this operation.
    ///
    /// # Errors
    ///
    /// For `Some(cell)`, returns the database lookup error if the ID is invalid, foreign, stale,
    /// or the database is destroyed. The state remains unchanged on error. `None` does not
    /// access the database.
    pub fn set_cell(
        &mut self,
        database: &DataBase,
        cell: Option<CellId>,
    ) -> Result<Option<CellId>, DatabaseError> {
        if let Some(cell) = cell {
            let library = database.get_cell_library(cell)?;
            self.library = Some(library);
        }
        self.cell = cell;
        Ok(self.cell)
    }

    /// Stores and returns the supplied library ID (`setLibrary`), including `None`.
    ///
    /// Like the C++ pointer assignment, this does not validate the library or change the cell.
    pub const fn set_library(&mut self, library: Option<LibraryId>) -> Option<LibraryId> {
        self.library = library;
        self.library
    }

    /// Stores the depth without validation (`setDepth`), including zero and `u32::MAX`.
    pub const fn set_depth(&mut self, depth: u32) {
        self.depth = depth;
    }

    /// Merges flags and depth, filling only missing associations (`merge`).
    ///
    /// Flags are ORed and depth becomes the maximum. Cell and library IDs are copied
    /// independently when absent, without resolving them or invoking `set_cell`; an existing
    /// library need not match a newly copied cell's library. `other` is not modified.
    pub fn merge(&mut self, other: &Self) {
        if self.cell.is_none() {
            self.cell = other.cell;
        }
        if self.library.is_none() {
            self.library = other.library;
        }
        self.flags |= other.flags;
        self.depth = self.depth.max(other.depth);
    }
}

/// The `_getString()` / bound Python `str(state)` flag summary: `CFPGDm`, with `-` for unset bits.
impl fmt::Display for State {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (enabled, label) in [
            (self.is_terminal_netlist(), "C"),
            (self.is_feed(), "F"),
            (self.is_pad(), "P"),
            (self.is_gds(), "G"),
            (self.is_delete(), "D"),
            (self.is_in_memory(), "m"),
        ] {
            formatter.write_str(if enabled { label } else { "-" })?;
        }
        Ok(())
    }
}
