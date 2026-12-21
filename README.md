
<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="DriveVault: Universal Offline Multi-Drive Organizer, Archive Peeker, SHA-256 Deduplicator &amp; Large Bloat Auditor Auto-discovers every fixed &amp; removable Windows volume (C:\ - Z:\), explains every file routing decision, peeks inside archives (.zip, .7z, .rar, .tar), finds exact SHA-256 duplicates &amp; large bloat files, and writes byte-verified reversible Undo Ledgers" width="100%">
</p>
<!-- visual:end -->
<div align="center">

<h1>DriveVault Smart Rescue</h1>

<p><strong>Universal Offline Multi-Drive Organizer, Archive Peeker, SHA-256 Deduplicator &amp; Large Bloat Auditor</strong><br />
Auto-discovers every fixed &amp; removable Windows volume (<code>C:\</code>–<code>Z:\</code>), explains every file routing decision, peeks inside archives (<code>.zip</code>, <code>.7z</code>, <code>.rar</code>, <code>.tar</code>), finds exact SHA-256 duplicates &amp; large bloat files, and writes byte-verified reversible Undo Ledgers.</p>

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D7?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Rust-CLI%20(0%20Crates)-CE422B?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Zero Dependencies" />
  <img src="https://img.shields.io/badge/Python-Flask%203.x%20GUI-008272?style=for-the-badge&logo=flask&logoColor=white" alt="Flask GUI" />
  <img src="https://img.shields.io/badge/Dedupe-FIPS%20SHA--256-744DA9?style=for-the-badge" alt="SHA-256" />
  <img src="https://img.shields.io/badge/License-MIT-CA5010?style=for-the-badge" alt="MIT License" />
</p>

</div>

---

## Core Capabilities

- **Universal Multi-Drive & SMART Auditor (`drivevault volumes`):** Discovers every mounted fixed & removable volume via `Win32_LogicalDisk` + `Win32_DiskDrive` + `Get-PhysicalDisk` (`SSD` / `HDD` / `USB`, free space, health status, wear, temperature, read errors) without hardcoded drive letters.
- **Selective Dry-Run Planner & Undoable Router (`scan` / `organize` / `undo`):** Never moves files unless `--apply` is specified; supports `--buckets` selection and `--exclude` folder skips; checks cross-volume copy integrity before removing sources; prunes empty organized subfolders cleanly on `undo`; routes unknowns to `_REVIEW_QUEUE`.
- **Triple-Backend Archive Peeker (`peek` & automatic during `scan`):** Inspects `.zip`, `.7z`, `.rar`, `.tar`, `.gz`, `.xz` headers read-only using `7z.exe`, PowerShell `ZipFile`, or native Windows `tar.exe` before categorizing.
- **FIPS 180-4 SHA-256 Deduplicator & Large Bloat Analyzer (`dupes` & `bloat`):** Finds byte-identical duplicates and top space consumers descending read-only with zero auto-deletion.
- **Zero-Console Desktop GUI (`DriveVault_GUI.exe`):** Win10 Colourful Box interface with native `Browse...` folder dialog, clickable drive chips & Quick Library shortcuts, category breakdown visual bar, inline archive Peek preview, Undo Ledger inspector, and standalone **HTML Storage Audit Report** export.

---

## CLI Quick Reference

```powershell
drivevault volumes --json                              # Live all-drive SMART health inventory
drivevault scan D:\Downloads --buckets Documents --json
drivevault organize D:\Downloads --apply               # Verified move + undo_ledger.json/.csv
drivevault bloat D:\ --min-mb 50 --json                # Top space-hogging files descending
drivevault dupes D:\Documents --json                   # Read-only SHA-256 duplicate groups
drivevault peek archive.zip --json                     # Read-only inner file listing
drivevault undo %LOCALAPPDATA%\DriveVault\Ledgers\Run_123456\undo_ledger.json
drivevault doctor --json
```

---

## Policies & Docs
- [Exhaustive Enhancement Plan](docs/ENHANCEMENT_PLAN.md)
- [Privacy Policy](PRIVACY.md)
- [Security & Safety Policy](SECURITY.md)
- [Contributing Guide](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)
- [MIT License](LICENSE)