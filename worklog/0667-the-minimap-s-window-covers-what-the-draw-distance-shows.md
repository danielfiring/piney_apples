---
number: 667
title: The minimap's window covers what the draw distance shows
date: 2026-12-19
area: render, ui, test
files: crates/piney-world/src/map/field.rs, docs/engine/map.md
started: 2026-12-19T21:49:36+13:00
took: 27m
---

# 667. The minimap's window covers what the draw distance shows

The player reported it as a missing-dots bug: two summoning portals plain in the world ahead, nothing on the minimap. The investigation turned up something more interesting than a bug. The portals' dots are not gated by distance at all - `DrawCircleOnMiniMap` lists every magic circle the entry control holds, always - and what the player was seeing was the window: the rotating map covers a fixed span of ground around Kite, about six thousand units each way, and anything past it is simply clipped outside the frame. In the game as shipped this hardly mattered, because the characters and portals fade out at seven thousand - nearly everything visible was on the map, and the fog hid the rest. [[0662]]'s draw distance broke the pairing: at 150% the portals stay visible out to ten and a half thousand, a wide band of world you can see but the map cannot show. The feature had created the mismatch it now had to answer.

The fix the player asked for is the right one: the window's coverage scales with the same slider. Its implementation is a uniform scaling of the map's plane about the player, and the shape of it falls out of how the map is drawn. Every mode-0 position is a difference - the thing's place less the player's, both in the map's pixels - so dividing that difference by the draw distance pulls everything toward the centre proportionally. The heights' four quarter quads shrink by the same factor, and because a linear scaling of the plane preserves adjacency, the quarters still tile seamlessly; their texture regions are unchanged, so the same texels simply cover more ground. The icons, the lake, the dungeon entrance and the portal dots keep their sprite sizes - a radar's dots stay readable however wide it reads - and only their positions move in. The arrow at the centre and the frame do not move, being fixed. Mode 1 already shows the whole map and is untouched, as are the towns' and dungeons' maps, which are not scrolling windows of this kind at all - a lucky scoping, since it means the change lives entirely in `field.rs`.

Two facts made this cheap. The texture sampling needed no reworking: the quads' regions are counts of texels, not pixels, so shrinking the quad automatically density-corrects the sampling. And the arithmetic stays bit-for-bit the game's at exactly 1.0, because the scaling divides small integers by one and subtracts the sprite offsets afterward, every value exactly representable - pinned by a test that hammers the boundary values.

The coverage arithmetic has one honest limit worth knowing. The heights tile forty cells each way around the player, and the window at coverage k needs twenty times k: at the slider's 1.5 maximum that is thirty, still inside the forty with room to spare, so no edge of unpainted map can ever show at any legitimate setting.

**Still unknown:** the visual read of it in play - whether the blurrier terrain at wider coverage and the unchanged-size dots sit well together, and whether thirty cells of coverage is the right proportion of the ten and a half thousand units the portals now show at, or whether the pairing wants tuning once seen.
