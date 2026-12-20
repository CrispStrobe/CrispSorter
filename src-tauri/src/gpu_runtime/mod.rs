//! GPU runtime for CrispEmbed: which ggml devices this process has, which one
//! CrispEmbed should use, and the optional on-demand CUDA pack.
//!
//! The shipped runtime is CrispEmbed's CPU+Vulkan build. NVIDIA users can add
//! a CUDA pack (ggml's CUDA backend as a loadable module plus NVIDIA's runtime
//! libraries, pinned in `scripts/crispembed-runtime-packs-lock.json`). It is
//! installed per user, loaded at process start by [`activate_process`] before
//! CrispEmbed initialises any model, and removed again without touching the
//! application directory.
//!
//! Device choice ([`choose`]): preference `auto` picks CUDA, then a discrete
//! Vulkan GPU, then CPU — integrated GPUs share system memory and are rarely
//! faster than the CPU backend for these models. `cuda` / `vulkan` / `cpu`
//! force a backend (falling back when it is absent). The preference lives in
//! `<runtime dir>/preferences.json`, because the OCR worker and the CLI read it
//! before any Tauri state exists; `CRISPSORTER_GPU_DEVICE` overrides it.

pub mod lock;
pub mod nvidia;
pub mod pack;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod ggml;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

pub const CUDA: &str = "cuda";
pub const DEVICE_ENV: &str = "CRISPSORTER_GPU_DEVICE";
pub const ROOT_ENV: &str = "CRISPSORTER_RUNTIME_DIR";
const PREFERENCES: &str = "preferences.json";

/// `windows-x86_64` / `linux-x86_64` / `macos-arm64` / ...
pub fn platform_key() -> String {
    let os = match std::env::consts::OS {
        "macos" => "macos",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os}-{arch}")
}

/// Per-user, non-roaming directory for runtime packs (Tauri's
/// `app_local_data_dir()` + `runtime-packs`).
pub fn root_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os(ROOT_ENV).filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("com.crispstrobe.crispsorter").join("runtime-packs")
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DevicePreference {
    #[default]
    Auto,
    Cuda,
    Vulkan,
    Cpu,
}

impl DevicePreference {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" | "" => Some(Self::Auto),
            "cuda" => Some(Self::Cuda),
            "vulkan" => Some(Self::Vulkan),
            "cpu" => Some(Self::Cpu),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Cuda => "cuda",
            Self::Vulkan => "vulkan",
            Self::Cpu => "cpu",
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PreferencesFile {
    #[serde(default)]
    device: DevicePreference,
}

/// Saved preference (the environment override is applied by [`effective_preference`]).
pub fn saved_preference() -> DevicePreference {
    std::fs::read(root_dir().join(PREFERENCES))
        .ok()
        .and_then(|b| serde_json::from_slice::<PreferencesFile>(&b).ok())
        .map(|p| p.device)
        .unwrap_or_default()
}

pub fn save_preference(device: DevicePreference) -> Result<(), String> {
    let root = root_dir();
    std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    let json = serde_json::to_vec_pretty(&PreferencesFile { device }).map_err(|e| e.to_string())?;
    let tmp = root.join(format!("{PREFERENCES}.tmp"));
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, root.join(PREFERENCES)).map_err(|e| e.to_string())
}

/// (preference, source) — source is `env`, `saved` or `default`.
pub fn effective_preference() -> (DevicePreference, &'static str) {
    if let Some(value) = std::env::var(DEVICE_ENV).ok().filter(|v| !v.trim().is_empty()) {
        if let Some(pref) = DevicePreference::parse(&value) {
            return (pref, "env");
        }
    }
    let saved = saved_preference();
    (saved, if saved == DevicePreference::Auto { "default" } else { "saved" })
}

/// A device as [`choose`] sees it (a subset of [`ggml::Device`], so the
/// policy is testable without a ggml registry).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeviceRef {
    pub backend: String,
    pub name: String,
    pub kind: String,
}

/// What to tell CrispEmbed: `setting` is passed to `crispembed_set_gpu_backend`
/// (`None` = leave ggml's own default, used where no rule applies, e.g. Metal).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub setting: Option<String>,
    pub reason: String,
}

fn is_backend(d: &DeviceRef, backend: &str) -> bool {
    d.backend.eq_ignore_ascii_case(backend) || d.name.to_ascii_lowercase().starts_with(&backend.to_ascii_lowercase())
}

