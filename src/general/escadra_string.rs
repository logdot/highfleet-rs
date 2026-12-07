//! Defines a variable length string frequently used within Highfleet called an EscadraString.

use crate::allocator;
use serde::{Deserialize, Serialize};
use std::{
    alloc::{handle_alloc_error, Layout},
    fmt, ptr,
};

/// An union that stores either a raw 16 char string or a pointer to a raw char string.
#[repr(C)]
#[derive(Clone, Copy)]
union CharPointer {
    /// A raw 16 char string.
    /// Must be null terminated.
    chars: [u8; 16],
    /// A pointer to a raw char string.
    /// Must be null terminated.
    pointer: *mut u8,
}

/// An escadra string is a variable length string.
/// If the max-length of the escadra string (without the null terminator) exceeds 15 the string is stored as a pointer to memory.
/// Otherwise, the string is stored within the struct itself.
///
/// The string should always be null terminated.
/// The `max_length` is 15 by default.
///
/// Rust-constructed values own their heap storage and allocate/release it through [`crate::allocator`].
/// Borrow game-owned strings through pointers/references; do not use `ptr::read` to create a second owner or drop a borrowed native value.
/// Mutation and destruction require storage compatible with [`crate::allocator`].
#[repr(C)]
#[derive(Deserialize, Serialize)]
#[serde(from = "String")]
#[serde(into = "String")]
pub struct EscadraString {
    /// The \[u8;16\] char or the pointer to the char, depending on if max_length is either 15 or more.
    string: CharPointer,
    /// The length of the currently stored string
    length: u64,
    /// The maximum length of the string.
    /// By default it's 15 (15 for the chars + 1 for the null pointer completely filling up the default 16 char buffer).
    max_length: u64,
}

impl fmt::Debug for EscadraString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let string = self.get_string();

        f.debug_struct("EscadraString")
            .field("string", &string)
            .field("length", &self.length)
            .field("max_length", &self.max_length)
            .finish()
    }
}

impl EscadraString {
    /// Creates an empty Escadra string.
    pub fn new() -> Self {
        Self {
            string: CharPointer { chars: [b'\0'; 16] },
            length: 0,
            max_length: 15,
        }
    }

    /// Writes the given string into the `EscadraString`.
    pub fn set_string(&mut self, string: &str) {
        let on_heap = self.max_length > 15;
        if on_heap && string.len() <= self.max_length as usize {
            unsafe {
                ptr::copy_nonoverlapping(string.as_ptr(), self.string.pointer, string.len());
                *self.string.pointer.add(string.len()) = b'\0';
            }
        } else if on_heap || string.len() > 15 {
            unsafe {
                let mut size: usize = (self.max_length + 1).try_into().unwrap();
                while size <= string.len() {
                    size = size
                        .checked_mul(2)
                        .expect("EscadraString capacity overflow");
                }

                let layout = Layout::array::<u8>(size).expect("EscadraString capacity overflow");
                let new_pointer = allocator::alloc(layout.size()) as *mut u8;
                if new_pointer.is_null() {
                    handle_alloc_error(layout);
                }

                ptr::copy_nonoverlapping(string.as_ptr(), new_pointer, string.len());
                *new_pointer.add(string.len()) = b'\0';

                if on_heap {
                    self.free_heap_buffer();
                }

                self.string.pointer = new_pointer;
                self.max_length = (size - 1) as u64;
            }
        } else {
            let mut buffer = [0u8; 16];
            buffer[..string.len()].copy_from_slice(string.as_bytes());
            self.string.chars = buffer;
        }

        self.length = string.len() as _;
    }

    /// Returns the string inside of the `EscadraString`.
    pub fn get_string(&self) -> &str {
        if self.max_length > 15 {
            unsafe {
                let buf: &[u8] = core::slice::from_raw_parts(self.string.pointer, self.length as _);
                return std::str::from_utf8(buf).unwrap();
            }
        }

        unsafe { std::str::from_utf8(&self.string.chars[0..self.length as _]).unwrap() }
    }

    /// Frees the heap buffer, which holds `max_length` characters plus the terminator.
    ///
    /// # Safety
    ///
    /// The string must currently be on the heap, and the buffer must not be used afterwards.
    unsafe fn free_heap_buffer(&mut self) {
        allocator::free(
            self.string.pointer.cast(),
            (self.max_length + 1).try_into().unwrap(),
        );
    }
}

impl From<String> for EscadraString {
    fn from(value: String) -> Self {
        let mut es = EscadraString::new();
        es.set_string(&value);
        es
    }
}

