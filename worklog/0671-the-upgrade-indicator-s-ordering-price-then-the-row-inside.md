---
number: 671
title: The upgrade indicator's ordering - price, then the row inside a band
date: 2026-12-21
area: ui, battle
files: crates/piney-fieldui/src/menus/equip.rs, crates/piney-fieldui/src/menus/status.rs, crates/piney-fieldui/src/menus/item.rs, crates/piney-battle/examples/equip_power_probe.rs
started: 2026-12-20T21:45:27+13:00
took: 2h 46m
---

# 671. The upgrade indicator's ordering - price, then the row inside a band

Equipment has no item level in its data anywhere - so the upgrade indicator orders pieces by price, the game's own power ordering, and where two pieces cost the same, by their row in the table: the prices quantize the progression coarsely, and the rows keep rising inside a band.

## The diagnosis

The feature as first built compared the equipment rows' `level` field (+0x38), and in play it never fired: BlackRose wore a bracelet with a dearer one in the bag and nothing named red. Extracting the tables (`equip_power_probe`, reading `battle.bin` from the built `.disc` through `piney_data::store::use_disc`) settled what +0x38 is: 0 on every one of the weapons' rows, only 1/2/3 on armour - the weight class, exactly as the equipment menu's filter and the trade code already documented, and nothing else in the row is a level. Community guides' item levels are not in the game at all.

The substitution the data offers is price. Within a weight class the armour prices step strictly (400 a piece), the weapons' rise through their progression, and the game itself calls a weapon better when it is dearer in the party's AI. The comparison became the price, the wearability gate unchanged.

## Rare prices are not random

The worry that rares break the ordering does not survive the extraction. Rare weapons price at what normal weapons with the same attack cost, almost exactly: Moon Knives 9100 at 200 attack where the 190-attack Enja costs 9000, Vampire Blades 10800 at 220 where the normal 220s cost 10800-11400, Grizzly 3200 at 90 where the normal 90s cost 2800-3400. Price is the game's own valuation, stats and skills priced in. The exceptions are the trade-off pieces - Kokoro at 6000 with -300 attack, the Cats and Time pieces with their zero or utility stats - and those are sidegrades by design: no single number orders them, price misreads them one way, stats the other. The colour is a hint; the stat preview under the list is the verdict.

## The price bands quantize

The extraction also showed where the price ordering is coarse: six blades cost the one 12900 while their attack runs 240 to 270, five more the one 24000, eight wave weapons the one 18700. Inside a band the table rows rise - the 12900 bracket reads 240, 250, 250, 260, 260, 270 in row order, the 9000 and 24000 brackets the same shape - so the table itself is the progression's order and the price its quantization. The comparison is the price first and the row at a tie, shared by the status page's slots, the item list and the equipment page's candidates.

## The equipment page's candidates, and one colour for better

The setting's reach widened to the equipment menu itself: a candidate names in the parameters' own comparison colours - `ccGetParamColor`'s 20 when the tier above the worn piece, 23 when below, anything a 20 above none worn - the same two colours the stat preview under the list reads the swap in. And the status page and item list moved from the flat red 18 to the same 20: red had meant upgrade there and downgrade here, and 20 is the one colour for better everywhere.

## Verified

The price fix confirmed in play on BlackRose's status page (the bracelet slot named red with the dearer one in the bag). The candidate colouring, the 20-everywhere and the tie-break are built and deployed, the playtest of them in progress.

**Still unknown:** whether the tie-break's rare-row cases mislead in play (the goblin pieces tie cheap progression rows and sit late in the table); the sidegrade rares no single number can order