/// Device policy: CUDA > discrete Vulkan > CPU, unless a preference forces one.
pub fn choose(devices: &[DeviceRef], preference: DevicePreference) -> Choice {
    let cuda = devices.iter().find(|d| is_backend(d, "cuda") && d.kind == "gpu");
    let vulkan_discrete = devices.iter().find(|d| is_backend(d, "vulkan") && d.kind == "gpu");
    let vulkan_any = vulkan_discrete.or_else(|| devices.iter().find(|d| is_backend(d, "vulkan") && d.kind == "igpu"));
    let metal = devices.iter().any(|d| is_backend(d, "mtl") || is_backend(d, "metal"));
    let pick = |d: &DeviceRef, why: &str| Choice { setting: Some(d.name.clone()), reason: why.to_owned() };
    let cpu = |why: &str| Choice { setting: Some("cpu".into()), reason: why.to_owned() };
    match preference {
        DevicePreference::Cpu => cpu("preference: cpu"),
        DevicePreference::Cuda => match cuda {
            Some(d) => pick(d, "preference: cuda"),
            None => {
                let mut fallback = choose(devices, DevicePreference::Auto);
                fallback.reason = format!("preference cuda unavailable (no CUDA device); {}", fallback.reason);
                fallback
            }
        },
        DevicePreference::Vulkan => match vulkan_any {
            Some(d) => pick(d, "preference: vulkan"),
            None => cpu("preference vulkan unavailable (no Vulkan device); cpu"),
        },
        DevicePreference::Auto => {
            if let Some(d) = cuda {
                pick(d, "auto: CUDA device")
            } else if let Some(d) = vulkan_discrete {
                pick(d, "auto: discrete Vulkan GPU")
            } else if metal {
                Choice { setting: None, reason: "auto: Metal (ggml default)".into() }
            } else {
                cpu("auto: no CUDA device or discrete GPU")
            }
        }
    }
}

/// What happened to the CUDA pack in this process.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PackActivation {
    NotInstalled,
    /// Present but not loaded because the preference excludes CUDA.
    Skipped { reason: String },
    Loaded { backend: String, release: String },
    /// Installed but unusable (wrong ggml, damaged, driver refused it).
    Failed { error: String },
    /// This build has no ggml registry to load into.
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivationReport {
    pub platform: String,
    pub preference: DevicePreference,
    pub preference_source: &'static str,
    pub cuda_pack: PackActivation,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub devices: Vec<ggml::Device>,
    pub registry_available: bool,
    pub choice: Choice,
}

impl ActivationReport {
    /// One line for logs: backends, devices and the decision.
    pub fn summary(&self) -> String {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let devices = if self.devices.is_empty() {
            "none".to_owned()
        } else {
            self.devices
                .iter()
                .map(|d| format!("{} {} [{}] {}", d.backend, d.name, d.kind, d.description))
                .collect::<Vec<_>>()
                .join("; ")
        };
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let devices = "n/a".to_owned();
        let pack = match &self.cuda_pack {
            PackActivation::NotInstalled => "not installed".to_owned(),
            PackActivation::Skipped { reason } => format!("skipped ({reason})"),
            PackActivation::Loaded { backend, release } => format!("loaded {backend} from {release}"),
            PackActivation::Failed { error } => format!("FAILED: {error}"),
            PackActivation::Unsupported => "unsupported".to_owned(),
        };
        format!(
            "ggml devices: {devices} | cuda pack: {pack} | preference {} ({}) -> {} ({})",
            self.preference.as_str(),
            self.preference_source,
            self.choice.setting.as_deref().unwrap_or("ggml default"),
            self.choice.reason
        )
    }
}

static REPORT: OnceLock<ActivationReport> = OnceLock::new();

/// The report of [`activate_process`], if it ran.
pub fn report() -> Option<&'static ActivationReport> {
    REPORT.get()
}

