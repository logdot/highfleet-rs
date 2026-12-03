//! Native sprite and animation state for Steam 1.163.

use crate::general::{EscadraString, ISerializable};
use core::ffi::c_void;

/// `Sprite` live view with the observed allocation size of `0x1A8`.
///
/// `Body` registers its `m_sprites` vector at `0x8C0`; each element points at a
/// live sprite. The position, depth, scale and opacity fields are the values the
/// renderer reads for the quad.
///
/// The sprite, its animation storage and its strings belong to the game.
/// Do not construct, move or drop a game-owned sprite through this view, and do
/// not retain the media pointers after the native object changes.
#[repr(C)]
pub struct Sprite {
    /// Non-virtual `ISerializable` base.
    pub base: ISerializable,
    /// Uninterpreted bytes at `0x48..0x50`.
    pub unknown_0048h: [u8; 8],
    /// Native sprite kind at `0x50`; the enum values are not modeled.
    pub kind: i64,
    /// Native position x at `0x58`.
    pub position_x: f32,
    /// Native position y at `0x5C`.
    pub position_y: f32,
    /// Native rotation in radians at `0x60`.
    pub angle: f32,
    /// Native draw depth at `0x64`.
    pub z: f32,
    /// Native scale x at `0x68`.
    pub scale_x: f32,
    /// Native scale y at `0x6C`.
    pub scale_y: f32,
    /// Serialized as `tile`; raw flag byte.
    pub tile: u8,
    /// Serialized as `adjust`; raw flag byte.
    pub adjust: u8,
    /// Uninterpreted bytes at `0x72..0x78`.
    pub unknown_0072h: [u8; 6],
    /// Game-owned animation handle; may be null.
    pub animation: *mut c_void,
    /// Game-owned secondary media handle; may be null.
    pub secondary_media: *mut c_void,
    /// Uninterpreted bytes at `0x88..0x90`.
    pub unknown_0088h: [u8; 8],
    /// Serialized as `animationName`; the sprite or animation resource name.
    pub animation_name: EscadraString,
    /// Serialized as `animationFileName`.
    pub animation_file_name: EscadraString,
    /// Uninterpreted bytes at `0xD0..0x128`.
    pub unknown_00d0h: [u8; 0x58],
    /// Native opacity at `0x128`.
    pub opacity: f32,
    /// Uninterpreted bytes at `0x12C..0x1A8`.
    pub unknown_012ch: [u8; 0x7C],
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Sprite>() == 0x1A8);
    assert!(align_of::<Sprite>() == 8);
    assert!(offset_of!(Sprite, base) == 0x00);
    assert!(offset_of!(Sprite, unknown_0048h) == 0x48);
    assert!(offset_of!(Sprite, kind) == 0x50);
    assert!(offset_of!(Sprite, position_x) == 0x58);
    assert!(offset_of!(Sprite, position_y) == 0x5C);
    assert!(offset_of!(Sprite, angle) == 0x60);
    assert!(offset_of!(Sprite, z) == 0x64);
    assert!(offset_of!(Sprite, scale_x) == 0x68);
    assert!(offset_of!(Sprite, scale_y) == 0x6C);
    assert!(offset_of!(Sprite, tile) == 0x70);
    assert!(offset_of!(Sprite, adjust) == 0x71);
    assert!(offset_of!(Sprite, unknown_0072h) == 0x72);
    assert!(offset_of!(Sprite, animation) == 0x78);
    assert!(offset_of!(Sprite, secondary_media) == 0x80);
    assert!(offset_of!(Sprite, unknown_0088h) == 0x88);
    assert!(offset_of!(Sprite, animation_name) == 0x90);
    assert!(offset_of!(Sprite, animation_file_name) == 0xB0);
    assert!(offset_of!(Sprite, unknown_00d0h) == 0xD0);
    assert!(offset_of!(Sprite, opacity) == 0x128);
    assert!(offset_of!(Sprite, unknown_012ch) == 0x12C);
};
