from __future__ import annotations

import html
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

_CREATE_NO_WINDOW = 0x08000000 if sys.platform == "win32" else 0
_SAFE_BUCKET_RE = re.compile(r"^[A-Za-z0-9_]+$")


def resolve_drivevault_binary(explicit: str | None = None) -> str:
    if explicit:
        return explicit
    here = Path(__file__).resolve().parent
    candidates = [
        here / "drivevault.exe",
        here.parent / "cli" / "drivevault.exe",
        here.parent / "cli" / "target" / "x86_64-pc-windows-gnullvm" / "release" / "drivevault.exe",
        Path.home() / ".local" / "bin" / "drivevault.exe",
    ]
    for path in candidates:
        if path.is_file():
            return str(path)
    return "drivevault.exe"


def is_safe_path_arg(value: str) -> bool:
    cleaned = value.strip()
    return bool(cleaned) and "\0" not in cleaned and "\n" not in cleaned and "\r" not in cleaned


def clean_buckets_arg(raw: Any) -> str | None:
    if not isinstance(raw, list):
        return None
    clean = [str(b).strip() for b in raw if _SAFE_BUCKET_RE.match(str(b).strip())]
    return ",".join(clean) if clean else None


class DriveVaultRunner:
    def __init__(self, exe_path: str | None = None) -> None:
        self.exe_path = resolve_drivevault_binary(exe_path)

    def _run_raw(self, args: list[str]) -> tuple[int, str, str]:
        try:
            proc = subprocess.run(
                [self.exe_path, *args],
                capture_output=True,
                text=True,
                timeout=60,
                check=False,
                creationflags=_CREATE_NO_WINDOW,
            )
            return proc.returncode, proc.stdout, proc.stderr
        except OSError as exc:
            return 1, "", f"Failed launching {self.exe_path}: {exc}"
        except subprocess.TimeoutExpired:
            return 1, "", "Command timed out after 60s"

    def run_json(self, args: list[str]) -> tuple[int, Any]:
        code, stdout, stderr = self._run_raw([*args, "--json"])
        if not stdout.strip():
            return code, {"error": stderr.strip() or "Empty CLI JSON output"}
        try:
            return code, json.loads(stdout)
        except json.JSONDecodeError as exc:
            return 1, {"error": f"Invalid JSON from CLI: {exc}"}

    def run_text(self, args: list[str]) -> tuple[int, str]:
        code, stdout, stderr = self._run_raw(args)
        combined = "\n".join(p for p in (stdout.strip(), stderr.strip()) if p)
        return code, combined or ("OK" if code == 0 else f"Exit {code}")


def pick_folder_dialog() -> str | None:
    py = sys.executable.replace("pythonw.exe", "python.exe")
    snippet = (
        "import tkinter as tk, tkinter.filedialog as fd; "
        "r = tk.Tk(); r.withdraw(); r.attributes('-topmost', True); "
        "p = fd.askdirectory(title='Select Drive or Folder to Scan'); "
        "print(p or '')"
    )
    try:
        proc = subprocess.run(
            [py, "-c", snippet],
            capture_output=True,
            text=True,
            timeout=120,
            check=False,
            creationflags=_CREATE_NO_WINDOW,
        )
        chosen = proc.stdout.strip()
        return chosen or None
    except (OSError, subprocess.TimeoutExpired):
        return None


def list_undo_ledgers() -> list[dict[str, str]]:
    local_app = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    root = Path(local_app) / "DriveVault" / "Ledgers"
    if not root.is_dir():
        return []
    items: list[dict[str, str]] = []
    for run_dir in sorted(root.iterdir(), reverse=True):
        ledger = run_dir / "undo_ledger.json"
        if ledger.is_file():
            items.append({"name": run_dir.name, "path": str(ledger)})
    return items[:12]


def read_ledger_entries(ledger_path: str) -> list[dict[str, Any]]:
    if not is_safe_path_arg(ledger_path):
        return []
    p = Path(ledger_path).resolve()
    if p.name.lower() != "undo_ledger.json" or not p.is_file():
        return []
    try:
        data = json.loads(p.read_text(encoding="utf-8"))
        return data if isinstance(data, list) else []
    except (OSError, json.JSONDecodeError):
        return []


def render_storage_html_report(volumes: list[dict[str, Any]], plan: dict[str, Any]) -> str:
    vol_rows = "".join(
        f"<tr><td>{html.escape(str(v.get('drive_letter', '')))}:\\</td>"
        f"<td>{html.escape(str(v.get('label', '')))}</td>"
        f"<td>{html.escape(str(v.get('media_type', '')))}</td>"
        f"<td>{int(v.get('free_gb', 0))} / {int(v.get('size_gb', 0))} GB</td>"
        f"<td>{html.escape(str(v.get('health_status', '')))}</td></tr>"
        for v in volumes
    )
    counts = plan.get("bucket_counts") or {}
    bucket_rows = "".join(
        f"<tr><td>{html.escape(str(k))}</td><td>{int(v)}</td></tr>"
        for k, v in counts.items()
    )
    return (
        "<!DOCTYPE html><html lang='en'><head><meta charset='UTF-8'>"
        "<title>DriveVault Storage Report</title>"
        "<style>body{font-family:Segoe UI,sans-serif;max-width:960px;margin:24px auto;padding:0 16px;color:#161f2c}"
        "table{width:100%;border-collapse:collapse;margin:14px 0}th,td{border:1px solid #d4dce7;padding:8px;text-align:left}"
        "th{background:#f5f7fb}</style></head><body>"
        "<h1>DriveVault Smart Rescue — Storage Audit Report</h1>"
        f"<p><strong>Scan Root:</strong> {html.escape(str(plan.get('root', 'N/A')))} &bull; "
        f"<strong>Planned Files:</strong> {int(plan.get('total_files', 0))}</p>"
        "<h2>Mounted Volumes &amp; Health</h2><table><thead><tr><th>Drive</th><th>Label</th><th>Media</th><th>Free / Total</th><th>Health</th></tr></thead>"
        f"<tbody>{vol_rows or '<tr><td colspan=5>None</td></tr>'}</tbody></table>"
        "<h2>Category Distribution</h2><table><thead><tr><th>Bucket</th><th>File Count</th></tr></thead>"
        f"<tbody>{bucket_rows or '<tr><td colspan=2>No scan executed</td></tr>'}</tbody></table>"
        "</body></html>"
    )
