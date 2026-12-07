/// Header files installed by the upstream Alliance `btr` package.
pub const UPSTREAM_HEADERS: &[&str] = &["btr.h"];

use std::ffi::c_long;
use std::fmt;

/// Errors returned when an Alliance BTR variable-order buffer cannot be allocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VariableOrderError {
    /// The requested buffer size cannot be reserved by the allocator.
    CapacityUnavailable,
}

impl fmt::Display for VariableOrderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityUnavailable => {
                formatter.write_str("BTR variable-order capacity is unavailable")
            }
        }
    }
}

impl std::error::Error for VariableOrderError {}

/// Owned equivalent of Alliance's `btrvarorder` array.
///
/// New entries are zero-initialized, and resizing preserves existing entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableOrder {
    values: Vec<c_long>,
}

impl VariableOrder {
    /// Allocates a zero-initialized variable-order array of `length` entries.
    ///
    /// # Errors
    ///
    /// Returns [`VariableOrderError::CapacityUnavailable`] if the requested capacity cannot be
    /// reserved.
    pub fn try_new(length: usize) -> Result<Self, VariableOrderError> {
        let mut values = Vec::new();
        values
            .try_reserve_exact(length)
            .map_err(|_| VariableOrderError::CapacityUnavailable)?;
        values.resize(length, 0);
        Ok(Self { values })
    }

    /// Returns the number of ordering entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns whether the ordering has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Borrows the ordering entries.
    #[must_use]
    pub fn as_slice(&self) -> &[c_long] {
        &self.values
    }

    /// Mutably borrows the ordering entries.
    pub fn as_mut_slice(&mut self) -> &mut [c_long] {
        &mut self.values
    }

    /// Resizes the ordering, preserving existing values and zero-initializing new entries.
    ///
    /// # Errors
    ///
    /// Returns [`VariableOrderError::CapacityUnavailable`] if a larger capacity cannot be
    /// reserved. On error, the ordering is unchanged.
    pub fn resize(&mut self, new_length: usize) -> Result<(), VariableOrderError> {
        if new_length > self.values.len() {
            self.values
                .try_reserve_exact(new_length - self.values.len())
                .map_err(|_| VariableOrderError::CapacityUnavailable)?;
        }
        self.values.resize(new_length, 0);
        Ok(())
    }
}
