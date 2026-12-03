//! Native campaign and shop item record for Steam 1.163.

use crate::general::ISerializable;

/// Native `Item` record with the observed allocation size of `0x50`.
///
/// The constructor at `0x140293BB0` allocates `0x50` bytes, constructs the
/// `ISerializable` base, writes the class name `Item`, and calls
/// `Item_RegisterIndexCountProperties` (`0x14023F880`).
/// `ItemList_ConsumeCount` (`0x140293A30`) reads the record identifier at `0x48`
/// and the stored quantity at `0x4C`.
///
/// Campaign, location and profile item lists own their records.
/// Borrow a live record through its list; do not construct, move or drop a
/// game-owned record through this view.
#[repr(C)]
pub struct Item {
    /// Non-virtual `ISerializable` base.
    pub base: ISerializable,
    /// Serialized as `m_index`; index into the native item/ammo definition table.
    pub index: i32,
    /// Serialized as `m_count`; quantity stored in the owning list.
    pub count: i32,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Item>() == 0x50);
    assert!(align_of::<Item>() == 8);
    assert!(offset_of!(Item, base) == 0);
    assert!(offset_of!(Item, index) == 0x48);
    assert!(offset_of!(Item, count) == 0x4C);
};
