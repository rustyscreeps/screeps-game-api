use wasm_bindgen::prelude::*;

use crate::{
    objects::{RoomObject, Structure},
    prelude::*,
};

#[wasm_bindgen]
extern "C" {
    /// An object representing a [`StructureTerminalNode`], which if active
    /// allows a room to be relayed through for [`StructureTerminal`] transfers
    /// - see [`crate::game::map::has_terminal_connection`]. Cannot be repaired,
    /// repairs itself 400 hits per tick. If destroyed, respawns elsewhere in
    /// the room after the ruin has decayed and does not become active until
    /// it's repaired to its full max hits (2 million hits - 5000 ticks).
    ///
    /// [Screeps documentation](https://docs-season.screeps.com/api/#StructureTerminalNode)
    ///
    /// [`StructureTerminal`]: crate::objects::StructureTerminal
    #[wasm_bindgen(extends = RoomObject, extends = Structure)]
    #[derive(Clone, Debug)]
    pub type StructureTerminalNode;
}

impl Attackable for StructureTerminalNode {}
