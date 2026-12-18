use std::fs;
use std::path::PathBuf;

use drivevault::classifier::{classify_extension, is_protected_path, FileBucket};
use drivevault::cli::{parse_args, Action};
use drivevault::hash_sha256::sha256_file;
use drivevault::model::{ExecOutput, VolumeHealth};
use drivevault::system_ops::StorageOps;
use drivevault::workflow::execute_action;

struct FakeStorageOps {
    volumes: Vec<VolumeHealth>,
}

impl FakeStorageOps {
    fn new() -> Self {
        Self {
            volumes: vec![
                VolumeHealth {
                    drive_letter: "C".into(),
                    label: "Windows".into(),
                    file_system: "NTFS".into(),
                    media_type: "SSD".into(),
                    size_gb: 500,
                    free_gb: 210,
                    health_status: "Healthy".into(),
                    temp_c: Some(36),
                    wear_pct: Some(4),
                    read_errors: 0,
                },
                VolumeHealth {
                    drive_letter: "D".into(),
                    label: "Data".into(),
                    file_system: "NTFS".into(),
                    media_type: "HDD".into(),
                    size_gb: 1000,
                    free_gb: 420,
                    health_status: "Warning".into(),
                    temp_c: Some(41),
                    wear_pct: None,
                    read_errors: 12,
                },
            ],
        }
    }
}

impl StorageOps for FakeStorageOps {
    fn list_volumes(&self) -> Result<Vec<VolumeHealth>, String> {
        Ok(self.volumes.clone())
    }

    fn peek_archive(&self, archive_path: &std::path::Path) -> Vec<String> {
        let name = archive_path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.contains("setup_pack") {
            vec!["setup.exe".into(), "readme.txt".into()]
        } else if name.contains("records") {
            vec!["report.pdf".into(), "ledger.xlsx".into()]
        } else {
            Vec::new()
        }
    }

    fn run_program(&self, _program: &str, _args: &[String]) -> Result<ExecOutput, String> {
        Ok(ExecOutput::ok("OK"))
    }
}

fn temp_sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("drivevault_test_{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn parses_all_drivevault_subcommands_cleanly() {
    assert!(matches!(parse_args(&["volumes".into(), "--json".into()]).unwrap(), Action::Volumes { json: true }));
    assert!(matches!(
        parse_args(&["scan".into(), r"D:\Downloads".into(), "--buckets".into(), "Documents,Media".into(), "--json".into()]).unwrap(),
        Action::Scan { ref root, ref buckets, json: true, .. } if root == r"D:\Downloads" && buckets == &vec!["Documents".to_string(), "Media".to_string()]
    ));
    assert!(matches!(
        parse_args(&["bloat".into(), r"D:\Downloads".into(), "--min-mb".into(), "100".into(), "--json".into()]).unwrap(),
        Action::Bloat { ref root, min_mb: 100, json: true } if root == r"D:\Downloads"
    ));
    assert!(matches!(
        parse_args(&["organize".into(), r"D:\Downloads".into(), "--apply".into()]).unwrap(),
        Action::Organize { ref root, apply: true, .. } if root == r"D:\Downloads"
    ));
    assert!(matches!(
        parse_args(&["dupes".into(), r"D:\Docs".into(), "--json".into()]).unwrap(),
        Action::Dupes { ref root, json: true } if root == r"D:\Docs"
    ));
    assert!(matches!(
        parse_args(&["peek".into(), "pack.zip".into()]).unwrap(),
        Action::Peek { ref path, .. } if path == "pack.zip"
    ));
    assert!(matches!(
        parse_args(&["undo".into(), "ledger.json".into()]).unwrap(),
        Action::Undo { ref ledger_path } if ledger_path == "ledger.json"
    ));
    assert!(parse_args(&["scan".into(), "C:\\bad\npath".into()]).is_err());
}

