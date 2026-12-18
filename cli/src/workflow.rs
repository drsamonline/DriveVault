use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::classifier::{
    classify_archive_entries, classify_extension, is_archive_ext, is_protected_path,
};
use crate::cli::{help_text, Action};
use crate::hash_sha256::sha256_file;
use crate::model::{json_escape, DupeGroup, PlanItem, VolumeHealth};
use crate::system_ops::{find_seven_zip, StorageOps};

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn execute_action(action: Action, ops: &dyn StorageOps) -> Result<i32, String> {
    match action {
        Action::Help => { println!("{}", help_text()); Ok(0) }
        Action::Version => { println!("drivevault {VERSION}"); Ok(0) }
        Action::Volumes { json } => run_volumes(ops, json),
        Action::Scan { root, dest, exclude, buckets, json } => {
            run_scan(ops, &root, dest.as_deref(), &exclude, &buckets, json)
        }
        Action::Organize { root, dest, ledger_dir, exclude, buckets, apply } => {
            run_organize(ops, &root, dest.as_deref(), ledger_dir.as_deref(), &exclude, &buckets, apply)
        }
        Action::Dupes { root, json } => run_dupes(&root, json),
        Action::Bloat { root, min_mb, json } => run_bloat(&root, min_mb, json),
        Action::Peek { path, json } => run_peek(ops, &path, json),
        Action::Undo { ledger_path } => run_undo(&ledger_path),
        Action::Doctor { json } => run_doctor(ops, json),
    }
}

fn volume_json(v: &VolumeHealth) -> String {
    let temp = v.temp_c.map(|t| t.to_string()).unwrap_or_else(|| "null".into());
    let wear = v.wear_pct.map(|w| w.to_string()).unwrap_or_else(|| "null".into());
    format!(
        concat!(
            "{{\"drive_letter\":\"{}\",\"label\":\"{}\",\"file_system\":\"{}\",",
            "\"media_type\":\"{}\",\"size_gb\":{},\"free_gb\":{},",
            "\"health_status\":\"{}\",\"temp_c\":{},\"wear_pct\":{},\"read_errors\":{}}}"
        ),
        json_escape(&v.drive_letter),
        json_escape(&v.label),
        json_escape(&v.file_system),
        json_escape(&v.media_type),
        v.size_gb,
        v.free_gb,
        json_escape(&v.health_status),
        temp,
        wear,
        v.read_errors,
    )
}

fn run_volumes(ops: &dyn StorageOps, json: bool) -> Result<i32, String> {
    let vols = ops.list_volumes()?;
    if json {
        let items: Vec<String> = vols.iter().map(volume_json).collect();
        println!("[{}]", items.join(","));
        return Ok(0);
    }
    for v in &vols {
        println!(
            "{}:\\ [{:<14}] {:<13} {:>4}/{:>4} GB free | {} | errors={}",
            v.drive_letter, v.label, v.media_type, v.free_gb, v.size_gb, v.health_status, v.read_errors
        );
    }
    Ok(0)
}

