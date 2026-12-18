from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LINK_RE = re.compile(r"\[[^\]]+\]\(([^)#?\s]+)\)")
REQUIRED_FILES = [
    "README.md",
    "LICENSE",
    "PRIVACY.md",
    "SECURITY.md",
    "CONTRIBUTING.md",
    "CHANGELOG.md",
    "cli/Cargo.toml",
    "cli/src/main.rs",
    "cli/src/bin/drivevault_gui.rs",
    "gui/app.py",
    "gui/drivevault_service.py",
    "gui/launch_gui.py",
    "gui/requirements.txt",
    "scripts/build_release.ps1",
]


def main() -> int:
    errors: list[str] = []
    for rel in REQUIRED_FILES:
        if not (ROOT / rel).exists():
            errors.append(f"Missing required file: {rel}")
    for md_path in sorted(ROOT.rglob("*.md")):
        if ".git" in md_path.parts or "target" in md_path.parts:
            continue
        text = md_path.read_text(encoding="utf-8", errors="ignore")
        for match in LINK_RE.finditer(text):
            href = match.group(1)
            if href.startswith(("http://", "https://", "mailto:")):
                continue
            target = (md_path.parent / href).resolve()
            if not target.exists():
                errors.append(f"{md_path.relative_to(ROOT)}: broken local link '{href}'")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"check_docs OK: {len(REQUIRED_FILES)} required files and all Markdown links verified.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
