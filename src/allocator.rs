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

use std::{ffi::c_void, fmt, sync::OnceLock};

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

/// Allocates `size` bytes using the configured allocator, locking in `libc` if unconfigured.
///
/// # Safety
///
/// The configured `alloc` function must be safe to call in the current process state.
/// The returned memory is uninitialized and must be released with [`free`] when non-null.
pub unsafe fn alloc(size: usize) -> *mut c_void {
    (current().alloc)(size)
}

/// Frees a pointer previously allocated by the configured allocator (or does nothing when null).
///
/// # Safety
///
/// `ptr` must be null or a live allocation obtained from the same heap as the configured
/// allocator, and must not be accessed or freed again afterwards.
pub unsafe fn free(ptr: *mut c_void) {
    (current().free)(ptr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_allocator_allocates_and_blocks_late_init() {
        unsafe {
            let ptr = alloc(16);
            assert!(!ptr.is_null());
            free(ptr);

            assert_eq!(init(default_allocator()), Err(AlreadyInitializedError));
        }
    }
}
