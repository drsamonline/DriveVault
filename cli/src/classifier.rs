use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileBucket {
    Installers,
    Documents,
    Archives,
    Media,
    CodeAndScripts,
    DiskImages,
    ReviewQueue,
}

impl FileBucket {
    pub fn folder_name(&self) -> &'static str {
        match self {
            Self::Installers => "Installers",
            Self::Documents => "Documents",
            Self::Archives => "Archives",
            Self::Media => "Media",
            Self::CodeAndScripts => "Code_And_Scripts",
            Self::DiskImages => "Disk_Images",
            Self::ReviewQueue => "_REVIEW_QUEUE",
        }
    }
}

const PROTECTED_SEGMENTS: &[&str] = &[
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "appdata",
    "$recycle.bin",
    "system volume information",
    ".git",
    "node_modules",
    "target",
    ".venv",
    "_review_queue",
];

pub fn is_protected_path(path: &Path, user_excludes: &[String]) -> bool {
    for comp in path.components() {
        let seg = comp.as_os_str().to_string_lossy().to_ascii_lowercase();
        if PROTECTED_SEGMENTS.iter().any(|p| *p == seg) {
            return true;
        }
        if user_excludes.iter().any(|ex| !ex.is_empty() && seg == ex.to_ascii_lowercase()) {
            return true;
        }
    }
    false
}

pub fn is_archive_ext(ext: &str) -> bool {
    matches!(ext.to_ascii_lowercase().as_str(), "zip" | "7z" | "rar" | "tar" | "gz" | "xz")
}

pub fn classify_extension(ext: &str) -> (FileBucket, String) {
    let lower = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let bucket = match lower.as_str() {
        "exe" | "msi" | "msix" | "appx" | "cab" => FileBucket::Installers,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "rtf" | "csv" | "epub" | "djvu" | "odt" => FileBucket::Documents,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "mp3" | "wav" | "flac" | "mp4" | "mkv" | "avi" | "mov" => FileBucket::Media,
        "ps1" | "bat" | "cmd" | "py" | "rs" | "js" | "ts" | "html" | "css" | "json" | "toml" | "yaml" | "yml" | "sql" | "sh" | "reg" => FileBucket::CodeAndScripts,
        "iso" | "img" | "vhd" | "vhdx" => FileBucket::DiskImages,
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" => FileBucket::Archives,
        "" => return (FileBucket::ReviewQueue, "No file extension -> _REVIEW_QUEUE".into()),
        other => return (FileBucket::ReviewQueue, format!("Unknown extension '.{other}' -> _REVIEW_QUEUE")),
    };
    (bucket, format!("Extension .{lower} -> {}", bucket.folder_name()))
}

pub fn classify_archive_entries(entries: &[String], ext: &str) -> (FileBucket, String) {
    if entries.is_empty() {
        return (FileBucket::Archives, format!("Archive .{ext} -> Archives (uninspected/empty)"));
    }
    let mut installers = 0usize;
    let mut docs = 0usize;
    let mut media = 0usize;
    let mut code = 0usize;
    for entry in entries {
        let Some(e) = Path::new(entry).extension().and_then(|s| s.to_str()) else { continue };
        match classify_extension(e).0 {
            FileBucket::Installers => installers += 1,
            FileBucket::Documents => docs += 1,
            FileBucket::Media => media += 1,
            FileBucket::CodeAndScripts => code += 1,
            _ => {}
        }
    }
    if installers > 0 {
        return (FileBucket::Installers, format!("Archive contains setup binary ({installers} match) -> Installers"));
    }
    if docs >= media && docs >= code && docs > 0 {
        return (FileBucket::Documents, format!("Archive contains documents ({docs} match) -> Documents"));
    }
    if media > code && media > 0 {
        return (FileBucket::Media, format!("Archive contains media ({media} match) -> Media"));
    }
    if code > 0 {
        return (FileBucket::CodeAndScripts, format!("Archive contains scripts/code ({code} match) -> Code_And_Scripts"));
    }
    (FileBucket::Archives, format!("Mixed/generic archive .{ext} -> Archives"))
}
