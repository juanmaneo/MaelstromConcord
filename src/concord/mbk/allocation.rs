use std::collections::TryReserveError;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Cumulative number of bytes requested through [`mbkalloc`] and [`mbkrealloc`].
///
/// Alliance updates this process-global statistic for every allocation request and never
/// subtracts bytes in `mbkfree`. Relaxed ordering is sufficient because the counter does not
/// synchronize access to allocated memory.
pub static MBKALLOC_STAT: AtomicUsize = AtomicUsize::new(0);

/// Returns the cumulative byte count maintained by Alliance's allocation wrappers.
#[must_use]
pub fn mbkalloc_stat() -> usize {
    MBKALLOC_STAT.load(Ordering::Relaxed)
}

/// An owned, uninitialized byte block corresponding to an Alliance MBK allocation.
///
/// Its contents are deliberately represented as [`MaybeUninit`] bytes, like the memory
/// returned by C `malloc`. Drop releases the allocation; no explicit free is required.
#[derive(Debug)]
pub struct MbkAllocation {
    bytes: Vec<MaybeUninit<u8>>,
}

impl MbkAllocation {
    /// Returns the requested allocation length, excluding any allocator capacity overhead.
    #[must_use]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns whether this allocation has length zero.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Returns a pointer to the start of the allocation.
    #[must_use]
    pub fn as_ptr(&self) -> *const MaybeUninit<u8> {
        self.bytes.as_ptr()
    }

    /// Returns a mutable pointer to the start of the allocation.
    #[must_use]
    pub fn as_mut_ptr(&mut self) -> *mut MaybeUninit<u8> {
        self.bytes.as_mut_ptr()
    }

    /// Returns the allocation as a mutable slice of uninitialized bytes.
    pub fn as_mut_slice(&mut self) -> &mut [MaybeUninit<u8>] {
        &mut self.bytes
    }

    /// Resizes this allocation, preserving its existing prefix.
    ///
    /// Newly added bytes remain uninitialized. On failure, the original allocation and its
    /// contents remain intact, but the requested byte count is still recorded, matching the
    /// Oracle's update-before-`realloc` ordering.
    pub fn resize(&mut self, nbytes: usize) -> Result<(), TryReserveError> {
        MBKALLOC_STAT.fetch_add(nbytes, Ordering::Relaxed);
        if nbytes > self.bytes.len() {
            self.bytes.try_reserve_exact(nbytes - self.bytes.len())?;
            self.bytes.resize_with(nbytes, MaybeUninit::uninit);
        } else {
            self.bytes.truncate(nbytes);
        }
        Ok(())
    }
}

/// Allocates an uninitialized byte block, recording the requested size.
///
/// Unlike Alliance's C wrapper, allocation failure is returned as [`TryReserveError`] instead
/// of terminating the process. A zero-byte request is represented by an empty Rust allocation.
pub fn mbkalloc(nbytes: usize) -> Result<MbkAllocation, TryReserveError> {
    MBKALLOC_STAT.fetch_add(nbytes, Ordering::Relaxed);
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(nbytes)?;
    bytes.resize_with(nbytes, MaybeUninit::uninit);
    Ok(MbkAllocation { bytes })
}

/// Resizes an existing allocation and returns an error without losing it if growth fails.
///
/// This records the full requested size, not the size delta, matching Oracle
/// `mbkrealloc` behavior.
pub fn mbkrealloc(allocation: &mut MbkAllocation, nbytes: usize) -> Result<(), TryReserveError> {
    allocation.resize(nbytes)
}

/// Releases an allocation. Passing `None` models C `free(NULL)`.
pub fn mbkfree(allocation: Option<MbkAllocation>) {
    drop(allocation);
}

#[cfg(test)]
mod tests {
    use super::{MBKALLOC_STAT, MbkAllocation, mbkalloc, mbkalloc_stat, mbkfree, mbkrealloc};

    use std::sync::atomic::Ordering;

    #[test]
    fn allocation_tracks_requested_size_and_owns_uninitialized_bytes() {
        let before = mbkalloc_stat();
        let mut allocation = mbkalloc(4).unwrap();
        assert_eq!(allocation.len(), 4);
        assert!(!allocation.is_empty());
        assert_eq!(allocation.as_mut_slice().len(), 4);
        assert!(mbkalloc_stat() >= before + 4);
        mbkfree(Some(allocation));
        assert!(mbkalloc_stat() >= before + 4);
    }

    #[test]
    fn reallocation_preserves_prefix_and_counts_full_requested_size() {
        let before = mbkalloc_stat();
        let mut allocation = mbkalloc(3).unwrap();
        allocation.as_mut_slice()[0].write(0x12);
        allocation.as_mut_slice()[1].write(0x34);

        mbkrealloc(&mut allocation, 7).unwrap();
        assert_eq!(allocation.len(), 7);
        assert_eq!(unsafe { allocation.as_ptr().cast::<u8>().read() }, 0x12);
        assert_eq!(
            unsafe { allocation.as_ptr().cast::<u8>().add(1).read() },
            0x34
        );

        mbkrealloc(&mut allocation, 1).unwrap();
        assert_eq!(allocation.len(), 1);
        assert_eq!(unsafe { allocation.as_ptr().cast::<u8>().read() }, 0x12);
        assert!(mbkalloc_stat() > before + 3 + 7);
    }

    #[test]
    fn zero_sized_allocation_and_null_free_are_supported() {
        let allocation = mbkalloc(0).unwrap();
        assert!(allocation.is_empty());
        mbkfree(None);
        mbkfree(Some(allocation));
    }

    #[test]
    fn owned_block_is_send_and_sync_by_its_uninitialized_byte_storage() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<MbkAllocation>();
        assert_eq!(MBKALLOC_STAT.load(Ordering::Relaxed), mbkalloc_stat());
    }
}
