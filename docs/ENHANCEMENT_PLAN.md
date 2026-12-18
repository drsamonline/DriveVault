# DriveVault Smart Rescue — Exhaustive Enhancement Plan (`v1.1.0`)

**Target Suite:** `DriveVault_Smart_Rescue/` & Clean GitHub Repo `DriveVault-GitHub/`  
**Design Principles:** Zero-crate Rust `std` (`0` external crates, `0` `.unwrap()` in production), Reversible Undo Ledgers (`undo_ledger.json` + `.csv` + `location_map.json`), Zero Auto-Deletion (`dupes` read-only, unknowns -> `_REVIEW_QUEUE`), Universal Windows Volume Discovery (`Win32_LogicalDisk` + `Win32_DiskDrive` + `Get-PhysicalDisk`), Native Folder Browser, Compact `1366x768` Win10 Colourful Box UI.

---

## 1. Rust Storage Engine Enhancements (`cli/`)
1. **Verified Cross-Volume Safe Moves (`move_file_safe`):** Verify copied file size matches original byte length before removing source file when moving across different drive letters (`C:\` -> `D:\`).
2. **Bucket Filtering (`--buckets Installers,Documents`):** Let both CLI (`scan`, `organize`) and GUI target specific selected buckets cleanly without touching unselected categories.
3. **Large-File & Stale Bloat Analyzer (`drivevault bloat <dir> [--min-mb N] [--json]`):** Rank heaviest files descending by byte size so users can reclaim space across any drive intentionally.
4. **Triple-Backend Archive Peeker (`7z.exe` + PowerShell `ZipFile` + `tar.exe`):** Inspect `.zip`, `.7z`, `.rar`, `.tar`, `.gz`, and `.xz` contents cleanly without extracting archives to disk.
5. **Minimal-Lock Transfer Drop Guard (`--minimal-lock`):** Optionally pause `WSearch` when elevated Admin during heavy moves and guarantee clean restoration afterward.
6. **Undo Directory Hygiene (`undo`):** Restore moved files safely and prune empty organized folders created solely by the undone run.

---

## 2. Flask Desktop Service Enhancements (`gui/`)
1. **Native Windows Folder Browser (`/api/browse`):** Spawn isolated short-lived `tkinter.filedialog` child process so users can pick any folder visually without manual typing.
2. **Large Bloat Scan (`/api/bloat`) & Archive Inspector (`/api/peek`):** Query top space-hog files and peek archive entry trees right inside modals.
3. **Self-Contained Visual HTML Storage Report (`/api/report/download`):** Export a standalone HTML report summarizing mounted SMART drive health, bucket byte breakdown, `_REVIEW_QUEUE` items, and duplicate SHA-256 groups.
4. **Undo Ledger Preview (`/api/ledgers/inspect`) & Selective Bucket Organize (`/api/organize`):** Inspect exact file moves before clicking Undo, and pass bucket checkboxes directly to `drivevault organize --buckets`.

---

## 3. Win10 Colourful Box UI & Accessibility Polish (`templates/`, `static/`)
1. **Compact Visual Breakdown Strip & Quick Folders:** Proportional Win10 category bar + clickable drive chips + `Downloads` / `Desktop` / `Browse...` helpers.
2. **Inline Archive Peek & Bloat Tab:** Inspect archive contents directly from table rows and switch seamlessly between `Planned`, `_REVIEW_QUEUE`, `Duplicates (SHA-256)`, and `Large Files`.
3. **WCAG Keyboard & Visual Baseline:** `100dvh`, `tabular-nums`, `prefers-reduced-motion`, modal focus restoration, `aria-selected` tabs, `Escape` / `/` shortcuts, zero native alerts.
