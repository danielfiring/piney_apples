---
number: 669
title: Carried equipment upgrades name red, the upgrade_indicator setting
date: 2026-12-20
area: ui
files: crates/piney-fieldui/src/menus/equip.rs, crates/piney-fieldui/src/menus/item.rs, crates/piney-fieldui/src/menus/status.rs, crates/piney-game/src/settings/table.rs
---

# 669. Carried equipment upgrades name red, the upgrade_indicator setting

The wish: at a glance, is this piece of equipment a tier above what anyone
in the party wears - and, the other way around on a member's status page,
does the player carry a tier upgrade for any of their slots. The game's own
answer is the equipment menu's preview panel, exact but one piece at a time
and one member at a time; the question matters because the inventory cannot
equip the others directly, only gift them, so "is this an upgrade for
anyone" is the question the inventory list should answer. The setting
`upgrade_indicator` (gameplay, off - the game as it was) adds the glance.

The comparison is a tier's fact only, and deliberately nothing cleverer.
`EquipParam.level` is the wearability tier, and an item counts as an
upgrade for a member when three things hold at once, all three the game's
own rules lifted from the equipment menu's candidate filter: the piece is
wearable by the job (a weapon its job's category alone - Blackrose the
Heavy Blade never lights up for a staff - the armour anyone's), its level
is within the job's cap (2, 3, 3, 3, 2, 1 across the six jobs - the cap
is how the original expresses which armour a Wavemaster cannot wear), and
its level is above the worn piece's, anything above none worn. Whether the
swap is worth it - elements, effects, skills - stays the player's to read,
the preview panel's job as it always was.

Two renderers wear it. In the item list (menu 5) an equipment row names in
colour 18, the game's own red, when the piece is an upgrade for anyone in
the party, the player included. On a member's status page the five worn
slots each name red when the player's own carried items hold an upgrade
for that slot - one scan of the player's inventory when the page renders,
a bitmask over the ten categories. Two details cost the care they usually
do: the player's inventory is indexed by the player character's own id,
not save slot 0, and the party scan adds the player explicitly because
`world.party` is the members walking with them, not always themselves.

The plumbing walks the settings' usual mile: a table row, the session's
forwarding, a flag on `FieldUi` passed into the field menus' context for
the frame. The one real mistake the tests caught was the table's discipline
this project runs on: the key enum is the table's index, so the variant
must sit exactly where its row sits - added after `DrawDistance` first out
of habit while the row went into the gameplay section, every key after it
shifted by one and sixteen tests failed at once, all of them the same
misalignment. The console needed no code at all: its tab completion reads
the table's help lines, so the setting completed itself, and only the
test's written-down list had to catch up.

**Still unknown:** nothing.