fn walk_files(base_root: &Path, dir: &Path, exclude: &[String], out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("Cannot read '{}': {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(base_root).unwrap_or(&path);
        if is_protected_path(rel, exclude) {
            continue;
        }
        if path.is_dir() {
            let _ = walk_files(base_root, &path, exclude, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

pub fn build_plan(
    ops: &dyn StorageOps,
    root: &Path,
    dest: &Path,
    exclude: &[String],
    bucket_filter: &[String],
) -> Result<Vec<PlanItem>, String> {
    if !root.is_dir() {
        return Err(format!("Scan root '{}' is not an existing directory.", root.display()));
    }
    let root_lower = root.to_string_lossy().to_ascii_lowercase();
    if root_lower.contains(r":\windows") || root_lower.contains(r":\program files") {
        return Err(format!("Refusing to organize protected OS directory '{}'.", root.display()));
    }
    let mut files = Vec::new();
    walk_files(root, root, exclude, &mut files)?;
    let mut items = Vec::with_capacity(files.len());
    for file_path in files {
        if file_path.starts_with(dest) {
            continue;
        }
        let ext = file_path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let (bucket, reason) = if is_archive_ext(ext) {
            let peeked = ops.peek_archive(&file_path);
            classify_archive_entries(&peeked, ext)
        } else {
            classify_extension(ext)
        };
        let b_name = bucket.folder_name();
        if !bucket_filter.is_empty() && !bucket_filter.iter().any(|b| b.eq_ignore_ascii_case(b_name)) {
            continue;
        }
        let fname = file_path.file_name().unwrap_or_default();
        let target = dest.join(b_name).join(fname);
        let size_bytes = fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);
        items.push(PlanItem {
            src: file_path.to_string_lossy().into_owned(),
            dst: target.to_string_lossy().into_owned(),
            bucket: b_name.into(),
            reason,
            size_bytes,
        });
    }
    Ok(items)
}

fn plan_item_json(p: &PlanItem) -> String {
    format!(
        "{{\"src\":\"{}\",\"dst\":\"{}\",\"bucket\":\"{}\",\"reason\":\"{}\",\"size_bytes\":{}}}",
        json_escape(&p.src),
        json_escape(&p.dst),
        json_escape(&p.bucket),
        json_escape(&p.reason),
        p.size_bytes,
    )
}

fn summarize_plan(plan: &[PlanItem]) -> (BTreeMap<&str, usize>, BTreeMap<&str, u64>, u64) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut bytes_map: BTreeMap<&str, u64> = BTreeMap::new();
    let mut total_bytes = 0u64;
    for item in plan {
        *counts.entry(item.bucket.as_str()).or_insert(0) += 1;
        *bytes_map.entry(item.bucket.as_str()).or_insert(0) += item.size_bytes;
        total_bytes += item.size_bytes;
    }
    (counts, bytes_map, total_bytes)
}

fn run_scan(
    ops: &dyn StorageOps,
    root_str: &str,
    dest_opt: Option<&str>,
    exclude: &[String],
    buckets: &[String],
    json: bool,
) -> Result<i32, String> {
    let root = PathBuf::from(root_str);
    let dest = dest_opt.map(PathBuf::from).unwrap_or_else(|| root.join("Organized"));
    let plan = build_plan(ops, &root, &dest, exclude, buckets)?;
    let (counts, bytes_map, total_bytes) = summarize_plan(&plan);
    if json {
        let count_json: Vec<String> = counts.iter().map(|(k, v)| format!("\"{}\":{}", json_escape(k), v)).collect();
        let bytes_json: Vec<String> = bytes_map.iter().map(|(k, v)| format!("\"{}\":{}", json_escape(k), v)).collect();
        let items_json: Vec<String> = plan.iter().map(plan_item_json).collect();
        println!(
            "{{\"root\":\"{}\",\"dest\":\"{}\",\"total_files\":{},\"total_bytes\":{},\"bucket_counts\":{{{}}},\"bucket_bytes\":{{{}}},\"items\":[{}]}}",
            json_escape(root_str),
            json_escape(&dest.to_string_lossy()),
            plan.len(),
            total_bytes,
            count_json.join(","),
            bytes_json.join(","),
            items_json.join(","),
        );
        return Ok(0);
    }
    println!("Scan Plan: {} -> {} ({} file(s), {} bytes)", root.display(), dest.display(), plan.len(), total_bytes);
    for (k, v) in counts {
        println!("  {k:<18}: {v}");
    }
    Ok(0)
}

fn default_ledger_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    base.join("DriveVault").join("Ledgers").join(format!("Run_{secs}"))
}

fn unique_dest_path(target: &Path) -> PathBuf {
    if !target.exists() {
        return target.to_path_buf();
    }
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let stem = target.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = target.extension().and_then(|s| s.to_str()).unwrap_or("");
    for idx in 1..1000 {
        let name = if ext.is_empty() {
            format!("{stem}_({idx})")
        } else {
            format!("{stem}_({idx}).{ext}")
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    target.to_path_buf()
}

fn move_file_safe(src: &Path, dst: &Path) -> Result<PathBuf, String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed '{}': {e}", parent.display()))?;
    }
    let final_dst = unique_dest_path(dst);
    match fs::rename(src, &final_dst) {
        Ok(()) => Ok(final_dst),
        Err(_) => {
            let src_len = fs::metadata(src).map(|m| m.len()).map_err(|e| format!("stat failed '{}': {e}", src.display()))?;
            let copied = fs::copy(src, &final_dst).map_err(|e| format!("copy failed '{}': {e}", src.display()))?;
            if copied != src_len {
                let _ = fs::remove_file(&final_dst);
                return Err(format!("Copy integrity mismatch for '{}' ({copied} != {src_len})", src.display()));
            }
            fs::remove_file(src).map_err(|e| format!("cleanup src failed '{}': {e}", src.display()))?;
            Ok(final_dst)
        }
    }
}

fn run_organize(
    ops: &dyn StorageOps,
    root_str: &str,
    dest_opt: Option<&str>,
    ledger_opt: Option<&str>,
    exclude: &[String],
    buckets: &[String],
    apply: bool,
) -> Result<i32, String> {
    let root = PathBuf::from(root_str);
    let dest = dest_opt.map(PathBuf::from).unwrap_or_else(|| root.join("Organized"));
    let plan = build_plan(ops, &root, &dest, exclude, buckets)?;
    if !apply {
        for item in &plan {
            println!("[DRY-RUN] {} -> {} ({})", item.src, item.dst, item.reason);
        }
        println!("Dry-run complete: {} file(s) evaluated cleanly (zero moves).", plan.len());
        return Ok(0);
    }
    let ledger_dir = ledger_opt.map(PathBuf::from).unwrap_or_else(default_ledger_dir);
    fs::create_dir_all(&ledger_dir).map_err(|e| format!("Failed creating ledger dir '{}': {e}", ledger_dir.display()))?;
    let mut moved_entries = Vec::new();
    let mut csv_lines = vec!["src,dst,bucket,reason".to_string()];
    let mut moved_count = 0usize;
    let mut moved_bytes = 0u64;
    for item in &plan {
        let actual_dst = move_file_safe(Path::new(&item.src), Path::new(&item.dst))?;
        let dst_s = actual_dst.to_string_lossy().into_owned();
        moved_entries.push(format!(
            "{{\"src\":\"{}\",\"dst\":\"{}\",\"bucket\":\"{}\",\"reason\":\"{}\"}}",
            json_escape(&item.src),
            json_escape(&dst_s),
            json_escape(&item.bucket),
            json_escape(&item.reason),
        ));
        csv_lines.push(format!(
            "\"{}\",\"{}\",\"{}\",\"{}\"",
            item.src.replace('"', "\"\""),
            dst_s.replace('"', "\"\""),
            item.bucket,
            item.reason.replace('"', "\"\""),
        ));
        moved_count += 1;
        moved_bytes += item.size_bytes;
    }
    let ledger_json_path = ledger_dir.join("undo_ledger.json");
    fs::write(&ledger_json_path, format!("[\n  {}\n]\n", moved_entries.join(",\n  ")))
        .map_err(|e| format!("Failed writing undo ledger: {e}"))?;
    fs::write(ledger_dir.join("undo_ledger.csv"), csv_lines.join("\n"))
        .map_err(|e| format!("Failed writing undo csv: {e}"))?;
    fs::write(
        ledger_dir.join("location_map.json"),
        format!("{{\"moved\":{moved_count},\"moved_bytes\":{moved_bytes},\"dest\":\"{}\"}}", json_escape(&dest.to_string_lossy())),
    )
    .map_err(|e| format!("Failed writing location map: {e}"))?;
    println!("Moved {moved_count} file(s) ({moved_bytes} bytes). Undo ledger saved: {}", ledger_json_path.display());
    Ok(0)
}

fn extract_json_str(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                other => out.push(other),
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn prune_empty_parents(dirs: HashSet<PathBuf>) {
    for d in dirs {
        if d.is_dir() {
            let _ = fs::remove_dir(&d); // removes only when empty
            if let Some(parent) = d.parent() {
                let _ = fs::remove_dir(parent);
            }
        }
    }
}

fn run_undo(ledger_path: &str) -> Result<i32, String> {
    let body = fs::read_to_string(ledger_path)
        .map_err(|e| format!("Cannot read undo ledger '{ledger_path}': {e}"))?;
    let mut restored = 0usize;
    let mut touched_dirs = HashSet::new();
    for line in body.lines().rev() {
        let Some(src) = extract_json_str(line, "src") else { continue };
        let Some(dst) = extract_json_str(line, "dst") else { continue };
        let dst_p = Path::new(&dst);
        if dst_p.is_file() {
            if let Some(parent) = dst_p.parent() {
                touched_dirs.insert(parent.to_path_buf());
            }
            move_file_safe(dst_p, Path::new(&src))?;
            restored += 1;
        }
    }
    prune_empty_parents(touched_dirs);
    println!("Undo restored {restored} file(s) from {ledger_path}.");
    Ok(0)
}

fn run_dupes(root_str: &str, json: bool) -> Result<i32, String> {
    let root = Path::new(root_str);
    if !root.is_dir() {
        return Err(format!("Dupes scan root '{}' is not an existing directory.", root.display()));
    }
    let mut files = Vec::new();
    walk_files(root, root, &[], &mut files)?;
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for f in files {
        let sz = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
        if sz > 0 {
            by_size.entry(sz).or_default().push(f);
        }
    }
    let mut groups = Vec::new();
    for (sz, candidates) in by_size {
        if candidates.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<String, Vec<String>> = HashMap::new();
        for c in candidates {
            if let Ok(hash) = sha256_file(&c) {
                by_hash.entry(hash).or_default().push(c.to_string_lossy().into_owned());
            }
        }
        for (sha256, paths) in by_hash {
            if paths.len() > 1 {
                groups.push(DupeGroup { sha256, size_bytes: sz, files: paths });
            }
        }
    }
    if json {
        let items: Vec<String> = groups
            .iter()
            .map(|g| {
                let fs_json: Vec<String> = g.files.iter().map(|p| format!("\"{}\"", json_escape(p))).collect();
                format!(
                    "{{\"sha256\":\"{}\",\"size_bytes\":{},\"files\":[{}]}}",
                    g.sha256,
                    g.size_bytes,
                    fs_json.join(",")
                )
            })
            .collect();
        println!("[{}]", items.join(","));
        return Ok(0);
    }
    println!("Exact SHA-256 duplicate group(s) found (read-only): {}", groups.len());
    for g in &groups {
        println!("  [{} bytes] {} ({} copies)", g.size_bytes, &g.sha256[..12], g.files.len());
    }
    Ok(0)
}

fn run_bloat(root_str: &str, min_mb: u64, json: bool) -> Result<i32, String> {
    let root = Path::new(root_str);
    if !root.is_dir() {
        return Err(format!("Bloat scan root '{}' is not an existing directory.", root.display()));
    }
    let threshold = min_mb.saturating_mul(1024 * 1024);
    let mut files = Vec::new();
    walk_files(root, root, &[], &mut files)?;
    let mut heavy: Vec<(u64, String)> = files
        .into_iter()
        .filter_map(|p| {
            let sz = fs::metadata(&p).ok()?.len();
            (sz >= threshold).then(|| (sz, p.to_string_lossy().into_owned()))
        })
        .collect();
    heavy.sort_by_key(|a| std::cmp::Reverse(a.0));
    heavy.truncate(100);
    if json {
        let items: Vec<String> = heavy
            .iter()
            .map(|(sz, path)| format!("{{\"path\":\"{}\",\"size_bytes\":{}}}", json_escape(path), sz))
            .collect();
        println!("[{}]", items.join(","));
        return Ok(0);
    }
    println!("Large files >= {min_mb} MB under {}: {}", root_str, heavy.len());
    for (sz, path) in &heavy {
        println!("  {:>6.1} MB  {path}", (*sz as f64) / 1_048_576.0);
    }
    Ok(0)
}

fn run_peek(ops: &dyn StorageOps, archive_str: &str, json: bool) -> Result<i32, String> {
    let p = Path::new(archive_str);
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
    let entries = ops.peek_archive(p);
    let (bucket, reason) = classify_archive_entries(&entries, ext);
    if json {
        let es: Vec<String> = entries.iter().map(|e| format!("\"{}\"", json_escape(e))).collect();
        println!(
            "{{\"path\":\"{}\",\"bucket\":\"{}\",\"reason\":\"{}\",\"entries\":[{}]}}",
            json_escape(archive_str),
            json_escape(bucket.folder_name()),
            json_escape(&reason),
            es.join(",")
        );
        return Ok(0);
    }
    println!("Archive: {archive_str}");
    println!("  Category : {} ({reason})", bucket.folder_name());
    println!("  Entries  : {}", entries.len());
    Ok(0)
}

fn run_doctor(ops: &dyn StorageOps, json: bool) -> Result<i32, String> {
    let ps_ok = ops.run_program("powershell.exe", &["-NoProfile".into(), "-Command".into(), "Write-Output ok".into()]).is_ok();
    let seven_zip = find_seven_zip().map(|p| p.to_string_lossy().into_owned());
    if json {
        println!(
            "{{\"version\":\"{}\",\"powershell\":{},\"seven_zip\":{},\"seven_zip_path\":\"{}\"}}",
            VERSION,
            ps_ok,
            seven_zip.is_some(),
            json_escape(seven_zip.as_deref().unwrap_or("")),
        );
        return Ok(0);
    }
    println!("DriveVault Doctor v{VERSION}");
    println!("  powershell : {}", if ps_ok { "OK" } else { "MISSING" });
    println!("  7z.exe     : {}", seven_zip.as_deref().unwrap_or("Optional (PS ZipFile & tar active)"));
    Ok(0)
}
