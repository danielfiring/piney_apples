---
number: 772
title: the arc complete, everything upstream
date: 2026-12-26
area: engine
files: AGENTS.md
started: 2026-12-26T21:30:42+13:00
took: 3m
---

# 772. the arc complete, everything upstream

The porting arc is complete: everything the fork carried is the game's
own now, and develop is upstream/main exactly, with nothing ported on
top.

## How it ended

All four feature PRs landed upstream, in forms better than the ports
they began as. The upgrade hints went in first, upstream's own build of
the fork's design - level and price with the row as the tie-break, the
game's green and orange - plus a stats comparison and the rule options
built for the asking. The portals rule was merged as the hook and action
the maintainer asked for, his own round on top fixing the field test the
port got wrong (`scene.area == kind::FIELD`, not the story area's
number) and covering the dungeon's map beside the field's. The draw
distance went in with no static, the multiplier carried in the one
camera list and written each frame - then upstream took it further than
the port ever did: to 300 %, to stopped portals drawn too, and a
far-texture smoothing beside it. The picture shape he built himself as
promised, the HUD in its corners rather than stretched, keeping the
setting's name and the stretched shape beside the wide one.

The fork's build is upstream's 0.1.17 and what followed it, the four
features native. The settings file needs no inert lines any more:
`picture_shape`, `draw_distance`, `rule.upgrade_hints` and
`rule.portals_shown` are all the game's own names for the game's own
settings. Nothing remains to port; what is left is to play.

## What the arc measured

Of the five things the fork once carried, every one ended as upstream's
- the minimap scale first, then these four - and three of them better
than the fork's own versions, because a maintainer's review is a second
designer. What the fork keeps is the record: the archived lines
(develop-14, develop-16) and these entries.

**Still unknown:** nothing
