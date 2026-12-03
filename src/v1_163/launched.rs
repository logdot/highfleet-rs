//! Native launched-missile guidance base for Steam 1.163.

use super::Mark;
use crate::general::{EscadraString, Link};

/// `Launched` live view with the observed allocation size of `0x2F0`.
///
/// `Launched_Constructor` (`0x1400E4150`) constructs the `Mark` base and the
/// guidance state; `Launched_AddProperty` (`0x140101BD0`) binds the serialized
/// properties from `m_count` at `0x248` through `originalTarget.id` at `0x2D8`.
/// `Missile_Constructor` (`0x1400E47E0`) constructs this base at offset zero.
///
/// Borrow live missiles through raw pointers.
/// The links and string belong to the game.
/// Do not construct, move or drop a game-owned missile through this view.
#[repr(C)]
pub struct Launched {
    /// Non-virtual `Mark` base.
    pub base: Mark,
    /// Serialized as `m_count`; native signed count.
    pub count: i32,
    /// Serialized as `m_range`.
    pub range: f32,
    /// Serialized as `m_radar_range`.
    pub radar_range: f32,
    /// Serialized as `m_radar_cone`.
    pub radar_cone: f32,
    /// Serialized as `m_jammed`.
    pub jammed: f32,
    /// Serialized as `m_target_pos.x`.
    pub target_position_x: f32,
    /// Serialized as `m_target_pos.y`.
    pub target_position_y: f32,
    /// Uninterpreted bytes at `0x264..0x268`.
    pub unknown_0264h: [u8; 4],
    /// Serialized as `m_target.id`; game-owned native link.
    pub target: Link,
    /// Serialized as `m_aimer.id`; game-owned native link.
    pub aimer: Link,
    /// Serialized as `m_search_state`; raw selector.
    pub search_state: i32,
    /// Serialized as `m_homming_type`; raw homing selector.
    pub homing_type: i32,
    /// Serialized as `m_slow_target`; raw flag byte.
    pub slow_target: u8,
    /// Uninterpreted bytes at `0x2A1..0x2A4`.
    pub unknown_02a1h: [u8; 3],
    /// Serialized as `m_velocity_max`.
    pub velocity_max: f32,
    /// Serialized as `m_acceleration_time`.
    pub acceleration_time: f32,
    /// Serialized as `m_agility`.
    pub agility: f32,
    /// Serialized as `m_health`.
    pub health: f32,
    /// Uninterpreted bytes at `0x2B4..0x2B8`.
    pub unknown_02b4h: [u8; 4],
    /// Serialized as `m_oid`; native missile identifier.
    pub oid: EscadraString,
    /// Serialized as `originalTarget.id`; game-owned native link.
    pub original_target: Link,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Launched>() == 0x2F0);
    assert!(align_of::<Launched>() == 8);
    assert!(offset_of!(Launched, base) == 0x00);
    assert!(offset_of!(Launched, count) == 0x248);
    assert!(offset_of!(Launched, range) == 0x24C);
    assert!(offset_of!(Launched, radar_range) == 0x250);
    assert!(offset_of!(Launched, radar_cone) == 0x254);
    assert!(offset_of!(Launched, jammed) == 0x258);
    assert!(offset_of!(Launched, target_position_x) == 0x25C);
    assert!(offset_of!(Launched, target_position_y) == 0x260);
    assert!(offset_of!(Launched, unknown_0264h) == 0x264);
    assert!(offset_of!(Launched, target) == 0x268);
    assert!(offset_of!(Launched, aimer) == 0x280);
    assert!(offset_of!(Launched, search_state) == 0x298);
    assert!(offset_of!(Launched, homing_type) == 0x29C);
    assert!(offset_of!(Launched, slow_target) == 0x2A0);
    assert!(offset_of!(Launched, unknown_02a1h) == 0x2A1);
    assert!(offset_of!(Launched, velocity_max) == 0x2A4);
    assert!(offset_of!(Launched, acceleration_time) == 0x2A8);
    assert!(offset_of!(Launched, agility) == 0x2AC);
    assert!(offset_of!(Launched, health) == 0x2B0);
    assert!(offset_of!(Launched, unknown_02b4h) == 0x2B4);
    assert!(offset_of!(Launched, oid) == 0x2B8);
    assert!(offset_of!(Launched, original_target) == 0x2D8);
};
