//! Native strategic-map ship views for Steam 1.163.

use super::Body;
use crate::general::{ISerializable, Link};

/// `Escadra::MapShip` live view with the observed allocation size `0xA0`.
///
/// `DynNewSerializable` (`0x1402024E0`) allocates `0xA0` bytes for class code `0x10000000003`
/// and calls `EscadraMapShip_Constructor` (`0x1400E4580`).
/// `MapShipEscadra_AddProperty` (`0x140103830`) registers `pBody.id`, `pEscadra.id`,
/// `pCreature.id`, `index`, `wing`, `curs` and `prevCurs`.
///
/// Borrow live map ships through raw pointers. Do not construct, move or drop a game-owned
/// map ship through this view; Rust field drop is not the native virtual destructor.
#[repr(C)]
pub struct MapShip {
    /// Non-virtual `ISerializable` base.
    pub base: ISerializable,
    /// Serialized as `pBody.id`; non-owning `Link` to the map-ship body (`MapShipBody`).
    /// The linked body pointer is at `+0x50`, the target of this `Link` at `+0x48`.
    pub body: Link,
    /// Serialized as `pEscadra.id`; non-owning `Link` to the owning fleet.
    pub escadra: Link,
    /// Serialized as `pCreature.id`; non-owning `Link` to the owning ship.
    pub creature: Link,
    /// Serialized as `index`; raw formation index.
    pub index: i32,
    /// Serialized as `wing`; raw formation wing.
    pub wing: i32,
    /// Serialized as `curs`; current course/heading.
    pub curs: f32,
    /// Serialized as `prevCurs`; previous frame course used for interpolation.
    pub prev_curs: f32,
}

/// `MapShipBody` live view with the observed allocation size `0xA60`.
///
/// `MapShipBody_ScalarDeletingDtor` (`0x1400E8140`) releases the `Link` at `0xA48`, runs
/// `Body_Destructor` on the `0xA40`-byte `Body` base, and frees `0xA60` bytes.
/// The map-ship build loop in `Escadra_BuildMapShips` (`0x1400FE400`) constructs the `Body`
/// base, installs the `MapShipBody` vtable, and sets the fleet link at `0xA48`.
///
/// Borrow live map-ship bodies through raw pointers.
#[repr(C)]
pub struct MapShipBody {
    /// Non-virtual `Body` base at offset zero.
    pub base: Body,
    /// Uninterpreted native state at `0xA40..0xA48`; not disposable padding.
    pub unknown_0a40h: [u8; 8],
    /// Native `Link` at `0xA48` to the owning fleet (`Escadra`).
    /// `MapShipBody_GetAdjustedDepth` (`0x1400F5200`) reads the linked fleet through the target at
    /// `0xA50` and uses its altitude at `+0x168`.
    pub escadra: Link,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<MapShip>() == 0xA0);
    assert!(align_of::<MapShip>() == 8);
    assert!(offset_of!(MapShip, base) == 0x00);
    assert!(offset_of!(MapShip, body) == 0x48);
    assert!(offset_of!(MapShip, escadra) == 0x60);
    assert!(offset_of!(MapShip, creature) == 0x78);
    assert!(offset_of!(MapShip, index) == 0x90);
    assert!(offset_of!(MapShip, wing) == 0x94);
    assert!(offset_of!(MapShip, curs) == 0x98);
    assert!(offset_of!(MapShip, prev_curs) == 0x9C);

    assert!(size_of::<MapShipBody>() == 0xA60);
    assert!(align_of::<MapShipBody>() == 8);
    assert!(offset_of!(MapShipBody, base) == 0x00);
    assert!(offset_of!(MapShipBody, unknown_0a40h) == 0xA40);
    assert!(offset_of!(MapShipBody, escadra) == 0xA48);
};
