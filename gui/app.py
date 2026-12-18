from __future__ import annotations

import os
from pathlib import Path
from typing import Any

from flask import Flask, Response, jsonify, render_template, request

from drivevault_service import (
    DriveVaultRunner,
    clean_buckets_arg,
    is_safe_path_arg,
    list_undo_ledgers,
    pick_folder_dialog,
    read_ledger_entries,
    render_storage_html_report,
)


def create_app(runner: Any | None = None, exe_path: str | None = None) -> Flask:
    app = Flask(__name__, template_folder="templates", static_folder="static")
    svc = runner or DriveVaultRunner(exe_path)

    @app.after_request
    def _no_cache(resp: Response) -> Response:
        if request.path.startswith("/api/"):
            resp.headers["Cache-Control"] = "no-store"
        return resp

    @app.get("/")
    def index():
        return render_template("index.html")

    @app.get("/api/volumes")
    def api_volumes():
        code, vols = svc.run_json(["volumes"])
        vol_list = vols if isinstance(vols, list) else []
        return jsonify({"exit_code": code, "volumes": vol_list}), (200 if code == 0 else 400)

    @app.get("/api/doctor")
    def api_doctor():
        code, data = svc.run_json(["doctor"])
        return jsonify({"exit_code": code, "data": data})

    @app.get("/api/quick-paths")
    def api_quick_paths():
        home = Path.home()
        candidates = [home / "Downloads", home / "Desktop", home / "Documents"]
        paths = [str(p) for p in candidates if p.is_dir()]
        return jsonify({"paths": paths})

    @app.post("/api/browse")
    def api_browse():
        chosen = pick_folder_dialog()
        return jsonify({"path": chosen or ""})

    @app.post("/api/scan")
    def api_scan():
        payload = request.get_json(silent=True) or {}
        root = str(payload.get("root", "")).strip()
        dest = str(payload.get("dest", "")).strip()
        exclude = str(payload.get("exclude", "")).strip()
        buckets = clean_buckets_arg(payload.get("buckets"))
        if not is_safe_path_arg(root):
            return jsonify({"error": "Valid folder path 'root' is required."}), 400
        args = ["scan", root]
        if dest and is_safe_path_arg(dest):
            args.extend(["--dest", dest])
        if exclude and is_safe_path_arg(exclude):
            args.extend(["--exclude", exclude])
        if buckets:
            args.extend(["--buckets", buckets])
        code, plan = svc.run_json(args)
        return jsonify({"exit_code": code, "plan": plan}), (200 if code == 0 else 400)

    @app.post("/api/organize")
    def api_organize():
        payload = request.get_json(silent=True) or {}
        root = str(payload.get("root", "")).strip()
        dest = str(payload.get("dest", "")).strip()
        exclude = str(payload.get("exclude", "")).strip()
        buckets = clean_buckets_arg(payload.get("buckets"))
        apply = bool(payload.get("apply", False))
        if not is_safe_path_arg(root):
            return jsonify({"error": "Valid folder path 'root' is required."}), 400
        args = ["organize", root]
        if dest and is_safe_path_arg(dest):
            args.extend(["--dest", dest])
        if exclude and is_safe_path_arg(exclude):
            args.extend(["--exclude", exclude])
        if buckets:
            args.extend(["--buckets", buckets])
        if apply:
            args.append("--apply")
        code, output = svc.run_text(args)
        return jsonify({"exit_code": code, "apply": apply, "output": output}), (200 if code == 0 else 400)

    @app.post("/api/dupes")
    def api_dupes():
        payload = request.get_json(silent=True) or {}
        root = str(payload.get("root", "")).strip()
        if not is_safe_path_arg(root):
            return jsonify({"error": "Valid folder path 'root' is required."}), 400
        code, groups = svc.run_json(["dupes", root])
        group_list = groups if isinstance(groups, list) else []
        return jsonify({"exit_code": code, "groups": group_list}), (200 if code == 0 else 400)

    @app.post("/api/bloat")
    def api_bloat():
        payload = request.get_json(silent=True) or {}
        root = str(payload.get("root", "")).strip()
        try:
            min_mb = max(1, int(payload.get("min_mb", 50)))
        except (TypeError, ValueError):
            min_mb = 50
        if not is_safe_path_arg(root):
            return jsonify({"error": "Valid folder path 'root' is required."}), 400
        code, files = svc.run_json(["bloat", root, "--min-mb", str(min_mb)])
        file_list = files if isinstance(files, list) else []
        return jsonify({"exit_code": code, "min_mb": min_mb, "files": file_list}), (200 if code == 0 else 400)

    @app.post("/api/peek")
    def api_peek():
        payload = request.get_json(silent=True) or {}
        path = str(payload.get("path", "")).strip()
        if not is_safe_path_arg(path):
            return jsonify({"error": "Valid archive path is required."}), 400
        code, data = svc.run_json(["peek", path])
        return jsonify({"exit_code": code, "archive": data}), (200 if code == 0 else 400)

    @app.get("/api/ledgers")
    def api_ledgers():
        return jsonify({"ledgers": list_undo_ledgers()})

    @app.post("/api/ledgers/inspect")
    def api_ledgers_inspect():
        payload = request.get_json(silent=True) or {}
        ledger_path = str(payload.get("ledger_path", "")).strip()
        entries = read_ledger_entries(ledger_path)
        return jsonify({"ledger_path": ledger_path, "entries": entries})

    @app.post("/api/undo")
    def api_undo():
        payload = request.get_json(silent=True) or {}
        ledger_path = str(payload.get("ledger_path", "")).strip()
        if not is_safe_path_arg(ledger_path):
            return jsonify({"error": "Valid undo_ledger.json path is required."}), 400
        code, output = svc.run_text(["undo", ledger_path])
        return jsonify({"exit_code": code, "output": output}), (200 if code == 0 else 400)

    @app.post("/api/report/download")
    def api_report_download():
        payload = request.get_json(silent=True) or {}
        root = str(payload.get("root", "")).strip()
        _, vols = svc.run_json(["volumes"])
        vol_list = vols if isinstance(vols, list) else []
        plan: dict[str, Any] = {}
        if is_safe_path_arg(root):
            _, scanned = svc.run_json(["scan", root])
            if isinstance(scanned, dict):
                plan = scanned
        html_doc = render_storage_html_report(vol_list, plan)
        return Response(
            html_doc,
            mimetype="text/html",
            headers={"Content-Disposition": "attachment; filename=DriveVault_Storage_Report.html"},
        )

    return app
