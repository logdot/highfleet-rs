use std::{
    collections::HashSet,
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
static UNKNOWN_FREE_COUNT: AtomicUsize = AtomicUsize::new(0);
static LIVE_BLOCKS: Mutex<Option<HashSet<usize>>> = Mutex::new(None);

fn is_live_block(ptr: *const u8) -> bool {
    LIVE_BLOCKS
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|live| live.contains(&(ptr as usize)))
}

unsafe extern "C" fn counting_alloc(size: usize) -> *mut c_void {
    ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
    let block = libc::malloc(size);
    LIVE_BLOCKS
        .lock()
        .unwrap()
        .get_or_insert_with(HashSet::new)
        .insert(block as usize);
    block
}

// Pointers this backend never handed out are counted and leaked rather than passed to `free`,
// so a container that frees the wrong pointer fails an assertion instead of corrupting the heap.
unsafe extern "C" fn counting_free(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    FREE_COUNT.fetch_add(1, Ordering::Relaxed);
    let known = LIVE_BLOCKS
        .lock()
        .unwrap()
        .get_or_insert_with(HashSet::new)
        .remove(&(ptr as usize));
    if known {
        libc::free(ptr);
    } else {
        UNKNOWN_FREE_COUNT.fetch_add(1, Ordering::Relaxed);
    }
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
fn cvec_large_storage_follows_the_native_block_layout() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();

    let mut vec = CVec::<u64>::empty();
    vec.reserve(0x1000 / size_of::<u64>());

    let storage = vec.as_ptr().cast::<u8>();
    assert_eq!(storage as usize % 32, 0);
    assert!(!is_live_block(storage));
}

#[test]
fn dropping_a_large_cvec_frees_its_backend_block() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();
    let unknown_before = UNKNOWN_FREE_COUNT.load(Ordering::Relaxed);

    {
        let mut vec = CVec::<u64>::empty();
        for value in 0..(0x2000 / size_of::<u64>() as u64) {
            vec.insert(value);
        }
    }

    assert_eq!(UNKNOWN_FREE_COUNT.load(Ordering::Relaxed), unknown_before);
}

#[test]
fn escadra_string_large_storage_follows_the_native_block_layout() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();

    let string = EscadraString::from("x".repeat(0x1000).as_str());

    let storage = string.get_string().as_ptr();
    assert_eq!(storage as usize % 32, 0);
    assert!(!is_live_block(storage));
}

#[test]
fn dropping_a_large_escadra_string_frees_its_backend_block() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ensure_custom_allocator();
    let unknown_before = UNKNOWN_FREE_COUNT.load(Ordering::Relaxed);

    {
        let mut string = EscadraString::from("x".repeat(0x1000).as_str());
        string.set_string(&"y".repeat(0x2000));
    }

    assert_eq!(UNKNOWN_FREE_COUNT.load(Ordering::Relaxed), unknown_before);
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
