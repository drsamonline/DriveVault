# Plan — DriveVault Smart Rescue

**Repository:** https://github.com/drsamonline/DriveVault
**Written:** 2026-12-18

## Where it stands

The most dangerous tool in the fleet, built with visible care: dry-run by default, an undo
ledger, cross-volume integrity checks, read-only analysis commands. The engineering instincts are
right. What is missing is the test depth that a tool with write access to every volume deserves,
and a recovery story for the case where the ledger and the move disagree.

## Now — this fortnight

1. **Write the destructive-path test suite first.** Property-style tests over a temp tree:
   organize then undo must restore the original SHA-256 manifest exactly; a collision must route
   to `_REVIEW_QUEUE` rather than overwrite; an interrupted move must leave either the source or
   the destination complete, never both partial. Acceptance: these run in CI on `windows-latest`.
2. **Make the ledger crash-safe.** Write the intended move to the ledger *before* performing it,
   mark it complete after, and have `undo` treat an unmarked entry as "check both paths and
   reconcile". Document the state machine in `docs/`.
3. **A single-file recovery report.** After any `--apply` run, emit one HTML file listing every
   move with its before and after path and hash, so a non-technical user can be walked back.

## Next — one to three months

4. **Adopt `Sorta`'s explanation model.** Your routing decisions are already explained; align
   the wording and the log format with `Sorta` so the two tools feel like one family.
5. **Archive handling via your own engine.** `kosh` / `ziptastic` already split, squeeze, verify
   and inspect archives. Depending on three external binaries for `peek` is a weaker position
   than reusing your own.
6. **Scheduled guardian mode.** A read-only weekly scan that emails or writes a report of bloat
   growth and duplicate creep, with no write access at all.

## Later — once the above is green

7. A separate, explicitly-opted-in `dedupe --apply` with per-file confirmation, only after the
   undo ledger has proven itself.
8. Volume health history, so a failing SMART attribute is visible as a trend rather than a number.

## What to reuse from your own fleet

- **`Sorta`** — offline semantic document sorter, one binary, predictable destination, log
  entry explaining why. The closest thing you have to a design precedent. Reuse its classifier
  vocabulary and log format rather than inventing a second one.
- **`kosh`**, **`ziptastic`**, **`heavenzip`** — the CHCE compression stack: split, squeeze,
  archive, verify, inspect. A better `peek` backend than three external binaries.
- **`All4ONE`** — 403 tools including file/folder work and hashing. Check it before adding a new
  utility command here.
- **`lumen`** — offline photo library; if photo deduplication ever matters, its perceptual
  approach beats SHA-256 on re-encoded images.
- **`backup`** — snapshot this repo before any large refactor of the move engine.


## Non-goals

- No automatic deletion, ever, without an explicit second confirmation.
- No network, no cloud, no telemetry.
- No "smart" organising that moves files without a preview.

## Definition of done per milestone

A milestone ships when the organize/undo round-trip test proves byte-identical restoration on
a fixture tree, the ledger state machine is documented, and the release zip verifies against its
own `SHA256SUMS.txt`.
