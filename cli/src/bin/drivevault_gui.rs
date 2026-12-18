#![windows_subsystem = "windows"]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn resolve_gui_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?;
    let candidates = [
        exe_dir.to_path_buf(),
        exe_dir.join("gui"),
        exe_dir.parent().map(|p| p.join("gui")).unwrap_or_default(),
    ];
    candidates.into_iter().find(|dir| dir.join("launch_gui.py").is_file())
}

fn find_python_gui(gui_dir: &Path) -> PathBuf {
    let local_pythonw = gui_dir.join(".venv").join("Scripts").join("pythonw.exe");
    if local_pythonw.is_file() {
        return local_pythonw;
    }
    let local_python = gui_dir.join(".venv").join("Scripts").join("python.exe");
    if local_python.is_file() {
        return local_python;
    }
    PathBuf::from("pythonw.exe")
}

fn main() {
    let Some(gui_dir) = resolve_gui_dir() else { return };
    let python = find_python_gui(&gui_dir);
    let mut cmd = Command::new(&python);
    cmd.arg(gui_dir.join("launch_gui.py"))
        .current_dir(&gui_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.spawn();
}
