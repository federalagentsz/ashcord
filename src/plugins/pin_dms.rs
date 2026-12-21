//! Keep chosen DMs in sections of your own at the top of the DM list (Vencord: PinDMs).
//!
//! The sections and menus are drawn in Discord's window: see `client.rs` and `client.js`.

use super::{Info, Plugin};

pub struct PinDms;

impl Plugin for PinDms {
    fn info(&self) -> Info {
        Info {
            id: "pin_dms",
            vencord: "PinDMs",
            about: "Right-click a DM to pin it in a named, coloured section at the top of the list",
        }
    }
}
