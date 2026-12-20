---
number: 668
title: The field map's missing yellow portals were the Fairy's Orb doing its job
date: 2026-12-20
area: ui, world
files: crates/piney-world/src/map/field.rs, docs/engine/map.md
---

# 668. The field map's missing yellow portals were the Fairy's Orb doing its job

Reported as a bug: entering a dungeon area's field, the rotating map showed
the terrain, the dungeon entrance and the monster icons, but no yellow
portal dots. It is not a bug, and it is not the port's choice - it is the
original game's design, verified here in play. The dots are the one kind
of map content gated behind `WORLD.mapFlag` (+0x6170): the terrain, the
key and sub objects, the dungeon entrance and the fountain all draw
unconditionally, but `DrawCircleOnMiniMap` (INF gcmn.prg:0x005a2840) runs
only once `WORLD::ShowMap` (0x005ad990) has set the flag - which is to say,
once a Fairy's Orb (or an event's `show_map`, instruction 122) has been
spent on the area. The player used an orb and the portals appeared,
confirming the port walks the original's line exactly.

The two maps only look inconsistent. The dungeon's map is a floor plan the
party fills in by walking it: a portal or gimmick shows in any room already
entered, no orb involved. The field's is a treasure map: the consumable
reveal is the mechanic, its scarcity part of the economy, and the tutorial
gives the first field's reveal away in event 3 precisely because the rest
cost. That the pairing feels silly in play changes nothing about what the
port should do - its tests hold the packets equal to the game's own
rendering, and a faithfulness project does not sand down the edges the
original shipped with. If the reveal is ever to be optional, it is a rule
or a setting of the port's own, off by default - a decision for upstream,
not a defect to be repaired.

One distinction worth keeping for future reports of this shape: the dots
never appearing, even after the orb, would have been a real bug, and the
input path to suspect first is the entry control's - `World::map_entries`
hands the map the battle's `mcHead` list, and which objects the port
constructs at all is still thin there. The other false suspect ruled out
here is [[0667]]'s coverage scaling: its arithmetic is the game's own bit
for bit at the default draw distance, and the dungeon interior's map is
not a scrolling window of that kind at all.

**Still unknown:** nothing.
