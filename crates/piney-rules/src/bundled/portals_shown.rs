//! "Portals shown": a field's map shows its magic portals whether or not a
//! Fairy's Orb was spent on the area - the consumable reveal
//! (`WORLD::ShowMap`'s `mapFlag`, the one kind of map content the game
//! gates) answered always. The portals were never hidden from the world,
//! only from the map, so the rule tells the player nothing he could not
//! see by walking the field; what it costs is the orb's place in the
//! economy, which is why it is off by default. A passive rule: it listens
//! to no hook and keeps no state - the game code reads its switch where
//! the map decides.

use crate::action::Action;
use crate::book::State;
use crate::hook::Hook;
use crate::{Cx, Manifest, Rule};

pub const ID: &str = "portals_shown";

pub static MANIFEST: Manifest = Manifest {
    id: ID,
    name: "Portals shown",
    about: "a field's map shows its magic portals without a Fairy's Orb",
    on_by_default: false,
    carries: false,
    hooks: &[],
    settings: &[],
};

pub struct PortalsShown;

impl Rule for PortalsShown {
    fn manifest(&self) -> &'static Manifest {
        &MANIFEST
    }

    fn hook(&self, _cx: &Cx<'_>, _hook: &Hook, _state: &mut State) -> Vec<Action> {
        Vec::new()
    }
}
