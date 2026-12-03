//! Native campaign location for Steam 1.163.

use super::{Item, Mark};
use crate::general::{EscadraString, Link, Node, SentinelList};

/// `Location` live view with the allocation size `0x370`.
///
/// The factory at `0x1402024E0` allocates this class (`0xC7`).
/// `0x1400E4460` constructs its `Mark` base.
/// `0x140102320` binds the exposed properties to native storage.
///
/// Borrow live locations through raw pointers.
/// The string, links and item list belong to the game.
/// Do not construct, move or drop game-owned locations through this view,
/// and do not free or retain the item-list pointers after the native list changes.
#[repr(C)]
pub struct Location {
    /// Non-virtual `Mark` base; the city name is in its embedded `Node`.
    pub base: Mark,
    /// Serialized as `m_citysize`; used by terrain setup and spawn selection.
    pub city_size: f32,
    /// Serialized as `m_population`.
    pub population: f32,
    /// Serialized as `m_population_init`.
    pub population_init: f32,
    /// Serialized as `m_production`.
    pub production: i32,
    /// Serialized as `m_bonus`; raw selector byte.
    pub bonus: u8,
    /// Uninterpreted bytes at `0x259..0x25C`.
    pub unknown_0259h: [u8; 3],
    /// Serialized as `m_bonus_type`; city type used by shops and world generation.
    pub bonus_type: i32,
    /// Serialized as `m_intel_data`.
    pub intel_data: f32,
    /// Serialized as `m_no_rest`; raw flag byte.
    pub no_rest: u8,
    /// Uninterpreted bytes at `0x265..0x268`.
    pub unknown_0265h: [u8; 3],
    /// Uninterpreted bytes at `0x268..0x26C`.
    pub unknown_0268h: [u8; 4],
    /// Serialized as `m_fuel`.
    pub fuel: f32,
    /// Serialized as `m_fuel_capacity`.
    pub fuel_capacity: f32,
    /// Serialized as `m_fuel_granted`.
    pub fuel_granted: f32,
    /// Serialized as `m_repair_capacity`.
    pub repair_capacity: f32,
    /// Serialized as `m_supplies`; raw flag byte.
    pub supplies: u8,
    /// Serialized as `m_shipworks`; raw flag byte.
    pub shipworks: u8,
    /// Uninterpreted bytes at `0x27E..0x280`.
    pub unknown_027eh: [u8; 2],
    /// Serialized as `m_aad`.
    pub aad: i32,
    /// Uninterpreted bytes at `0x284..0x288`.
    pub unknown_0284h: [u8; 4],
    /// Native `seriaFileName` string at `0x288`; the city's saved level seria name.
    ///
    /// The campaign saves this string with the city, so it remains stable across
    /// sessions where the runtime object identifier does not.
    pub seria_file_name: EscadraString,
    /// Serialized as `m_seed`.
    pub seed: i32,
    /// Serialized as `m_l1`.
    pub l1: f32,
    /// Serialized as `m_hill`.
    pub hill: f32,
    /// Uninterpreted bytes at `0x2B4..0x2B8`.
    pub unknown_02b4h: [u8; 4],
    /// Serialized as `m_feodal.id`; game-owned native link.
    pub feodal: Link,
    /// Native `mapGuiNode` link at `0x2D0`; game-owned.
    pub map_gui_node: Link,
    /// Serialized as `m_discovered`; raw discovery state, not a boolean.
    pub discovered: i32,
    /// Serialized as `m_visited`; raw flag byte.
    pub visited: u8,
    /// Serialized as `m_npcs_known`; raw flag byte.
    pub npcs_known: u8,
    /// Uninterpreted bytes at `0x2EE..0x2F0`.
    pub unknown_02eeh: [u8; 2],
    /// Serialized as `m_endwar_icons`.
    pub endwar_icons: i32,
    /// Serialized as `m_discontent`.
    pub discontent: f32,
    /// Serialized as `m_treason_threshold`.
    pub treason_threshold: f32,
    /// Serialized as `m_autoloot`; raw flag byte.
    pub autoloot: u8,
    /// Uninterpreted bytes at `0x2FD..0x300`.
    pub unknown_02fdh: [u8; 3],
    /// Serialized as `m_radiation`.
    pub radiation: f32,
    /// Serialized as `m_ruined_rescue`; raw flag byte.
    pub ruined_rescue: u8,
    /// Serialized as `m_ruined_fuel`; raw flag byte.
    pub ruined_fuel: u8,
    /// Serialized as `m_ruined_scavenge`; raw flag byte.
    pub ruined_scavenge: u8,
    /// Serialized as `m_damaged`; raw flag byte.
    pub damaged: u8,
    /// Uninterpreted bytes at `0x308..0x320`.
    pub unknown_0308h: [u8; 0x18],
    /// Uninterpreted bytes at `0x320..0x338`.
    pub unknown_0320h: [u8; 0x18],
    /// Serialized as `m_items`; game-owned sentinel list of `Item` records.
    /// The item count is stored in `length` at `0x340`.
    pub items: SentinelList<*mut Item>,
    /// Serialized as `m_world_trade`; owner node used by the shop transfer calls.
    pub world_trade: *mut Node,
    /// Uninterpreted bytes at `0x350..0x354`.
    pub unknown_0350h: [u8; 4],
    /// Serialized as `towerPositions[0..3]`.
    pub tower_positions: [f32; 4],
    /// Serialized as `towerCorrectIndexes[0..1]`.
    pub tower_correct_indexes: [i32; 2],
    /// Serialized as `towerDist`.
    pub tower_distance: f32,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<Location>() == 0x370);
    assert!(align_of::<Location>() == 8);
    assert!(offset_of!(Location, base) == 0);
    assert!(offset_of!(Location, city_size) == 0x248);
    assert!(offset_of!(Location, population) == 0x24C);
    assert!(offset_of!(Location, population_init) == 0x250);
    assert!(offset_of!(Location, production) == 0x254);
    assert!(offset_of!(Location, bonus) == 0x258);
    assert!(offset_of!(Location, unknown_0259h) == 0x259);
    assert!(offset_of!(Location, bonus_type) == 0x25C);
    assert!(offset_of!(Location, intel_data) == 0x260);
    assert!(offset_of!(Location, no_rest) == 0x264);
    assert!(offset_of!(Location, unknown_0265h) == 0x265);
    assert!(offset_of!(Location, unknown_0268h) == 0x268);
    assert!(offset_of!(Location, fuel) == 0x26C);
    assert!(offset_of!(Location, fuel_capacity) == 0x270);
    assert!(offset_of!(Location, fuel_granted) == 0x274);
    assert!(offset_of!(Location, repair_capacity) == 0x278);
    assert!(offset_of!(Location, supplies) == 0x27C);
    assert!(offset_of!(Location, shipworks) == 0x27D);
    assert!(offset_of!(Location, unknown_027eh) == 0x27E);
    assert!(offset_of!(Location, aad) == 0x280);
    assert!(offset_of!(Location, unknown_0284h) == 0x284);
    assert!(offset_of!(Location, seria_file_name) == 0x288);
    assert!(offset_of!(Location, seed) == 0x2A8);
    assert!(offset_of!(Location, l1) == 0x2AC);
    assert!(offset_of!(Location, hill) == 0x2B0);
    assert!(offset_of!(Location, unknown_02b4h) == 0x2B4);
    assert!(offset_of!(Location, feodal) == 0x2B8);
    assert!(offset_of!(Location, map_gui_node) == 0x2D0);
    assert!(offset_of!(Location, discovered) == 0x2E8);
    assert!(offset_of!(Location, visited) == 0x2EC);
    assert!(offset_of!(Location, npcs_known) == 0x2ED);
    assert!(offset_of!(Location, unknown_02eeh) == 0x2EE);
    assert!(offset_of!(Location, endwar_icons) == 0x2F0);
    assert!(offset_of!(Location, discontent) == 0x2F4);
    assert!(offset_of!(Location, treason_threshold) == 0x2F8);
    assert!(offset_of!(Location, autoloot) == 0x2FC);
    assert!(offset_of!(Location, unknown_02fdh) == 0x2FD);
    assert!(offset_of!(Location, radiation) == 0x300);
    assert!(offset_of!(Location, ruined_rescue) == 0x304);
    assert!(offset_of!(Location, ruined_fuel) == 0x305);
    assert!(offset_of!(Location, ruined_scavenge) == 0x306);
    assert!(offset_of!(Location, damaged) == 0x307);
    assert!(offset_of!(Location, unknown_0308h) == 0x308);
    assert!(offset_of!(Location, unknown_0320h) == 0x320);
    assert!(offset_of!(Location, items) == 0x338);
    assert!(offset_of!(Location, world_trade) == 0x348);
    assert!(offset_of!(Location, unknown_0350h) == 0x350);
    assert!(offset_of!(Location, tower_positions) == 0x354);
    assert!(offset_of!(Location, tower_correct_indexes) == 0x364);
    assert!(offset_of!(Location, tower_distance) == 0x36C);
};
