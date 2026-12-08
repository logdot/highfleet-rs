//! Process-wide allocator configuration for HighFleet-native containers.
//!
//! Native containers such as [`CVec`](crate::general::CVec),
//! [`EscadraString`](crate::general::EscadraString), and
//! [`TllContainer`](crate::general::TllContainer) allocate and free their backing storage through
//! this module.
//! When left unconfigured, the first allocation locks in `libc::malloc` and `libc::free` so
//! host-side tests and tools work without setup.
//! Mods running inside the game process can call [`init`] once at startup, before any container
//! allocates, to route native storage through the game's own CRT heap.
//!
//! [`alloc`] and [`free`] lay blocks out like MSVC's `std::allocator`, which the game's vectors
//! and strings use: blocks of `0x1000` bytes or more are placed on a 32-byte boundary with the
//! backend pointer stored just before them. The game reads that pointer back when it frees or
//! grows such a block, so the same size must be passed to [`free`] as was passed to [`alloc`].

use std::{ffi::c_void, fmt, mem::size_of, ptr, sync::OnceLock};

/// Allocation function matching C `malloc` or C++ `operator new` (`size -> ptr`).
pub type AllocFn = unsafe extern "C" fn(usize) -> *mut c_void;

/// Deallocation function matching C `free` or C++ `operator delete` (`ptr -> ()`).
pub type FreeFn = unsafe extern "C" fn(*mut c_void);

/// Allocation and deallocation pair used by HighFleet-native containers.
#[derive(Clone, Copy, Debug)]
pub struct Allocator {
    /// Allocates at least `size` bytes, or returns null on failure.
    pub alloc: AllocFn,
    /// Frees a pointer previously returned by `alloc`, or does nothing when null.
    pub free: FreeFn,
}

/// Error returned by [`init`] when the allocator has already been initialized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlreadyInitializedError;

impl fmt::Display for AlreadyInitializedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("highfleet allocator was already initialized")
    }
}

impl std::error::Error for AlreadyInitializedError {}

// MSVC `std::allocator` places blocks of at least this many bytes at a 32-byte boundary and stores
// the backend pointer just before them. The game frees such blocks by reading that pointer back,
// so storage the game may free or grow must follow the same layout.
const BIG_ALLOCATION_THRESHOLD: usize = 0x1000;
const BIG_ALLOCATION_ALIGNMENT: usize = 32;
const NON_USER_SIZE: usize = size_of::<usize>() + BIG_ALLOCATION_ALIGNMENT - 1;

impl Allocator {
    unsafe fn allocate(&self, size: usize) -> *mut c_void {
        if size < BIG_ALLOCATION_THRESHOLD {
            return (self.alloc)(size);
        }
        let Some(block_size) = size.checked_add(NON_USER_SIZE) else {
            return ptr::null_mut();
        };
        let block = (self.alloc)(block_size);
        if block.is_null() {
            return block;
        }
        let user = block
            .cast::<u8>()
            .add(NON_USER_SIZE)
            .map_addr(|address| address & !(BIG_ALLOCATION_ALIGNMENT - 1));
        user.cast::<*mut c_void>().sub(1).write(block);
        user.cast()
    }

    unsafe fn deallocate(&self, user: *mut c_void, size: usize) {
        if user.is_null() || size < BIG_ALLOCATION_THRESHOLD {
            return (self.free)(user);
        }
        let block = user.cast::<*mut c_void>().sub(1).read();
        let back_shift = (user as usize).wrapping_sub(block as usize);
        // The game aborts on the same check; a failure means the size or pointer is not a big block.
        assert!(
            (size_of::<usize>()..=NON_USER_SIZE).contains(&back_shift),
            "deallocated pointer is not a {size}-byte native block"
        );
        (self.free)(block)
    }
}

static ALLOCATOR: OnceLock<Allocator> = OnceLock::new();

fn default_allocator() -> Allocator {
    Allocator {
        alloc: libc::malloc,
        free: libc::free,
    }
}

