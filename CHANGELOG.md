# Changelog

## [1.1.0] - 2026-12-14
### Added
- Large-file bloat scanner (`drivevault bloat <dir> --min-mb N --json` and GUI `/api/bloat` + Large Bloat tab).
- Selective category bucket filtering (`--buckets A,B` in CLI `scan`/`organize` and GUI).
- Cross-volume byte-size integrity verification in `move_file_safe` and automatic empty folder pruning in `undo`.
- Triple archive peeker (`7z.exe`, PowerShell `ZipFile`, native Windows `tar.exe`).
- Native Windows folder browser (`/api/browse`), visual proportional category breakdown bar, inline archive Peek button, Ledger inspector, and downloadable standalone HTML Audit Report (`/api/report/download`).

## [1.0.0] - 2026-12-14
- Initial release of universal pure-`std` Rust CLI (`drivevault.exe`) + Win10 Colourful Box Flask GUI (`DriveVault_GUI.exe`) + GitHub CI/Release workflows.
