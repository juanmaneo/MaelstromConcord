use maelstrom_concord::concord::mbk::allocation::{MbkAllocation, mbkalloc, mbkfree, mbkrealloc};

#[test]
fn allocation_owns_uninitialized_bytes() {
    let mut allocation = mbkalloc(4).expect("a 4-byte allocation should succeed");
    assert_eq!(allocation.len(), 4, "length should equal the request");
    assert!(!allocation.is_empty(), "a 4-byte block is not empty");
    assert_eq!(allocation.as_mut_slice().len(), 4, "slice spans the block");
    mbkfree(Some(allocation));
}

#[test]
fn pointers_address_the_start_of_the_block() {
    let mut allocation = mbkalloc(8).expect("an 8-byte allocation should succeed");
    let shared = allocation.as_ptr();
    assert_eq!(
        allocation.as_mut_ptr().cast_const(),
        shared,
        "mutable pointer should address the start of the allocation"
    );
    assert_eq!(
        allocation.as_mut_slice().as_ptr(),
        shared,
        "slice should address the start of the allocation"
    );
}

#[test]
fn reallocation_grows_and_shrinks() {
    let mut allocation = mbkalloc(3).expect("a 3-byte allocation should succeed");

    mbkrealloc(&mut allocation, 7).expect("growing to 7 bytes should succeed");
    assert_eq!(allocation.len(), 7, "growth should reach the request");

    mbkrealloc(&mut allocation, 1).expect("shrinking to 1 byte should succeed");
    assert_eq!(allocation.len(), 1, "shrink should reach the request");
}

#[test]
fn zero_sized_allocation_and_null_free_are_supported() {
    let allocation = mbkalloc(0).expect("a zero-byte allocation should succeed");
    assert!(allocation.is_empty(), "zero-byte block should be empty");
    mbkfree(None);
    mbkfree(Some(allocation));
}

#[test]
fn owned_block_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<MbkAllocation>();
}

#[test]
fn impossible_allocation_returns_an_error() {
    let result = mbkalloc(isize::MAX as usize + 1);
    assert!(result.is_err(), "an impossible allocation should fail");
}

#[test]
fn failed_reallocation_keeps_the_original_block() {
    let mut allocation = mbkalloc(2).expect("a 2-byte allocation should succeed");
    let original = allocation.as_ptr();
    let result = mbkrealloc(&mut allocation, isize::MAX as usize + 1);
    assert!(result.is_err(), "an impossible growth should fail");
    assert_eq!(allocation.len(), 2, "failed growth should preserve length");
    assert_eq!(
        allocation.as_ptr(),
        original,
        "failed growth should preserve the allocation"
    );
}
