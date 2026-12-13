---
number: 663
title: A branch for the port's own settings - the zip-overlay cycle ends
date: 2026-12-13
area: tooling
files: AGENTS.md, .gitattributes
started: 2026-12-13T17:06:34+13:00
took: 2h 10m
---

# 663. A branch for the port's own settings - the zip-overlay cycle ends

The port carries three local settings upstream does not have - the 16:9 picture shape of [[0660]], the independent minimap scale of [[0661]], and the draw distance of [[0662]]. Twice now a freshly downloaded upstream zip was overlaid on the checkout, and twice the features went with it; the second time cost a full reimplementation of the draw distance, because it had never been committed anywhere before the overlay erased it. This entry is the end of that arrangement: the tree is now a branch, `local`, built as clean commits directly on top of upstream's own history.

The reconstruction took `backup-features` - the working tree committed as it stood, features and all - and rebuilt it file by file on `upstream/main` at v0.1.14. Each feature became one commit: the picture shape, then the minimap scale, then the draw distance, with the shared files (the settings table, the session plumbing, the game loop) carried from the backup at each feature's final state. Two more commits hold what belongs to this machine rather than to the port: the agent notes in [[AGENTS.md]], and a `.gitattributes` pinning text files to LF. The rebuild was verified by diffing the whole tree against the backup: identical, except for the intended hygiene - four stale pre-rules files (`no_cheese.rs`, two `extras.rs`) that upstream's rules system of [[0658]] had deleted but the overlay had silently kept, executable bits restored on the tools, and the CRLF-font licenses upstream stores that way.

Two discoveries sit inside the small print. The first is the overlay's real cost: it cannot represent deletion, so every upstream removal persists as a ghost file, and the git history implied by the working tree is a fiction. The second is Windows line endings: `core.autocrlf=true` writes CRLF into the checkout, and cairns misreads its own entries because of it - the front matter parse failed on CRLF files with "no front matter", fixed by `.gitattributes` forcing LF on checkout, scoped by extension so the CRLF-stored OFL font licenses are untouched. The upstream remote is `https://github.com/Toyz/piney_apples.git`, and the update path is now the ordinary one: fetch, rebase `upstream/main`, rerun the checks, rebuild. The merge surface is small and known - the settings table, the game loop, the session plumbing, the README and docs.

Verification: `cargo check --locked` clean, `cargo fmt --check` clean, piney-battle 161/161, piney-world 117/117, piney-gs 29/29, piney-game 424/424 including the padlog flake passing standalone, `tools/docs.py check` and `cairns check` green, and the release executable rebuilt and copied to the player's folder with all three flags present in its help.

**Still unknown:** how the first real upstream update rebases in practice - the features are compact, but the settings table is exactly the file upstream is most likely to keep growing.
