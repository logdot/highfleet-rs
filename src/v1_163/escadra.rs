//! Native strategic fleet for Steam 1.163.

use super::Mark;

/// `Escadra` live view with the allocation size `0x618`.
///
/// The factory at `0x1402024E0` allocates this class (`0x147`).
/// `0x1400E3920` constructs its `Mark` base.
/// `0x1400FEB90` registers the fleet's own properties.
///
/// Borrow live fleets through raw pointers.
/// Do not construct, move or drop game-owned fleets through this view.
#[repr(C)]
pub struct Escadra {
    /// Non-virtual `Mark` base.
    pub base: Mark,
    /// Unmodeled state at `0x248..0x3A8`.
    pub unknown_0248h: [u8; 0x160],
    /// Serialized as `m_role`; raw fleet role.
    pub role: i32,
    /// Unmodeled state at `0x3AC..0x42C`.
    pub unknown_03ach: [u8; 0x80],
    /// Serialized as `m_radar_on`; default `1.0`.
    /// `Fleet_DetectionStrength` (`0x1402378A0`) gates radar detection range on this value.
    pub radar_on: f32,
    /// Serialized as `m_radar_ai`; default `1.0`.
    pub radar_ai: f32,
    /// Serialized as `m_radar_timer`.
    pub radar_timer: f32,
    /// Serialized as `m_radar_ping`; raw flag byte, not a Rust `bool`.
    pub radar_ping: u8,
    /// Unmodeled state at `0x439..0x43C`.
    pub unknown_0439h: [u8; 3],
    /// Serialized as `m_radar_angle`.
    pub radar_angle: f32,
    /// Serialized as `m_radar_angle_pre`.
    pub radar_angle_pre: f32,
    /// Serialized as `m_radar_mode`; raw integer (default `3`).
    /// The UI radar buttons store `1` off, `2` short pulse and `3` continuous.
    pub radar_mode: i32,
    /// Serialized as `m_radar_circle`.
    /// The radar sweep code resets this float to 2π.
    pub radar_circle: f32,
    /// Serialized as `m_radar_sector`; sector half-angle in radians.
    /// `MAPMODE_RADAR_DISPLAY` draws the sector edges at this half-angle.
    pub radar_sector: f32,
    /// Serialized as `m_radar_sector_on`; raw flag byte, not a Rust `bool`.
    pub radar_sector_on: u8,
    /// Serialized as `m_radar_ground_on`; raw flag byte, not a Rust `bool`.
    pub radar_ground_on: u8,
    /// Unmodeled state at `0x452..0x498`.
    pub unknown_0452h: [u8; 0x46],
    /// Serialized as `m_tele_fuel_total`.
    pub fuel: f64,
    /// Serialized as `m_tele_fuel_capacity`.
    pub fuel_capacity: f64,
    /// Unmodeled state at `0x4A8..0x52C`.
    pub unknown_04a8h: [u8; 0x84],
    /// Serialized as `canBeUnloaded`; raw flag byte.
    pub can_be_unloaded: u8,
    /// Unmodeled state at `0x52D..0x618`.
    pub unknown_052dh: [u8; 0xeb],
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Escadra>() == 0x618);
    assert!(align_of::<Escadra>() == 8);
    assert!(offset_of!(Escadra, base) == 0);
    assert!(offset_of!(Escadra, unknown_0248h) == 0x248);
    assert!(offset_of!(Escadra, role) == 0x3A8);
    assert!(offset_of!(Escadra, unknown_03ach) == 0x3AC);
    assert!(offset_of!(Escadra, radar_on) == 0x42C);
    assert!(offset_of!(Escadra, radar_ai) == 0x430);
    assert!(offset_of!(Escadra, radar_timer) == 0x434);
    assert!(offset_of!(Escadra, radar_ping) == 0x438);
    assert!(offset_of!(Escadra, unknown_0439h) == 0x439);
    assert!(offset_of!(Escadra, radar_angle) == 0x43C);
    assert!(offset_of!(Escadra, radar_angle_pre) == 0x440);
    assert!(offset_of!(Escadra, radar_mode) == 0x444);
    assert!(offset_of!(Escadra, radar_circle) == 0x448);
    assert!(offset_of!(Escadra, radar_sector) == 0x44C);
    assert!(offset_of!(Escadra, radar_sector_on) == 0x450);
    assert!(offset_of!(Escadra, radar_ground_on) == 0x451);
    assert!(offset_of!(Escadra, unknown_0452h) == 0x452);
    assert!(offset_of!(Escadra, fuel) == 0x498);
    assert!(offset_of!(Escadra, fuel_capacity) == 0x4A0);
    assert!(offset_of!(Escadra, unknown_04a8h) == 0x4A8);
    assert!(offset_of!(Escadra, can_be_unloaded) == 0x52C);
    assert!(offset_of!(Escadra, unknown_052dh) == 0x52D);
};
