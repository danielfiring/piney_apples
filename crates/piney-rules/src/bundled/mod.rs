//! The rules that come with the port, each off or on by its own default
//! and its own Settings row.

pub mod dungeons_remember;
pub mod old_worlds;
pub mod portals_shown;

use crate::Rule;

/// The bundled rules, in the order hooks reach them.
pub static ALL: [&dyn Rule; 3] =
    [&dungeons_remember::DungeonsRemember, &old_worlds::OldWorlds, &portals_shown::PortalsShown];