impl From<EscadraString> for String {
    fn from(val: EscadraString) -> Self {
        val.get_string().to_string()
    }
}

impl From<&str> for EscadraString {
    fn from(value: &str) -> Self {
        let mut es = EscadraString::new();
        es.set_string(value);
        es
    }
}

impl PartialEq for EscadraString {
    fn eq(&self, other: &Self) -> bool {
        self.get_string() == other.get_string()
    }
}

impl Eq for EscadraString {}

impl std::cmp::PartialOrd for EscadraString {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Ord for EscadraString {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.get_string().cmp(other.get_string())
    }
}

impl std::hash::Hash for EscadraString {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.get_string().hash(state);
    }
}

impl Clone for EscadraString {
    fn clone(&self) -> Self {
        let string = self.get_string().to_string();
        let mut es = EscadraString::new();
        es.set_string(&string);
        es
    }
}

impl Default for EscadraString {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for EscadraString {
    fn drop(&mut self) {
        if self.max_length > 15 {
            unsafe {
                self.free_heap_buffer();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_layout_and_owned_storage() {
        use core::mem::{align_of, needs_drop, offset_of, size_of};
        assert_eq!(size_of::<CharPointer>(), 0x10);
        assert_eq!(align_of::<CharPointer>(), 8);
        assert_eq!(size_of::<EscadraString>(), 0x20);
        assert_eq!(align_of::<EscadraString>(), 8);
        assert_eq!(offset_of!(EscadraString, string), 0);
        assert_eq!(offset_of!(EscadraString, length), 0x10);
        assert_eq!(offset_of!(EscadraString, max_length), 0x18);
        assert!(needs_drop::<EscadraString>());
    }

    #[test]
    fn set_string_then_read_below_16_chars() {
        let mut es = EscadraString::new();

        let string = "Banana".to_string();

        es.set_string(&string);

        let result = es.get_string();

        assert_eq!(string, result);
    }

    #[test]
    fn set_string_below_16_chars_twice() {
        let mut es = EscadraString::new();

        let string = "Banana".to_string();

        es.set_string(&string);
        let result = es.get_string();
        assert_eq!(string, result);

        es.set_string(&string);
        let result = es.get_string();
        assert_eq!(string, result);
    }

    #[test]
    fn set_string_then_read_above_16_chars() {
        let mut es = EscadraString::new();

        let string = "Banana Banana Banana Banana".to_string();

        es.set_string(&string);

        let result = es.get_string();

        assert_eq!(string, result);
    }

    #[test]
    fn set_string_above_16_chars_twice() {
        let mut es = EscadraString::new();

        let string = "Banana Banana Banana Banana".to_string();
        es.set_string(&string);
        let result = es.get_string();
        assert_eq!(string, result);

        es.set_string(&string);
        let result = es.get_string();
        assert_eq!(string, result);
    }

    #[test]
    fn set_large_then_set_small_then_read() {
        let mut es = EscadraString::new();

        let long_string = "Banana Banana Banana Banana".to_string();
        let short_string = "Banana".to_string();

        es.set_string(&long_string);
        es.set_string(&short_string);

        let result = es.get_string();

        assert_eq!(short_string, result);
    }

    #[test]
    fn set_16_len_string_then_read() {
        let mut es = EscadraString::new();

        let string = "BananBananBanana".to_string();

        es.set_string(&string);

        let result = es.get_string();

        assert_eq!(string, result);
    }

    #[test]
    fn set_15_len_string_then_read() {
        let mut es = EscadraString::new();

        let string = "BananBananBanan".to_string();

        es.set_string(&string);

        let result = es.get_string();

        assert_eq!(string, result);
    }

    #[test]
    fn pointer_is_null_terminated() {
        let mut es = EscadraString::new();

        let string = "Banana Banana Banana".to_string();
        es.set_string(&string);
        unsafe {
            assert!(*es.string.pointer.add(string.len()) == b'\0');
        }

        let string = "Banana".to_string();
        es.set_string(&string);
        unsafe {
            assert!(*es.string.pointer.add(string.len()) == b'\0');
        }
    }

    #[test]
    fn char_array_is_null_terminated() {
        let mut es = EscadraString::new();

        let string = "Banana".to_string();
        es.set_string(&string);
        unsafe {
            assert!(es.string.chars[string.len()] == b'\0');
        }

        let string = "Ban".to_string();
        es.set_string(&string);
        unsafe {
            assert!(es.string.chars[string.len()] == b'\0');
        }
    }
}