/// Load the CUDA pack (when installed and allowed), enumerate ggml devices and
/// set CrispEmbed's backend preference. Call once at process start, before
/// anything initialises a CrispEmbed model — the app, the CLI and the OCR
/// worker child all go through `main`. Idempotent.
pub fn activate_process() -> &'static ActivationReport {
    REPORT.get_or_init(|| {
        let report = activate();
        eprintln!("[gpu-runtime] {}", report.summary());
        report
    })
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn activate() -> ActivationReport {
    let (preference, preference_source) = effective_preference();
    let platform = platform_key();
    let root = root_dir();
    pack::housekeeping(&root, CUDA);
    let registry_available = ggml::available();
    let cuda_pack = if !registry_available {
        PackActivation::Unsupported
    } else if !pack::pack_dir(&root, CUDA).exists() {
        PackActivation::NotInstalled
    } else if matches!(preference, DevicePreference::Cpu | DevicePreference::Vulkan) {
        PackActivation::Skipped { reason: format!("preference {}", preference.as_str()) }
    } else {
        load_cuda_pack(&root)
    };
    let devices = if registry_available { ggml::devices(false).unwrap_or_default() } else { Vec::new() };
    let refs: Vec<DeviceRef> = devices
        .iter()
        .map(|d| DeviceRef { backend: d.backend.clone(), name: d.name.clone(), kind: d.kind.clone() })
        .collect();
    let choice = if registry_available {
        choose(&refs, preference)
    } else {
        Choice { setting: None, reason: "ggml registry unavailable".into() }
    };
    #[cfg(feature = "crispembed")]
    if let Some(setting) = &choice.setting {
        crispembed::set_gpu_backend(setting);
    }
    ActivationReport { platform, preference, preference_source, cuda_pack, devices, registry_available, choice }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn activate() -> ActivationReport {
    ActivationReport {
        platform: platform_key(),
        preference: DevicePreference::Auto,
        preference_source: "default",
        cuda_pack: PackActivation::Unsupported,
        registry_available: false,
        choice: Choice { setting: None, reason: "mobile: engine defaults".into() },
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn load_cuda_pack(root: &std::path::Path) -> PackActivation {
    let installed = match pack::check_installed(root, CUDA, lock::runtime_ggml_commit(), false) {
        Ok(m) => m,
        Err(error) => return PackActivation::Failed { error },
    };
    let dir = pack::pack_dir(root, CUDA);
    let preload: Vec<PathBuf> = installed.preload.iter().map(|n| dir.join(n)).collect();
    match ggml::load_module(&dir.join(&installed.module), &preload) {
        Ok(backend) => PackActivation::Loaded { backend, release: installed.release },
        Err(error) => PackActivation::Failed { error },
    }
}

/// Status of the CUDA pack for UI/CLI, independent of this process's report.
#[derive(Debug, Clone, Serialize)]
pub struct CudaPackStatus {
    pub platform: String,
    /// The lock has a pack for this platform and build.
    pub available: bool,
    pub asset: Option<String>,
    pub release: Option<String>,
    pub download_bytes: Option<u64>,
    pub cuda: Option<String>,
    pub min_driver: Option<String>,
    pub installed: bool,
    pub installed_release: Option<String>,
    pub installed_error: Option<String>,
    pub removal_pending: bool,
    pub lock_error: Option<String>,
    pub lock_override: Option<String>,
    pub install_dir: String,
}

pub fn cuda_pack_status() -> CudaPackStatus {
    let platform = platform_key();
    let root = root_dir();
    let (entry, lock_error, lock_override) = match lock::current() {
        Ok(lock) => (lock.entry(CUDA, &platform).cloned(), None, lock.override_path.clone()),
        Err(e) => (None, Some(e), None),
    };
    let dir = pack::pack_dir(&root, CUDA);
    let present = dir.join(pack::MANIFEST).exists();
    let checked = present.then(|| pack::check_installed(&root, CUDA, lock::runtime_ggml_commit(), false));
    CudaPackStatus {
        platform,
        available: entry.is_some(),
        asset: entry.as_ref().map(|e| e.asset.clone()),
        release: entry.as_ref().map(|e| e.release.clone()),
        download_bytes: entry.as_ref().map(|e| e.bytes),
        cuda: entry.as_ref().map(|e| e.cuda.clone()),
        min_driver: entry.as_ref().map(|e| e.min_driver.clone()),
        installed: matches!(checked, Some(Ok(_))),
        installed_release: checked.as_ref().and_then(|c| c.as_ref().ok()).map(|m| m.release.clone()),
        installed_error: checked.and_then(|c| c.err()),
        removal_pending: pack::removal_pending(&root, CUDA),
        lock_error,
        lock_override,
        install_dir: dir.display().to_string(),
    }
}

/// NVIDIA detection result for the offer, with the driver check applied.
#[derive(Debug, Clone, Serialize)]
pub struct NvidiaStatus {
    pub gpus: Vec<nvidia::NvidiaGpu>,
    pub error: Option<String>,
    /// `None` when there is no pack entry to compare against.
    pub driver_ok: Option<bool>,
}

pub fn nvidia_status(min_driver: Option<&str>) -> NvidiaStatus {
    match nvidia::detect() {
        Ok(gpus) => {
            let driver_ok = min_driver.and_then(|min| {
                gpus.first().map(|g| nvidia::driver_ok(&g.driver_version, min))
            });
            NvidiaStatus { gpus, error: None, driver_ok }
        }
        Err(error) => NvidiaStatus { gpus: Vec::new(), error: Some(error), driver_ok: None },
    }
}

/// Download (resumable), verify and install the CUDA pack for this platform.
/// Refuses without an NVIDIA GPU or with a driver older than the pack needs,
/// with a message that names both versions. Takes effect at the next start.
pub fn install_cuda(from: Option<&std::path::Path>, progress: impl FnMut(u64, u64)) -> Result<pack::InstalledPack, String> {
    let platform = platform_key();
    let lock = lock::current()?;
    let entry = lock.entry(CUDA, &platform).ok_or_else(|| {
        format!("no CUDA pack is published for {platform} with this build's runtime (ggml {})", lock.ggml_commit)
    })?;
    let nvidia = nvidia_status(Some(&entry.min_driver));
    let Some(gpu) = nvidia.gpus.first() else {
        return Err(match nvidia.error {
            Some(e) => format!("no usable NVIDIA GPU detected ({e})"),
            None => "no NVIDIA GPU detected (nvidia-smi not found or no device); the CUDA pack needs an NVIDIA GPU and driver".into(),
        });
    };
    if nvidia.driver_ok == Some(false) {
        return Err(format!(
            "NVIDIA driver {} on {} is too old: the CUDA {} pack needs driver {} or newer",
            gpu.driver_version, gpu.name, entry.cuda, entry.min_driver
        ));
    }
    let root = root_dir();
    let archive = match from {
        Some(path) => path.to_path_buf(),
        None => pack::download(&root, &lock.download_url(entry), entry, progress)?,
    };
    let installed = pack::install_from_archive(&root, CUDA, &platform, entry, &archive)?;
    if from.is_none() {
        let _ = std::fs::remove_file(&archive);
    }
    Ok(installed)
}

/// Full status object for the Settings panel and `runtime status`.
pub fn status_json(with_memory: bool) -> serde_json::Value {
    let pack = cuda_pack_status();
    let nvidia = nvidia_status(pack.min_driver.as_deref());
    let (preference, source) = effective_preference();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let devices = if with_memory { ggml::devices(true) } else { report().map(|r| r.devices.clone()) };
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let devices: Option<Vec<serde_json::Value>> = { let _ = with_memory; None };
    serde_json::json!({
        "platform": pack.platform,
        "preference": preference,
        "preference_source": source,
        "process": report(),
        "devices": devices,
        "cuda_pack": pack,
        "nvidia": nvidia,
        "restart_required": restart_required(),
    })
}

/// The installed pack differs from what this process loaded.
pub fn restart_required() -> bool {
    let Some(report) = report() else { return false };
    let pack = cuda_pack_status();
    let loaded = matches!(report.cuda_pack, PackActivation::Loaded { .. });
    (pack.installed && !pack.removal_pending && !loaded && !matches!(report.cuda_pack, PackActivation::Skipped { .. }))
        || (loaded && (!pack.installed || pack.removal_pending))
}

// ── Tauri commands ─────────────────────────────────────────────────────────

#[cfg(feature = "desktop")]
pub mod commands {
    use super::*;

    #[tauri::command]
    pub async fn gpu_runtime_status(with_memory: Option<bool>) -> Result<serde_json::Value, String> {
        let with_memory = with_memory.unwrap_or(false);
        tokio::task::spawn_blocking(move || status_json(with_memory)).await.map_err(|e| e.to_string())
    }

    #[derive(Clone, Serialize)]
    struct Progress {
        downloaded: u64,
        total: u64,
    }

    #[tauri::command]
    pub async fn gpu_runtime_install_cuda() -> Result<serde_json::Value, String> {
        tokio::task::spawn_blocking(|| {
            let mut last = 0u64;
            let installed = install_cuda(None, |downloaded, total| {
                // ~1 MB granularity keeps the event rate sane.
                if downloaded == total || downloaded.saturating_sub(last) >= 1 << 20 {
                    last = downloaded;
                    crate::emit_app_event("gpu-runtime-progress", &Progress { downloaded, total });
                }
            })?;
            crate::app_log!("info", "gpu-runtime: installed CUDA pack {} ({})", installed.release, installed.asset);
            Ok(status_json(false))
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn gpu_runtime_remove_cuda() -> Result<serde_json::Value, String> {
        tokio::task::spawn_blocking(|| {
            let now = pack::remove(&root_dir(), CUDA)?;
            crate::app_log!("info", "gpu-runtime: CUDA pack removed (immediate={now})");
            Ok(status_json(false))
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn gpu_runtime_set_preference(device: String) -> Result<serde_json::Value, String> {
        let pref = DevicePreference::parse(&device).ok_or_else(|| format!("unknown device preference {device:?}"))?;
        tokio::task::spawn_blocking(move || {
            save_preference(pref)?;
            Ok(status_json(false))
        })
        .await
        .map_err(|e| e.to_string())?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(backend: &str, name: &str, kind: &str) -> DeviceRef {
        DeviceRef { backend: backend.into(), name: name.into(), kind: kind.into() }
    }

    fn laptop() -> Vec<DeviceRef> {
        vec![
            dev("CPU", "CPU", "cpu"),
            dev("Vulkan", "Vulkan0", "igpu"),
            dev("Vulkan", "Vulkan1", "gpu"),
        ]
    }

    #[test]
    fn auto_prefers_cuda_then_discrete_vulkan_then_cpu() {
        let mut devices = laptop();
        assert_eq!(choose(&devices, DevicePreference::Auto).setting.as_deref(), Some("Vulkan1"));
        devices.push(dev("CUDA", "CUDA0", "gpu"));
        assert_eq!(choose(&devices, DevicePreference::Auto).setting.as_deref(), Some("CUDA0"));
        let igpu_only = vec![dev("CPU", "CPU", "cpu"), dev("Vulkan", "Vulkan0", "igpu")];
        assert_eq!(choose(&igpu_only, DevicePreference::Auto).setting.as_deref(), Some("cpu"));
        assert_eq!(choose(&[dev("CPU", "CPU", "cpu")], DevicePreference::Auto).setting.as_deref(), Some("cpu"));
    }

    #[test]
    fn metal_keeps_ggml_default() {
        let mac = vec![dev("CPU", "CPU", "cpu"), dev("MTL", "MTL0", "gpu")];
        assert_eq!(choose(&mac, DevicePreference::Auto).setting, None);
    }

    #[test]
    fn explicit_preferences_and_fallbacks() {
        let mut devices = laptop();
        devices.push(dev("CUDA", "CUDA0", "gpu"));
        assert_eq!(choose(&devices, DevicePreference::Vulkan).setting.as_deref(), Some("Vulkan1"));
        assert_eq!(choose(&devices, DevicePreference::Cpu).setting.as_deref(), Some("cpu"));
        assert_eq!(choose(&devices, DevicePreference::Cuda).setting.as_deref(), Some("CUDA0"));
        let fallback = choose(&laptop(), DevicePreference::Cuda);
        assert_eq!(fallback.setting.as_deref(), Some("Vulkan1"));
        assert!(fallback.reason.contains("cuda unavailable"));
        let igpu_only = vec![dev("CPU", "CPU", "cpu"), dev("Vulkan", "Vulkan0", "igpu")];
        assert_eq!(choose(&igpu_only, DevicePreference::Vulkan).setting.as_deref(), Some("Vulkan0"),
            "an explicit vulkan preference may use the integrated GPU");
    }

    #[test]
    fn preference_parsing_and_persistence() {
        assert_eq!(DevicePreference::parse(" CUDA "), Some(DevicePreference::Cuda));
        assert_eq!(DevicePreference::parse(""), Some(DevicePreference::Auto));
        assert_eq!(DevicePreference::parse("rocm"), None);
        assert_eq!(serde_json::to_string(&DevicePreference::Vulkan).unwrap(), "\"vulkan\"");
    }

    #[test]
    fn platform_key_shape() {
        let key = platform_key();
        assert!(key.contains('-'));
        if cfg!(all(windows, target_arch = "x86_64")) {
            assert_eq!(key, "windows-x86_64");
        }
    }
}
