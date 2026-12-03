//! Native strategic map missile for Steam 1.163.

use super::Launched;

/// `Missile` live view with the observed allocation size of `0x308`.
///
/// `Missile_Constructor` (`0x1400E47E0`) constructs the `Launched` base and
/// overwrites the vtable; the default initializer at `0x1400E48A0` clears the
/// launch position and waypoint, names the class `Missile`, and zeroes the
/// explosive charge. `Missile_RegisterProperties` (`0x140104690`) binds
/// `m_explosive`, `m_launch_pos` and `m_waypoint`.
///
/// Borrow live missiles through raw pointers.
/// Do not construct, move or drop a game-owned missile through this view.
#[repr(C)]
pub struct Missile {
    /// Non-virtual `Launched` base.
    pub base: Launched,
    /// Serialized as `m_explosive`; the strategic warhead's explosive power.
    pub explosive: f32,
    /// Serialized as `m_launch_pos.x`.
    pub launch_position_x: f32,
    /// Serialized as `m_launch_pos.y`.
    pub launch_position_y: f32,
    /// Serialized as `m_waypoint.x`.
    pub waypoint_x: f32,
    /// Serialized as `m_waypoint.y`.
    pub waypoint_y: f32,
    /// Uninterpreted bytes at `0x304..0x308`.
    pub unknown_0304h: [u8; 4],
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Missile>() == 0x308);
    assert!(align_of::<Missile>() == 8);
    assert!(offset_of!(Missile, base) == 0x00);
    assert!(offset_of!(Missile, explosive) == 0x2F0);
    assert!(offset_of!(Missile, launch_position_x) == 0x2F4);
    assert!(offset_of!(Missile, launch_position_y) == 0x2F8);
    assert!(offset_of!(Missile, waypoint_x) == 0x2FC);
    assert!(offset_of!(Missile, waypoint_y) == 0x300);
    assert!(offset_of!(Missile, unknown_0304h) == 0x304);
};
