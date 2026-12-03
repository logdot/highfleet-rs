//! Native bucket-chain hash map for Steam 1.163.

use crate::general::EscadraString;

/// Native hash map header with the observed allocation size of `0x40`.
///
/// `Profile` registers its `m_trigger`, `m_unlocks`, `m_strigger` and `m_events`
/// properties at the four `0x40`-byte slots starting at `0x3F0`.
/// The map stores a doubly linked cell list at `0x08`, a bucket array at `0x18`,
/// and the power-of-two bucket count at `0x38`; `mask` is always `bucket_count - 1`.
/// An untouched map has no bucket array and a zero bucket count.
///
/// This is a borrowed live view only.
/// The cell list, bucket array, keys and values belong to the game.
/// Do not construct, move or drop a game-owned map through this view, and do not
/// free or retain the cell/bucket pointers after the native container changes.
#[repr(C)]
pub struct HashMap<K, V> {
    /// Serialized load factor as its native float representation.
    pub max_load_factor: f32,
    /// Uninterpreted bytes at `0x04..0x08`.
    pub unknown_004h: [u8; 4],
    /// First cell in the map's chained cell list; null when the map is empty.
    pub head: *mut HashMapCell<K, V>,
    /// Number of stored cells.
    pub size: u64,
    /// First bucket in the bucket array; null before the first insert.
    pub buckets: *mut HashMapBucket<K, V>,
    /// End of the initialized bucket range.
    pub buckets_end: *mut HashMapBucket<K, V>,
    /// End of the bucket array allocation.
    pub buckets_capacity: *mut HashMapBucket<K, V>,
    /// Bucket index mask, equal to `bucket_count - 1`.
    pub mask: u64,
    /// Number of bucket entries; zero before the first insert.
    pub bucket_count: u64,
}

/// One bucket entry in a [`HashMap`], holding the first and last cell of its chain.
#[repr(C)]
pub struct HashMapBucket<K, V> {
    /// First cell in this bucket's chain.
    pub first: *mut HashMapCell<K, V>,
    /// Last cell in this bucket's chain.
    pub last: *mut HashMapCell<K, V>,
}

/// One chained key/value cell in a [`HashMap`].
///
/// The key and value are stored inline in the game-owned cell.
/// Rust-constructed cells would own their key/value storage; a borrowed cell must
/// not be moved, copied or dropped through this view.
#[repr(C)]
pub struct HashMapCell<K, V> {
    /// Next cell in the insertion chain.
    pub next: *mut HashMapCell<K, V>,
    /// Previous cell in the insertion chain.
    pub previous: *mut HashMapCell<K, V>,
    /// Stored key.
    pub key: K,
    /// Stored value.
    pub value: V,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<HashMap<EscadraString, f32>>() == 0x40);
    assert!(align_of::<HashMap<EscadraString, f32>>() == 8);
    assert!(offset_of!(HashMap<EscadraString, f32>, max_load_factor) == 0x00);
    assert!(offset_of!(HashMap<EscadraString, f32>, unknown_004h) == 0x04);
    assert!(offset_of!(HashMap<EscadraString, f32>, head) == 0x08);
    assert!(offset_of!(HashMap<EscadraString, f32>, size) == 0x10);
    assert!(offset_of!(HashMap<EscadraString, f32>, buckets) == 0x18);
    assert!(offset_of!(HashMap<EscadraString, f32>, buckets_end) == 0x20);
    assert!(offset_of!(HashMap<EscadraString, f32>, buckets_capacity) == 0x28);
    assert!(offset_of!(HashMap<EscadraString, f32>, mask) == 0x30);
    assert!(offset_of!(HashMap<EscadraString, f32>, bucket_count) == 0x38);
    assert!(size_of::<HashMapBucket<EscadraString, f32>>() == 0x10);
    assert!(offset_of!(HashMapBucket<EscadraString, f32>, first) == 0x00);
    assert!(offset_of!(HashMapBucket<EscadraString, f32>, last) == 0x08);
    assert!(size_of::<HashMapCell<EscadraString, f32>>() == 0x38);
    assert!(offset_of!(HashMapCell<EscadraString, f32>, next) == 0x00);
    assert!(offset_of!(HashMapCell<EscadraString, f32>, previous) == 0x08);
    assert!(offset_of!(HashMapCell<EscadraString, f32>, key) == 0x10);
    assert!(offset_of!(HashMapCell<EscadraString, f32>, value) == 0x30);
    assert!(size_of::<HashMapCell<EscadraString, EscadraString>>() == 0x50);
};
