---
number: 670
title: Portals shown - a passive rule, and the orb made optional
date: 2026-12-20
area: ui, world, test
files: crates/piney-rules/src/bundled/portals_shown.rs, crates/piney-world/src/map/field.rs, crates/piney-world/src/map/mod.rs, crates/piney-world/src/world.rs, crates/piney-game/src/settings/table.rs, crates/piney-game/src/settings/mod.rs, crates/piney-game/src/lib.rs
started: 2026-12-20T21:45:27+13:00
took: 16m
---

# 670. Portals shown - a passive rule, and the orb made optional

[[668]] ruled the missing yellow dots the Fairy's Orb doing its job and posed the question its answer shapes: if the reveal is ever to be optional, it is a rule or a setting of the port's own, off by default. The player asked for exactly that - the dots on or off by a menu row, because some people will not want them - and upstream had already said the same words in public: an optional rule, off by default, never a side effect of the draw distance. So the work was not whether but how, and the how turned out to be a shape the rules system had not needed before.

Every rule until this one is event-shaped: something happens (a dungeon entered, a mail read), the rule answers with actions at that moment. The portal reveal is not a moment. It is a standing answer to a question the map asks every frame - is this area revealed? - and the honest implementation is not to simulate an orb spent on every entry but to let the switch answer the question directly. So `portals_shown` is the first **passive** rule: its manifest listens to no hook and it keeps no state; the game code reads the switch at the decision point itself. `World::map_entries` - already the per-frame funnel that hands the map its circles - reads `config().is_on()` into a new `Entries.reveal`; the field map's one gate becomes `map_flag || inp.reveal`, bit for bit the game's own whenever the switch is off. Toggling the row acts on the next frame, in both map modes, through the plumbing the rules rows already had (`RULE_ROWS`, `apply_rules`, the session's `configure_rules` into the world's book); only the live-key match needed the new key's name.

The design distinction worth recording is why this is honest rather than a cheat that lies about itself. The portals are never hidden in the world - they stand in the field plain to see; only the map gates them. What the orb really buys is convenience, and what the rule costs is the orb's place in the economy, which is exactly why it is off by default and why the setting's row says so in plain words. [[668]]'s tutorial observation stands unchanged: event 3 gives the first field's reveal away because the rest cost - and with the rule off, they still do.

One mechanical lesson: the audit worktree's checks, sharing the main checkout's `CARGO_TARGET_DIR`, poisoned the cache for the crates the two branches build differently (piney-gs lost its aspect constants in the fingerprinted output while the source was correct). Touching the file forced a correct rebuild; future worktree checks want their own target dir.

Verification: piney-rules 14/14 (the new switch test among them), piney-world 119/119, piney-game settings 20/20 and console 11/11; the two piney-game failures in the full run are the documented environmental flakes (the padlog Dropbox lock, which passes standalone, and the webp test's hardcoded shots path). The integration path that bit-for-bit matters - the pads' recordings with every rule off - is upstream's harness to rerun on real data; here the argument is structural: `reveal` defaults false and the gate short-circuits to the game's own `map_flag` alone.

**Still unknown:** how the always-shown dots read in play against [[0667]]'s coverage scaling - both new map behaviors at once, each verified only arithmetically - and whether upstream takes the passive-rule shape or asks for the hook-and-action version of it.
