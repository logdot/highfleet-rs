use std::{
    ffi::c_void,
    sync::atomic::{AtomicUsize, Ordering},
};

use highfleet::allocator::{self, Allocator, AlreadyInitializedError};

static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);
static FREE_COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe extern "C" fn counting_alloc(size: usize) -> *mut c_void {
    ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
    libc::malloc(size)
}

unsafe extern "C" fn counting_free(ptr: *mut c_void) {
    if !ptr.is_null() {
        FREE_COUNT.fetch_add(1, Ordering::Relaxed);
    }
    libc::free(ptr);
}

#[test]
fn custom_allocator_can_be_initialized_once() {
    let custom = Allocator {
        alloc: counting_alloc,
        free: counting_free,
    };

    unsafe {
        assert_eq!(allocator::init(custom), Ok(()));
        assert_eq!(allocator::init(custom), Err(AlreadyInitializedError));
    }
}
