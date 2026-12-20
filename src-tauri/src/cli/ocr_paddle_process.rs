//! Keep the application-linked CrispEmbed and the document engine in
//! different processes. Resolving the new C symbols alone is insufficient:
//! on ELF, the old library can interpose on internal C++ model functions.
use std::path::Path;
#[cfg(feature = "sidecars")]
use std::process::Command;

#[cfg(feature = "sidecars")]
fn launch(exe: &Path, profile: &Path) -> Result<Command, String> {
    if !profile.is_absolute() {
        return Err("Paddle profile requires an absolute path".into());
    }
    let worker = exe.with_file_name(format!(
        "crispsorter-paddle-worker{}",
        std::env::consts::EXE_SUFFIX
    ));
    // Never use PATH, the document directory or request-supplied code paths.
    let metadata = std::fs::symlink_metadata(&worker).map_err(|e| {
        format!(
            "Install the isolated OCR worker at {}: {e}",
            worker.display()
        )
    })?;
    if !metadata.is_file() || worker == exe {
        return Err("Expected a separate regular Paddle worker executable beside the CLI".into());
    }
    let mut cmd = Command::new(worker);
    cmd.args(["ocr-batch-worker", "--offline", "--paddle-profile"])
        .arg(profile);
    Ok(cmd)
}

#[cfg(feature = "sidecars")]
pub(super) fn run(profile: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Locate the CLI: {e}"))?;
    let mut cmd = launch(&exe, profile)?;
    #[cfg(unix)]
    {
        // Preserve the controller's process handle, stdio and cancellation.
        use std::os::unix::process::CommandExt;
        Err(format!("Launch isolated Paddle worker: {}", cmd.exec()))
    }
    #[cfg(not(unix))]
    {
        let status = cmd
            .status()
            .map_err(|e| format!("Launch isolated Paddle worker: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("Isolated Paddle worker exited with {status}"))
        }
    }
}

#[cfg(not(feature = "sidecars"))]
pub(super) fn run(_profile: &Path) -> Result<(), String> {
    // Sandboxed builds cannot spawn a sibling executable. The in-process
    // Paddle document path needs the sidecars feature.
    Err("Isolated Paddle worker requires a build with the sidecars feature".into())
}

#[cfg(all(test, feature = "sidecars"))]
mod tests {
    use super::*;
    #[test]
    fn only_a_fixed_sibling_can_process_the_profile() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("app");
        let profile = dir.path().join("profile with spaces.json");
        assert!(launch(&exe, &profile).is_err());
        let helper = dir.path().join(format!(
            "crispsorter-paddle-worker{}",
            std::env::consts::EXE_SUFFIX
        ));
        std::fs::write(&helper, b"fixture").unwrap();
        assert!(launch(&exe, Path::new("relative")).is_err());
        assert!(launch(&helper, &profile).is_err());
        let cmd = launch(&exe, &profile).unwrap();
        assert_eq!(cmd.get_program(), helper.as_os_str());
        assert_eq!(cmd.get_args().last(), Some(profile.as_os_str()));
        assert_eq!(cmd.get_args().count(), 4);
    }
}

#[cfg(all(test, not(feature = "sidecars")))]
mod sandboxed_tests {
    use super::*;
    #[test]
    fn sandboxed_build_never_spawns_the_worker() {
        let err = run(Path::new("/tmp/profile.json")).unwrap_err();
        assert!(err.contains("sidecars"), "{err}");
    }
}