#[test]
fn classifier_protects_os_and_repo_trees_and_routes_unknowns_to_review_queue() {
    assert!(is_protected_path(std::path::Path::new(r"C:\Windows\System32\cmd.exe"), &[]));
    assert!(is_protected_path(std::path::Path::new(r"D:\Work\Repo\.git\HEAD"), &[]));
    assert!(is_protected_path(std::path::Path::new(r"D:\Secret\keep.pdf"), &["Secret".into()]));
    assert!(!is_protected_path(std::path::Path::new(r"D:\Downloads\invoice.pdf"), &[]));

    assert_eq!(classify_extension("pdf").0, FileBucket::Documents);
    assert_eq!(classify_extension("msi").0, FileBucket::Installers);
    assert_eq!(classify_extension("qzx").0, FileBucket::ReviewQueue);
}

#[test]
fn sha256_computes_known_nist_digest() {
    let sb = temp_sandbox("sha");
    let f = sb.join("abc.txt");
    fs::write(&f, b"abc").unwrap();
    let digest = sha256_file(&f).unwrap();
    assert_eq!(digest, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let _ = fs::remove_dir_all(&sb);
}

#[test]
fn selective_organize_moves_filtered_bucket_peeks_archives_and_prunes_on_undo() {
    let sb = temp_sandbox("org_undo_v11");
    let target_dest = sb.join("Organized");
    let ledger_dir = sb.join("Ledgers");
    fs::write(sb.join("invoice.pdf"), b"pdf-bytes").unwrap();
    fs::write(sb.join("setup_pack.zip"), b"fake-zip").unwrap();
    fs::write(sb.join("mystery.qzx"), b"unknown").unwrap();

    let ops = FakeStorageOps::new();
    // Selective organize for only Documents + Installers leaves mystery.qzx untouched
    let code_sel = execute_action(
        Action::Organize {
            root: sb.to_string_lossy().into_owned(),
            dest: Some(target_dest.to_string_lossy().into_owned()),
            ledger_dir: Some(ledger_dir.to_string_lossy().into_owned()),
            exclude: vec![],
            buckets: vec!["Documents".into(), "Installers".into()],
            apply: true,
        },
        &ops,
    )
    .unwrap();
    assert_eq!(code_sel, 0);
    assert!(target_dest.join("Documents").join("invoice.pdf").is_file());
    assert!(target_dest.join("Installers").join("setup_pack.zip").is_file());
    assert!(sb.join("mystery.qzx").is_file());

    let ledger_file = ledger_dir.join("undo_ledger.json");
    assert!(ledger_file.is_file());
    let code_undo = execute_action(
        Action::Undo {
            ledger_path: ledger_file.to_string_lossy().into_owned(),
        },
        &ops,
    )
    .unwrap();
    assert_eq!(code_undo, 0);
    assert!(sb.join("invoice.pdf").is_file());
    assert!(sb.join("setup_pack.zip").is_file());
    assert!(!target_dest.join("Documents").exists());
    let _ = fs::remove_dir_all(&sb);
}

#[test]
fn bloat_and_dupes_report_without_deleting_files() {
    let sb = temp_sandbox("bloat_dupes");
    fs::write(sb.join("orig.txt"), b"duplicate-payload-1234").unwrap();
    fs::write(sb.join("copy.txt"), b"duplicate-payload-1234").unwrap();
    fs::write(sb.join("big.bin"), vec![1u8; 2_000_000]).unwrap();

    let ops = FakeStorageOps::new();
    assert_eq!(execute_action(Action::Dupes { root: sb.to_string_lossy().into_owned(), json: true }, &ops).unwrap(), 0);
    assert_eq!(execute_action(Action::Bloat { root: sb.to_string_lossy().into_owned(), min_mb: 1, json: true }, &ops).unwrap(), 0);
    assert!(sb.join("orig.txt").is_file() && sb.join("big.bin").is_file());
    let _ = fs::remove_dir_all(&sb);
}
