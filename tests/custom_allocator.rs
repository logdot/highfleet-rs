use std::{
    ffi::c_void,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex, Once,
    },
};

use highfleet::{
    allocator::{self, Allocator, AlreadyInitializedError},
    general::{CVec, EscadraString, TllContainer},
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
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();
}

#[test]
fn cvec_uses_custom_allocator_for_growth_and_drop() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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

#[test]
fn escadra_string_uses_custom_allocator_for_heap_storage() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();

    let allocs_before = ALLOC_COUNT.load(Ordering::Relaxed);
    let frees_before = FREE_COUNT.load(Ordering::Relaxed);

    {
        let mut string = EscadraString::from("short");
        assert_eq!(ALLOC_COUNT.load(Ordering::Relaxed) - allocs_before, 0);

        string.set_string("long enough to spill onto the heap");
        assert_eq!(ALLOC_COUNT.load(Ordering::Relaxed) - allocs_before, 1);

        // Overwriting with a shorter string reuses the existing heap buffer in place.
        string.set_string("fits in existing heap buffer");
        assert_eq!(ALLOC_COUNT.load(Ordering::Relaxed) - allocs_before, 1);
        assert_eq!(string.get_string(), "fits in existing heap buffer");

        string.set_string(
            "even longer string that exceeds the current 64-byte buffer and forces reallocation",
        );
        assert_eq!(
            string.get_string(),
            "even longer string that exceeds the current 64-byte buffer and forces reallocation"
        );
    }

    let allocs = ALLOC_COUNT.load(Ordering::Relaxed) - allocs_before;
    let frees = FREE_COUNT.load(Ordering::Relaxed) - frees_before;
    assert_eq!(allocs, 2, "expected two heap allocations for EscadraString");
    assert_eq!(
        allocs, frees,
        "every EscadraString allocation must be freed"
    );
}

#[test]
fn tll_container_uses_custom_allocator_for_nodes_and_sentinel() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();

    let allocs_before = ALLOC_COUNT.load(Ordering::Relaxed);
    let frees_before = FREE_COUNT.load(Ordering::Relaxed);

    {
        let mut tree = TllContainer::<i32, i32>::new();
        tree.insert(2, 20);
        tree.insert(1, 10);
        tree.insert(3, 30);
        assert_eq!(tree.len(), 3);
    }

    let allocs = ALLOC_COUNT.load(Ordering::Relaxed) - allocs_before;
    let frees = FREE_COUNT.load(Ordering::Relaxed) - frees_before;
    assert_eq!(allocs, 4, "expected 1 sentinel + 3 nodes allocated");
    assert_eq!(allocs, frees, "every TllContainer allocation must be freed");
}
