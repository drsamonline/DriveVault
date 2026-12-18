# Audit — DriveVault Smart Rescue

**Repository:** https://github.com/drsamonline/DriveVault
**Audit date:** 2026-12-18
**Version audited:** 1.1.0
**Auditor:** static analysis + test execution where the toolchain allowed

## How this audit was run

| Check | Tool | Result |
| --- | --- | --- |
| Repository cloned from GitHub and compared with the delivered archive | `git clone` | matches |
| All JSON config and data files parsed | `python json.load` | all files parsed, 0 invalid |
| Python byte-compiled | `python -m py_compile` | no syntax errors |
| Python linted | `ruff check` (default rules) | clean after autofix |
| Python test suite | `pytest gui/tests` | 1 passed |
| Workflow YAML parsed | `yaml.safe_load` | all workflows valid |
| Repository's own doc guard | `docs/check_docs.py` | passes |
| Rust compiled / tested | `cargo test` | **not run** |
| .NET compiled / tested | `dotnet build` / `dotnet test` | **not run** |

### What could not be verified here, and why

The audit ran on Linux with no Rust toolchain, no .NET SDK and no C compiler, and the
sandbox cannot reach `static.rust-lang.org` or `dot.net`. So:

- **No `cargo build`, `cargo test`, `cargo clippy` or `dotnet build` was executed.** Any statement
  below about Rust or C# behaviour comes from reading the code, not from running it.
- **No Windows behaviour was observed.** WPF windows, `winpeshl.ini`, registry writes, WMI
  queries and `winget`/`officec2rclient` interactions are all outside what this environment can run.
- The first GitHub Actions run on `windows-latest` is the real proof for anything compiled.

Where a claim rests on reading code rather than running it, the finding says so.

## Verified findings

- `python -m pytest gui/tests` — **1 passed**.
- `python docs/check_docs.py` — 14 required files present, every link resolves.
- `ruff check` — 12 findings; one was a real (if harmless) defect: `import os` in `gui/app.py`
  was unused. Autofixed with the rest; suite still green.
- `scripts/build_release.ps1` carried the same hardcoded `G:\Users\Admin` and
  `C:\Tools\llvm-mingw` paths as its siblings. Replaced with portable detection.
- The service layer is careful where it matters: `subprocess.run` with an argv list, no shell,
  `check=False` explicit, a 60 s timeout, `CREATE_NO_WINDOW` on Windows, and typed exceptions for
  `OSError` and `TimeoutExpired`. Bucket names are validated against `^[A-Za-z0-9_]+$` before
  being passed to the CLI, which is the correct place to enforce it.

## Observations from reading the code

- **This tool moves and deletes files, and its safety rests on the CLI honouring `--apply`.**
  The GUI never passes it unless the user asked; the dry-run default is the right design.
- **5 Rust test functions** under `cli/`. For an organiser with `organize`, `undo`, `dupes`,
  `bloat` and cross-volume copy integrity checks, that is the thinnest coverage in the fleet
  relative to blast radius.
- The undo ledger is the recovery mechanism of last resort. If a move succeeds but the ledger
  write fails, the file has moved with no record — worth checking whether the ledger is written
  before or after the move, and whether a partial ledger is detectable.
- Archive peeking shells out to `7z.exe`, PowerShell `ZipFile` or `tar.exe` in that order. Good
  fallback design; the failure path when none exist should be a clear message, not a silent skip.

## Risks worth tracking

1. **Data loss on a user's only copy of a file.** Every safety property here is a promise
   about a destructive operation. This deserves the strongest test suite in the portfolio, and
   currently has among the weakest.
2. **Cross-volume moves on removable media.** A USB stick pulled mid-copy is a realistic
   scenario; the integrity check helps, but the behaviour on a yanked drive should be documented.
3. **Bloat and dupe reports are read-only**, which is correct — keep it that way. Any future
   "delete duplicates" feature needs a separate, explicit confirmation path.

## Changed in this pass

- Import order modernised and the unused `os` import removed in `gui/`.
- `scripts/build_release.ps1`: hardcoded toolchain paths replaced with portable detection.
- Added `docs/AUDIT.md` and `docs/PLAN.md`.

## Not verified — test these on Windows

1. `cargo test` and clippy on Windows.
2. `organize --apply` on a scratch folder with a nested tree, then `undo`, and confirm the tree
   is byte-identical to before (compare SHA-256 manifests).
3. Pull a USB drive mid-copy and observe what the ledger and the CLI report.
4. `peek` on a `.rar` and a `.7z` on a machine with and without `7z.exe`.