/// Configures the process-wide allocator used by HighFleet-native containers.
///
/// Must be called before any native container allocates.
/// Returns [`Err(AlreadyInitializedError)`] if [`init`] was already called or if a container
/// already locked in the default `libc` allocator.
///
/// # Safety
///
/// `allocator.alloc` must return a pointer aligned to at least the platform's `malloc` alignment
/// (16 bytes on 64-bit Windows) with at least `size` writable bytes, or null on failure.
/// `allocator.free` must accept any pointer returned by `allocator.alloc` (as well as null) and
/// release that allocation.
/// Both functions must remain valid for the lifetime of the process and be safe to call from any
/// thread that constructs, mutates, or drops native containers.
pub unsafe fn init(allocator: Allocator) -> Result<(), AlreadyInitializedError> {
    ALLOCATOR
        .set(allocator)
        .map_err(|_| AlreadyInitializedError)
}

fn current() -> &'static Allocator {
    ALLOCATOR.get_or_init(default_allocator)
}

/// Allocates `size` bytes in the game's native block layout, locking in `libc` if unconfigured.
///
/// Returns null on failure.
///
/// # Safety
///
/// The configured `alloc` function must be safe to call in the current process state.
/// The returned memory is uninitialized and must be released with [`free`] and the same `size`
/// when non-null.
pub unsafe fn alloc(size: usize) -> *mut c_void {
    current().allocate(size)
}

/// Frees a `size`-byte block from [`alloc`] or from the game's own allocator (or does nothing when null).
///
/// # Safety
///
/// `ptr` must be null or a live block of exactly `size` bytes obtained from [`alloc`] or from
/// the game's `std::allocator` on the same heap as the configured allocator, and must not be
/// accessed or freed again afterwards.
///
/// # Panics
///
/// Panics if a block of `0x1000` bytes or more does not carry the native layout, as the game
/// would abort on the same check.
pub unsafe fn free(ptr: *mut c_void, size: usize) {
    current().deallocate(ptr, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static LAST_ALLOCATION: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
        static LAST_FREE: Cell<usize> = const { Cell::new(0) };
    }

    // Only releases the block the backend last handed out; any other pointer is recorded and leaked,
    // so a wrong pointer fails the assertion instead of corrupting the test process's heap.
    unsafe extern "C" fn recording_free(block: *mut c_void) {
        LAST_FREE.set(block as usize);
        if block as usize == LAST_ALLOCATION.get().0 {
            libc::free(block);
        }
    }

    unsafe extern "C" fn recording_alloc(size: usize) -> *mut c_void {
        let block = libc::malloc(size);
        LAST_ALLOCATION.set((block as usize, size));
        block
    }

    fn recording_allocator() -> Allocator {
        Allocator {
            alloc: recording_alloc,
            free: recording_free,
        }
    }

    #[test]
    fn small_blocks_are_returned_as_allocated_by_the_backend() {
        let allocator = recording_allocator();
        unsafe {
            let user = allocator.allocate(0xfff);

            assert_eq!(LAST_ALLOCATION.get(), (user as usize, 0xfff));

            libc::free(user);
        }
    }

    #[test]
    fn deallocating_a_large_block_frees_the_backend_block() {
        let allocator = recording_allocator();
        unsafe {
            let user = allocator.allocate(0x1000);
            let (block, _) = LAST_ALLOCATION.get();

            allocator.deallocate(user, 0x1000);

            assert_eq!(LAST_FREE.get(), block);
        }
    }

    #[test]
    #[should_panic(expected = "is not a 4096-byte native block")]
    fn deallocating_a_large_block_rejects_a_pointer_without_its_backend_block() {
        let allocator = recording_allocator();
        let mut words = [0usize; 4];
        let user = words.as_mut_ptr().wrapping_add(2);
        // The stored pointer equals the user pointer, a back-shift of zero.
        unsafe {
            user.sub(1).write(user as usize);
            allocator.deallocate(user.cast(), 0x1000);
        }
    }

    #[test]
    fn large_blocks_return_an_aligned_pointer_preceded_by_the_backend_block() {
        let allocator = recording_allocator();
        unsafe {
            let user = allocator.allocate(0x1000) as usize;
            let (block, block_size) = LAST_ALLOCATION.get();

            assert_eq!(block_size, 0x1000 + 0x27);
            assert_eq!(user % 32, 0);
            assert!((block + 8..=block + 0x27).contains(&user));
            assert_eq!(*(user as *const usize).sub(1), block);

            libc::free(block as *mut c_void);
        }
    }

    #[test]
    fn default_allocator_allocates_and_blocks_late_init() {
        unsafe {
            let ptr = alloc(16);
            assert!(!ptr.is_null());
            free(ptr, 16);

            assert_eq!(init(default_allocator()), Err(AlreadyInitializedError));
        }
    }
}
