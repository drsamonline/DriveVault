use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::model::{ExecOutput, VolumeHealth};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub trait StorageOps {
    fn list_volumes(&self) -> Result<Vec<VolumeHealth>, String>;
    fn peek_archive(&self, archive_path: &Path) -> Vec<String>;
    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String>;
}

pub struct WindowsStorageOps;

pub fn find_seven_zip() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\7-Zip\7z.exe"),
        PathBuf::from(r"C:\Program Files (x86)\7-Zip\7z.exe"),
    ];
    candidates.into_iter().find(|c| c.is_file())
}

impl StorageOps for WindowsStorageOps {
    fn list_volumes(&self) -> Result<Vec<VolumeHealth>, String> {
        let ps = "\
          $pds=@(Get-PhysicalDisk -EA SilentlyContinue);\
          $dds=@(Get-CimInstance Win32_DiskDrive -EA SilentlyContinue);\
          Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -in @(2,3) } | ForEach-Object {\
            $dl=$_.DeviceID.TrimEnd(':');\
            $part=Get-CimAssociatedInstance -InputObject $_ -ResultClassName Win32_DiskPartition -EA SilentlyContinue | Select-Object -First 1;\
            $dd=if($part){Get-CimAssociatedInstance -InputObject $part -ResultClassName Win32_DiskDrive -EA SilentlyContinue | Select-Object -First 1}else{$dds | Select-Object -First 1};\
            $pd=if($dd){$pds | Where-Object {$_.DeviceId -eq [string]$dd.Index -or $_.FriendlyName -eq $dd.Model} | Select-Object -First 1}else{$null};\
            $media=if($_.DriveType -eq 2){'USB/Removable'}elseif($pd -and $pd.MediaType -and $pd.MediaType -ne 'Unspecified'){$pd.MediaType}elseif($dd -and $dd.Model -match 'SSD|NVMe'){'SSD'}elseif($dd -and $dd.MediaType -match 'Fixed'){'HDD'}else{'Fixed Disk'};\
            $hs=if($pd -and $pd.HealthStatus){$pd.HealthStatus}elseif($dd -and $dd.Status){if($dd.Status -eq 'OK'){'Healthy'}else{$dd.Status}}else{'Healthy'};\
            $rel=if($pd){$pd | Get-StorageReliabilityCounter -EA SilentlyContinue}else{$null};\
            $temp=if($rel -and $rel.Temperature){[string]$rel.Temperature}else{''};\
            $wear=if($rel -and $null -ne $rel.Wear){[string]$rel.Wear}else{''};\
            $err=if($rel -and $null -ne $rel.ReadErrorsUncorrected){[string]$rel.ReadErrorsUncorrected}else{'0'};\
            \"{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}|{9}\" -f \
              $dl,($_.VolumeName -replace '\\|',' '),($_.FileSystem -replace '\\|',' '),$media,\
              [math]::Round($_.Size/1GB,0),[math]::Round($_.FreeSpace/1GB,0),$hs,$temp,$wear,$err\
          }";
        let out = self.run_program(
            "powershell.exe",
            &["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), ps.into()],
        )?;
        let mut vols = Vec::new();
        for line in out.stdout.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let p: Vec<&str> = trimmed.split('|').collect();
            if p.len() < 10 {
                continue;
            }
            vols.push(VolumeHealth {
                drive_letter: p[0].to_string(),
                label: if p[1].is_empty() { "Local Disk".into() } else { p[1].to_string() },
                file_system: p[2].to_string(),
                media_type: p[3].to_string(),
                size_gb: p[4].parse().unwrap_or(0),
                free_gb: p[5].parse().unwrap_or(0),
                health_status: p[6].to_string(),
                temp_c: p[7].parse().ok(),
                wear_pct: p[8].parse().ok(),
                read_errors: p[9].parse().unwrap_or(0),
            });
        }
        Ok(vols)
    }

    fn peek_archive(&self, archive_path: &Path) -> Vec<String> {
        let p_str = archive_path.to_string_lossy().into_owned();
        if let Some(seven) = find_seven_zip() {
            let sz = seven.to_string_lossy().into_owned();
            if let Ok(res) = self.run_program(&sz, &["l".into(), "-ba".into(), p_str.clone()]) {
                if res.exit_code == 0 {
                    return res
                        .stdout
                        .lines()
                        .filter_map(|l| l.split_whitespace().last().map(ToString::to_string))
                        .take(40)
                        .collect();
                }
            }
        }
        let ext = archive_path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if ext.eq_ignore_ascii_case("zip") {
            let ps = "Add-Type -A System.IO.Compression.FileSystem;\
                      $z=[IO.Compression.ZipFile]::OpenRead($args[0]);\
                      try{ $z.Entries | Select-Object -First 40 -ExpandProperty FullName }finally{ $z.Dispose() }";
            if let Ok(res) = self.run_program(
                "powershell.exe",
                &["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), ps.into(), p_str.clone()],
            ) {
                if res.exit_code == 0 {
                    return res.stdout.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                }
            }
        }
        if matches!(ext.to_ascii_lowercase().as_str(), "tar" | "gz" | "xz" | "tgz") {
            if let Ok(res) = self.run_program("tar.exe", &["-tf".into(), p_str]) {
                if res.exit_code == 0 {
                    return res.stdout.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).take(40).collect();
                }
            }
        }
        Vec::new()
    }

    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String> {
        let mut cmd = Command::new(program);
        cmd.args(args);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd.output().map_err(|e| format!("Failed launching {program}: {e}"))?;
        Ok(ExecOutput {
            exit_code: out.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}
