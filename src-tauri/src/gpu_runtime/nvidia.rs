//! NVIDIA GPU + driver detection for the CUDA pack offer.
//!
//! `nvidia-smi` ships with every NVIDIA driver on Windows (System32) and Linux,
//! so asking it costs nothing to install and answers both questions — is there
//! an NVIDIA GPU, and is its driver new enough for the pack's CUDA major.

use serde::Serialize;
use std::cmp::Ordering;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NvidiaGpu {
    pub name: String,
    pub driver_version: String,
    pub memory_mib: Option<u64>,
}

/// Dotted numeric version (`580.65.06`, `610.60`) as comparable parts.
pub fn parse_version(value: &str) -> Option<Vec<u64>> {
    let parts: Option<Vec<u64>> = value.trim().split('.').map(|p| p.trim().parse().ok()).collect();
    parts.filter(|p| !p.is_empty())
}

pub fn compare_versions(a: &str, b: &str) -> Option<Ordering> {
    let (mut a, mut b) = (parse_version(a)?, parse_version(b)?);
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    Some(a.cmp(&b))
}

/// `true` when `driver` is at least `minimum`; unparsable versions are not ok.
pub fn driver_ok(driver: &str, minimum: &str) -> bool {
    matches!(compare_versions(driver, minimum), Some(Ordering::Greater | Ordering::Equal))
}

/// Parse `nvidia-smi --query-gpu=name,driver_version,memory.total
/// --format=csv,noheader,nounits` output.
pub fn parse_nvidia_smi(output: &str) -> Vec<NvidiaGpu> {
    output
        .lines()
        .filter_map(|line| {
            let mut cols = line.split(',').map(str::trim);
            let name = cols.next().filter(|n| !n.is_empty())?.to_owned();
            let driver_version = cols.next().filter(|v| parse_version(v).is_some())?.to_owned();
            let memory_mib = cols.next().and_then(|m| m.parse().ok());
            Some(NvidiaGpu { name, driver_version, memory_mib })
        })
        .collect()
}

fn candidates() -> Vec<std::path::PathBuf> {
    let mut list = vec![std::path::PathBuf::from("nvidia-smi")];
    if cfg!(windows) {
        if let Some(root) = std::env::var_os("SystemRoot") {
            list.push(std::path::PathBuf::from(root).join("System32").join("nvidia-smi.exe"));
        }
        if let Some(pf) = std::env::var_os("ProgramW6432").or_else(|| std::env::var_os("ProgramFiles")) {
            list.push(std::path::PathBuf::from(pf).join("NVIDIA Corporation").join("NVSMI").join("nvidia-smi.exe"));
        }
    } else {
        list.push("/usr/bin/nvidia-smi".into());
    }
    list
}

/// Sandboxed builds (no `sidecars`) may not spawn processes: they report no
/// NVIDIA GPU, so the CUDA pack is never offered there.
#[cfg(not(feature = "sidecars"))]
fn run_with_timeout(_program: &std::path::Path, _timeout: Duration) -> Result<String, (bool, String)> {
    Err((true, "process spawning is disabled in this build".into()))
}

/// `Err((true, _))` = the program does not exist at that path.
#[cfg(feature = "sidecars")]
fn run_with_timeout(program: &std::path::Path, timeout: Duration) -> Result<String, (bool, String)> {
    let mut command = std::process::Command::new(program);
    command
        .args(["--query-gpu=name,driver_version,memory.total", "--format=csv,noheader,nounits"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let child = command.spawn().map_err(|e| (e.kind() == std::io::ErrorKind::NotFound, e.to_string()))?;
    let (tx, rx) = std::sync::mpsc::channel();
    let id = child.id();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    match rx.recv_timeout(timeout) {
        Ok(Ok(out)) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        // nvidia-smi present but no usable driver/GPU: the normal "no NVIDIA" answer.
        Ok(Ok(out)) => Err((false, format!("nvidia-smi exited with {}", out.status))),
        Ok(Err(e)) => Err((false, e.to_string())),
        Err(_) => Err((false, format!("nvidia-smi (pid {id}) did not answer within {}s", timeout.as_secs()))),
    }
}

/// Detect NVIDIA GPUs. `Ok(vec![])` means "no NVIDIA driver/GPU present".
pub fn detect() -> Result<Vec<NvidiaGpu>, String> {
    if cfg!(target_os = "macos") {
        return Ok(Vec::new());
    }
    let mut failure = None;
    for program in candidates() {
        match run_with_timeout(&program, Duration::from_secs(10)) {
            Ok(out) => return Ok(parse_nvidia_smi(&out)),
            Err((true, _)) => continue,
            // A non-zero exit ("couldn't communicate with the NVIDIA driver")
            // means no usable NVIDIA GPU; only a hang is worth reporting.
            Err((false, e)) if e.contains("did not answer") => failure = Some(e),
            Err((false, _)) => return Ok(Vec::new()),
        }
    }
    // No nvidia-smi anywhere is the normal answer without an NVIDIA driver.
    failure.map_or(Ok(Vec::new()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nvidia_smi_rows() {
        let gpus = parse_nvidia_smi("NVIDIA RTX A1000 Laptop GPU, 610.60, 4096\nNVIDIA GeForce RTX 4090, 580.65.06, 24564\n\n");
        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus[0].name, "NVIDIA RTX A1000 Laptop GPU");
        assert_eq!(gpus[0].driver_version, "610.60");
        assert_eq!(gpus[0].memory_mib, Some(4096));
        assert_eq!(gpus[1].driver_version, "580.65.06");
    }

    #[test]
    fn ignores_error_text_and_missing_memory() {
        assert!(parse_nvidia_smi("NVIDIA-SMI has failed because it couldn't communicate with the NVIDIA driver.").is_empty());
        let gpus = parse_nvidia_smi("Tesla T4, 575.51.03, [N/A]");
        assert_eq!(gpus[0].memory_mib, None);
    }

    #[test]
    fn driver_comparison_is_numeric() {
        assert!(driver_ok("610.60", "580.65"));
        assert!(driver_ok("580.65.06", "580.65"));
        assert!(driver_ok("580.65", "580.65.0"));
        assert!(!driver_ok("575.51.03", "580.65"));
        assert!(!driver_ok("580.9", "580.65"), "580.9 < 580.65 numerically");
        assert!(!driver_ok("garbage", "580.65"));
        assert_eq!(compare_versions("1.10", "1.9"), Some(Ordering::Greater));
    }
}
