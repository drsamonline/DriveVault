from __future__ import annotations

import os
import shutil
import socket
import subprocess
import sys
import threading
import webbrowser
from pathlib import Path

from werkzeug.serving import make_server

from app import create_app

DEFAULT_HOST = "127.0.0.1"
DEFAULT_PORT = 5895
_CREATE_NO_WINDOW = 0x08000000 if sys.platform == "win32" else 0


def pick_free_port(host: str, preferred: int) -> int:
    for port in range(preferred, preferred + 20):
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
            if sock.connect_ex((host, port)) != 0:
                return port
    return preferred


def find_chromium_app_browser() -> str | None:
    candidates = [
        Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"))
        / "Microsoft" / "Edge" / "Application" / "msedge.exe",
        Path(os.environ.get("ProgramFiles", r"C:\Program Files"))
        / "Microsoft" / "Edge" / "Application" / "msedge.exe",
        Path(os.environ.get("ProgramFiles", r"C:\Program Files"))
        / "Google" / "Chrome" / "Application" / "chrome.exe",
    ]
    for c in candidates:
        if c.is_file():
            return str(c)
    return shutil.which("msedge") or shutil.which("chrome")


def open_app_window(url: str) -> None:
    browser = find_chromium_app_browser()
    if browser:
        try:
            subprocess.Popen(
                [browser, f"--app={url}", "--window-size=1320,760"],
                creationflags=_CREATE_NO_WINDOW,
            )
            return
        except OSError:
            pass
    webbrowser.open(url)


def main() -> None:
    port = pick_free_port(DEFAULT_HOST, DEFAULT_PORT)
    url = f"http://{DEFAULT_HOST}:{port}/"
    app = create_app()
    server = make_server(DEFAULT_HOST, port, app, threaded=True)
    threading.Timer(0.45, lambda: open_app_window(url)).start()
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        server.shutdown()


if __name__ == "__main__":
    main()
