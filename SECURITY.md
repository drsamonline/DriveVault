# Security & Data Safety Policy

1. **Zero Auto-Deletion:** DriveVault never deletes user files or duplicate files; unknown types route safely to `_REVIEW_QUEUE`, and SHA-256 duplicates are reported read-only.
2. **Reversible Undo Ledger:** Every `--apply` run writes `undo_ledger.json` + `undo_ledger.csv` + `location_map.json` alongside safe cross-volume move fallback and collision-safe filename numbering.
3. **Protected Exclusions:** OS roots (`Windows`, `Program Files`, `ProgramData`), developer build trees (`.git`, `node_modules`, `target`, `.venv`), `$Recycle.Bin`, and user-configured `--exclude` directories are skipped during traversal.
4. **Input Hygiene:** CLI validates tokens against null/newline characters and spawns helper tools directly without `cmd /c`.
