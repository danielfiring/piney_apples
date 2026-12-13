---
number: 662
title: A draw distance for the port - every fade pushed out together
date: 2026-12-13
area: render, ui, test
files: crates/piney-battle/src/geom.rs, crates/piney-world/src/town/mod.rs, crates/piney-world/src/field/area.rs, crates/piney-world/src/chara/entry_obj.rs, crates/piney-battle/src/entry.rs, crates/piney-world/src/sky/cloud.rs, crates/piney-game/src/settings/table.rs
started: 2026-12-13T09:41:37+13:00
took: 29m
---

# 662. A draw distance for the port - every fade pushed out together

The port gains a Draw distance setting, 100% to 150% in steps of 5, defaulting to 100% - which is the original game bit-for-bit, since every distance it touches is multiplied by exactly 1.0. It answers a player complaint with a specific shape: enemies and people invisible until they are nearly on top of the camera, and dungeon buildings unseen until close.

The diagnosis was that nothing about the port's draw distance is a single knob. The camera far plane is already effectively infinite; what caps the view is a stack of independent PS2-era limits, each in its own place:

- characters, NPCs and enemies fade out over 600 units ending at 4,000 in towns and 7,000 in fields and dungeons, funnelled through [[crates/piney-battle/src/geom.rs#camera_transparency]]
- the `disp_sw` visibility switch turns them off entirely past 7,000 units from the player - a separate gate from the fade, in [[crates/piney-world/src/chara/entry_obj.rs]] and [[crates/piney-battle/src/entry.rs]]
- fields fog with depth from a per-area row, some fogging from 250 units
- field tiles, objects and cover cull and fade at 6,700 to 9,600 units in [[crates/piney-world/src/field/area.rs]]
- the depth shades soften everything past 3,000 and 6,000 units
- clouds vanish past 7,000 in [[crates/piney-world/src/sky/cloud.rs]]

The setting is one multiplier applied at each of those choke points rather than any single one of them, because scaling only the character fade without the fog would leave enemies popping out of white nothing, and scaling fog without the tiles would expose the edge of the drawn ground. `geom.rs` holds the multiplier and applies it inside `camera_transparency`, scaling both the far distance and the fade length so the fade keeps its shape. `FogParams::depth` scales fog near and far but not the rates or colour. The field area scales its tile, object and fade constants. The near fades - the ones hiding geometry the camera is inside of - are deliberately not scaled, since they are about closeness, not distance.

Two things are not scaled on purpose. The AI freeze at 10,000 units is gameplay, not presentation: enemies beyond it stand still, and waking them from further away would change the game. The cost is visible at high settings - an enemy can now be seen frozen before it wakes. And dungeon room drawing is structural: only the room being stood in exists, so there is nothing further to draw there; the gain in dungeons comes from the fade distances alone.

Verification is arithmetic rather than visual: `geom::tests::the_draw_distance_scales_the_fade_and_leaves_one_point_zero_alone` pins the scaling and the identity at 1.0, the settings tests cover the slider row and `--draw-distance N` flag, and the crate suites pass. What the numbers cannot say is whether the result looks right - fog is atmosphere in these games, not only a hardware cheat, which is why the range stops at 150% rather than the 200% first considered. Whether 125-150% reads as "clearer air" or as a flatter field is a judgement for play, not for a test.

**Still unknown:** how the scaled distances read in actual play - in particular whether the frozen-enemy band between the old and new visibility ranges is noticeable at 150%, and whether any field shows its drawn edge against the sky at the top of the range.
