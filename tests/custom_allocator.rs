use std::{
    ffi::c_void,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex, Once,
    },
};

use highfleet::{
    allocator::{self, Allocator, AlreadyInitializedError},
    general::CVec,
};

static INIT: Once = Once::new();
static TEST_LOCK: Mutex<()> = Mutex::new(());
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

fn ensure_custom_allocator() {
    INIT.call_once(|| {
        let custom = Allocator {
            alloc: counting_alloc,
            free: counting_free,
        };
        unsafe {
            assert_eq!(allocator::init(custom), Ok(()));
            assert_eq!(allocator::init(custom), Err(AlreadyInitializedError));
        }
    });
}

#[test]
fn custom_allocator_can_be_initialized_once() {
    let _guard = TEST_LOCK.lock().unwrap();
    ensure_custom_allocator();
}

#[test]
fn cvec_uses_custom_allocator_for_growth_and_drop() {
    let _guard = TEST_LOCK.lock().unwrap();
    ensure_custom_allocator();

    let allocs_before = ALLOC_COUNT.load(Ordering::Relaxed);
    let frees_before = FREE_COUNT.load(Ordering::Relaxed);

    {
        let mut vec = CVec::empty();
        for value in 0..10_u32 {
            vec.insert(value);
        }
        assert_eq!(vec.as_slice(), &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    let allocs = ALLOC_COUNT.load(Ordering::Relaxed) - allocs_before;
    let frees = FREE_COUNT.load(Ordering::Relaxed) - frees_before;
    assert!(
        allocs > 1,
        "expected multiple allocations during growth, got {allocs}"
    );
    assert_eq!(allocs, frees, "every CVec allocation must be freed");
}
