use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Help,
    Version,
    Volumes { json: bool },
    Scan { root: String, dest: Option<String>, exclude: Vec<String>, buckets: Vec<String>, json: bool },
    Organize { root: String, dest: Option<String>, ledger_dir: Option<String>, exclude: Vec<String>, buckets: Vec<String>, apply: bool },
    Dupes { root: String, json: bool },
    Bloat { root: String, min_mb: u64, json: bool },
    Peek { path: String, json: bool },
    Undo { ledger_path: String },
    Doctor { json: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingOperand(String),
    InvalidFlag(String),
    UnknownCommand(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOperand(m) => write!(f, "Missing operand: {m}"),
            Self::InvalidFlag(fl) => write!(f, "Unknown flag: {fl}"),
            Self::UnknownCommand(c) => write!(f, "Unknown command '{c}'. Run `drivevault --help`."),
        }
    }
}

fn clean_tok(raw: &str) -> Result<String, CliError> {
    let t = raw.trim();
    if t.is_empty() || t.contains(['\0', '\r', '\n']) {
        return Err(CliError::MissingOperand("empty or control-char argument".into()));
    }
    Ok(t.to_string())
}

fn parse_csv_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn has_json(args: &[String]) -> Result<bool, CliError> {
    let mut json = false;
    for a in args {
        if a == "--json" {
            json = true;
        } else {
            return Err(CliError::InvalidFlag(a.into()));
        }
    }
    Ok(json)
}

pub fn parse_args(args: &[String]) -> Result<Action, CliError> {
    let Some(cmd) = args.first() else { return Ok(Action::Help) };
    let rest = &args[1..];
    match cmd.to_ascii_lowercase().as_str() {
        "-h" | "--help" | "help" => Ok(Action::Help),
        "-v" | "--version" | "version" => Ok(Action::Version),
        "volumes" => Ok(Action::Volumes { json: has_json(rest)? }),
        "scan" => parse_scan(rest),
        "organize" => parse_organize(rest),
        "dupes" => parse_dupes(rest),
        "bloat" => parse_bloat(rest),
        "peek" => parse_peek(rest),
        "undo" => parse_undo(rest),
        "doctor" => Ok(Action::Doctor { json: has_json(rest)? }),
        other => Err(CliError::UnknownCommand(other.into())),
    }
}

fn parse_scan(args: &[String]) -> Result<Action, CliError> {
    let (mut root, mut dest, mut exclude, mut buckets, mut json) = (None, None, Vec::new(), Vec::new(), false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--dest" => { i += 1; dest = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?)?); }
            "--exclude" => { i += 1; exclude.extend(parse_csv_list(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--exclude <names>".into()))?)?)); }
            "--buckets" => { i += 1; buckets.extend(parse_csv_list(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--buckets <names>".into()))?)?)); }
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => root = Some(clean_tok(val)?),
        }
        i += 1;
    }
    Ok(Action::Scan {
        root: root.ok_or_else(|| CliError::MissingOperand("scan <folder>".into()))?,
        dest,
        exclude,
        buckets,
        json,
    })
}

fn parse_organize(args: &[String]) -> Result<Action, CliError> {
    let (mut root, mut dest, mut ledger_dir, mut exclude, mut buckets, mut apply) =
        (None, None, None, Vec::new(), Vec::new(), false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--apply" => apply = true,
            "--dry-run" => apply = false,
            "--dest" => { i += 1; dest = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?)?); }
            "--ledger-dir" => { i += 1; ledger_dir = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--ledger-dir <dir>".into()))?)?); }
            "--exclude" => { i += 1; exclude.extend(parse_csv_list(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--exclude <names>".into()))?)?)); }
            "--buckets" => { i += 1; buckets.extend(parse_csv_list(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--buckets <names>".into()))?)?)); }
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => root = Some(clean_tok(val)?),
        }
        i += 1;
    }
    Ok(Action::Organize {
        root: root.ok_or_else(|| CliError::MissingOperand("organize <folder>".into()))?,
        dest,
        ledger_dir,
        exclude,
        buckets,
        apply,
    })
}

fn parse_dupes(args: &[String]) -> Result<Action, CliError> {
    let (mut root, mut json) = (None, false);
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            f if f.starts_with('-') => return Err(CliError::InvalidFlag(f.into())),
            val => root = Some(clean_tok(val)?),
        }
    }
    Ok(Action::Dupes {
        root: root.ok_or_else(|| CliError::MissingOperand("dupes <folder>".into()))?,
        json,
    })
}

fn parse_bloat(args: &[String]) -> Result<Action, CliError> {
    let (mut root, mut min_mb, mut json) = (None, 50u64, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--min-mb" => {
                i += 1;
                let v = clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--min-mb <MB>".into()))?)?;
                min_mb = v.parse().map_err(|_| CliError::InvalidFlag(format!("invalid --min-mb value: {v}")))?;
            }
            f if f.starts_with('-') => return Err(CliError::InvalidFlag(f.into())),
            val => root = Some(clean_tok(val)?),
        }
        i += 1;
    }
    Ok(Action::Bloat {
        root: root.ok_or_else(|| CliError::MissingOperand("bloat <folder>".into()))?,
        min_mb,
        json,
    })
}

fn parse_peek(args: &[String]) -> Result<Action, CliError> {
    let (mut path, mut json) = (None, false);
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            f if f.starts_with('-') => return Err(CliError::InvalidFlag(f.into())),
            val => path = Some(clean_tok(val)?),
        }
    }
    Ok(Action::Peek {
        path: path.ok_or_else(|| CliError::MissingOperand("peek <archive>".into()))?,
        json,
    })
}

fn parse_undo(args: &[String]) -> Result<Action, CliError> {
    let mut p = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--ledger" => { i += 1; p = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--ledger <file.json>".into()))?)?); }
            f if f.starts_with('-') => return Err(CliError::InvalidFlag(f.into())),
            val => p = Some(clean_tok(val)?),
        }
        i += 1;
    }
    Ok(Action::Undo {
        ledger_path: p.ok_or_else(|| CliError::MissingOperand("undo <undo_ledger.json>".into()))?,
    })
}

pub fn help_text() -> &'static str {
    "\
DriveVault Smart Rescue (drivevault) v1.1.0 — Universal Drive Organizer, Peeker & SMART Auditor

USAGE:
  drivevault volumes [--json]                        List all mounted drives, SSD/HDD type & SMART health
  drivevault scan <dir> [--buckets A,B] [--json]     Dry-run categorization + archive peek plan
  drivevault organize <dir> [--buckets A,B] [--apply] Safe move with byte-verified copy & Undo Ledger
  drivevault dupes <dir> [--json]                    SHA-256 exact duplicate scan (read-only)
  drivevault bloat <dir> [--min-mb 50] [--json]      Find largest space-hogging files descending
  drivevault peek <archive> [--json]                 Inspect .zip/.7z/.rar/.tar contents safely
  drivevault undo <undo_ledger.json>                 Restore every moved file and prune empty folders
  drivevault doctor [--json]                         Verify PowerShell storage queries and 7z.exe
"
}
