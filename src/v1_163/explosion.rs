//! Native strategic map explosion for Steam 1.163.

use super::Mark;

/// `Explosion` live view with the observed allocation size of `0x268`.
///
/// `Explosion_Constructor` (`0x1400E3C70`) constructs the `Mark` base;
/// `Explosion_AddProperty` (`0x140100C30`) binds the serialized fields from
/// `m_life` at `0x248` through `isShipDamaged` at `0x261`.
///
/// Borrow live explosions through raw pointers.
/// Do not construct, move or drop a game-owned explosion through this view.
#[repr(C)]
pub struct Explosion {
    /// Non-virtual `Mark` base.
    pub base: Mark,
    /// Serialized as `m_life`; remaining life in seconds.
    pub life: f32,
    /// Serialized as `m_power`.
    pub power: f32,
    /// Serialized as `m_emmision`.
    pub emission: f32,
    /// Serialized as `m_radius`.
    pub radius: f32,
    /// Serialized as `m_explosive`; the explosion's explosive power.
    pub explosive: f32,
    /// Uninterpreted bytes at `0x25C..0x260`.
    pub unknown_025ch: [u8; 4],
    /// Serialized as `isNuclear`; raw flag byte.
    pub is_nuclear: u8,
    /// Serialized as `isShipDamaged`; raw flag byte.
    pub is_ship_damaged: u8,
    /// Uninterpreted bytes at `0x262..0x268`.
    pub unknown_0262h: [u8; 6],
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Explosion>() == 0x268);
    assert!(align_of::<Explosion>() == 8);
    assert!(offset_of!(Explosion, base) == 0x00);
    assert!(offset_of!(Explosion, life) == 0x248);
    assert!(offset_of!(Explosion, power) == 0x24C);
    assert!(offset_of!(Explosion, emission) == 0x250);
    assert!(offset_of!(Explosion, radius) == 0x254);
    assert!(offset_of!(Explosion, explosive) == 0x258);
    assert!(offset_of!(Explosion, unknown_025ch) == 0x25C);
    assert!(offset_of!(Explosion, is_nuclear) == 0x260);
    assert!(offset_of!(Explosion, is_ship_damaged) == 0x261);
    assert!(offset_of!(Explosion, unknown_0262h) == 0x262);
};
