#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeHealth {
    pub drive_letter: String,
    pub label: String,
    pub file_system: String,
    pub media_type: String,
    pub size_gb: u64,
    pub free_gb: u64,
    pub health_status: String,
    pub temp_c: Option<u32>,
    pub wear_pct: Option<u32>,
    pub read_errors: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanItem {
    pub src: String,
    pub dst: String,
    pub bucket: String,
    pub reason: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DupeGroup {
    pub sha256: String,
    pub size_bytes: u64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ExecOutput {
    pub fn ok(stdout: impl Into<String>) -> Self {
        Self {
            exit_code: 0,
            stdout: stdout.into(),
            stderr: String::new(),
        }
    }
}

pub fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
