import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from app import create_app


class FakeDriveVaultRunner:
    def __init__(self):
        self.calls = []

    def run_json(self, args):
        self.calls.append(list(args))
        if args[0] == "volumes":
            return 0, [
                {
                    "drive_letter": "C",
                    "label": "OS",
                    "file_system": "NTFS",
                    "media_type": "SSD",
                    "size_gb": 500,
                    "free_gb": 220,
                    "health_status": "Healthy",
                    "temp_c": 37,
                    "wear_pct": 5,
                    "read_errors": 0,
                }
            ]
        if args[0] == "scan":
            return 0, {
                "root": args[1],
                "total_files": 2,
                "total_bytes": 4608,
                "bucket_counts": {"Documents": 1, "_REVIEW_QUEUE": 1},
                "bucket_bytes": {"Documents": 4096, "_REVIEW_QUEUE": 512},
                "items": [
                    {
                        "src": r"D:\Downloads\bill.pdf",
                        "dst": r"D:\Downloads\Organized\Documents\bill.pdf",
                        "bucket": "Documents",
                        "reason": "Extension .pdf -> Documents",
                        "size_bytes": 4096,
                    },
                    {
                        "src": r"D:\Downloads\raw.qzx",
                        "dst": r"D:\Downloads\Organized\_REVIEW_QUEUE\raw.qzx",
                        "bucket": "_REVIEW_QUEUE",
                        "reason": "Unknown extension .qzx -> _REVIEW_QUEUE",
                        "size_bytes": 512,
                    },
                ],
            }
        if args[0] == "dupes":
            return 0, [{"sha256": "abcd1234", "size_bytes": 1024, "files": [r"D:\a.txt", r"D:\b.txt"]}]
        if args[0] == "bloat":
            return 0, [{"path": r"D:\Downloads\iso_backup.iso", "size_bytes": 4_294_967_296}]
        if args[0] == "doctor":
            return 0, {"version": "1.1.0", "powershell": True, "seven_zip": True}
        return 0, {}

    def run_text(self, args):
        self.calls.append(list(args))
        return 0, "OK"


def test_drivevault_gui_endpoints_volumes_scan_bloat_report_and_organize():
    runner = FakeDriveVaultRunner()
    app = create_app(runner=runner)
    client = app.test_client()

    home = client.get("/")
    assert home.status_code == 200
    assert b"DriveVault" in home.data

    vols = client.get("/api/volumes")
    assert vols.status_code == 200
    assert vols.get_json()["volumes"][0]["drive_letter"] == "C"

    bloat = client.post("/api/bloat", json={"root": r"D:\Downloads", "min_mb": 25})
    assert bloat.status_code == 200
    assert len(bloat.get_json()["files"]) == 1

    org = client.post("/api/organize", json={"root": r"D:\Downloads", "buckets": ["Documents"], "apply": False})
    assert org.status_code == 200
    assert ["organize", r"D:\Downloads", "--buckets", "Documents"] in runner.calls

    rpt = client.post("/api/report/download", json={"root": r"D:\Downloads"})
    assert rpt.status_code == 200
    assert b"DriveVault Smart Rescue" in rpt.data

    bad = client.post("/api/scan", json={"root": ""})
    assert bad.status_code == 400
