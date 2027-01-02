//! The pinned list of optional runtime packs (`scripts/crispembed-runtime-packs-lock.json`).
//!
//! A pack is ggml backend modules (today: CUDA) built from the SAME ggml commit
//! as the CrispEmbed runtime this binary ships with. The module only imports
//! ggml-base, so that commit, not the CrispEmbed version, is what decides
//! compatibility; the lock records it and [`PackLock::validate`] refuses an
//! entry built from anything else. Each entry pins the archive and every file
//! in it by SHA-256, the same review-then-pin rule `crispembed-runtime-lock.json`
//! applies to the bundled runtime.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The reviewed lock, compiled into the binary.
pub const PACK_LOCK_JSON: &str = include_str!("../../../scripts/crispembed-runtime-packs-lock.json");
/// The bundled runtime's lock; only its `ggml_commit` is read here.
pub const RUNTIME_LOCK_JSON: &str = include_str!("../../../scripts/crispembed-runtime-lock.json");

/// Development/qualification override: path to an alternative pack lock. It
/// changes which hashes are trusted, so it is read from the environment only
/// (never from settings) and reported in `runtime status`.
pub const LOCK_OVERRIDE_ENV: &str = "CRISPSORTER_RUNTIME_PACK_LOCK";

const SCHEMA: &str = "crispembed-runtime-packs-v1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackFile {
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackEntry {
    /// Release asset file name, e.g. `crispembed-cuda-backend-windows-x86_64.zip`.
    pub asset: String,
    /// Release tag that publishes the asset (may be newer than the bundled
    /// runtime, as long as `ggml_commit` matches).
    pub release: String,
    pub sha256: String,
    pub bytes: u64,
    pub ggml_commit: String,
    /// CUDA toolkit major.minor the module was built with, e.g. `13.0`.
    pub cuda: String,
    /// Oldest NVIDIA driver that runs it, e.g. `580.65`.
    pub min_driver: String,
    /// The ggml backend module inside the archive, e.g. `ggml-cuda.dll`.
    pub module: String,
    /// Libraries loaded by full path before the module, in this order (Windows:
    /// ggml loads the module with plain `LoadLibraryW`, which does not search
    /// the module's own directory for its dependencies).
    #[serde(default)]
    pub preload: Vec<String>,
    /// Every file installed from the archive (libraries and their notices).
    pub files: BTreeMap<String, PackFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackLock {
    pub schema: String,
    pub repository: String,
    pub ggml_commit: String,
    #[serde(default)]
    pub packs: BTreeMap<String, BTreeMap<String, PackEntry>>,
    /// Set when the lock came from [`LOCK_OVERRIDE_ENV`].
    #[serde(skip)]
    pub override_path: Option<String>,
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A bare file name: no directories, no traversal, no drive or stream syntax.
pub fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.starts_with('.')
}

impl PackLock {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("runtime pack lock is not valid JSON: {e}"))
    }

    /// Structural checks plus the ggml identity rule.
    pub fn validate(&self, runtime_ggml_commit: &str) -> Result<(), String> {
        if self.schema != SCHEMA {
            return Err(format!("unsupported runtime pack lock schema {:?}", self.schema));
        }
        if self.ggml_commit != runtime_ggml_commit {
            return Err(format!(
                "runtime pack lock targets ggml {} but this build ships ggml {}",
                self.ggml_commit, runtime_ggml_commit
            ));
        }
        for (kind, platforms) in &self.packs {
            for (platform, entry) in platforms {
                let at = format!("{kind}/{platform}");
                if entry.ggml_commit != self.ggml_commit {
                    return Err(format!("{at}: built from ggml {}, not {}", entry.ggml_commit, self.ggml_commit));
                }
                if !is_sha256(&entry.sha256) || entry.bytes == 0 {
                    return Err(format!("{at}: archive hash/size missing"));
                }
                if !is_plain_file_name(&entry.asset) || !(entry.asset.ends_with(".zip") || entry.asset.ends_with(".tar.gz")) {
                    return Err(format!("{at}: asset {:?} is not a .zip/.tar.gz file name", entry.asset));
                }
                if entry.release.is_empty() || entry.release.contains(['/', '\\', ' ']) {
                    return Err(format!("{at}: invalid release tag {:?}", entry.release));
                }
                if !entry.files.contains_key(&entry.module) {
                    return Err(format!("{at}: module {} is not among the pinned files", entry.module));
                }
                for name in &entry.preload {
                    if !entry.files.contains_key(name) {
                        return Err(format!("{at}: preload {name} is not among the pinned files"));
                    }
                }
                for (name, file) in &entry.files {
                    if !is_plain_file_name(name) || !is_sha256(&file.sha256) {
                        return Err(format!("{at}: invalid pinned file {name:?}"));
                    }
                }
                super::nvidia::parse_version(&entry.min_driver)
                    .ok_or_else(|| format!("{at}: invalid min_driver {:?}", entry.min_driver))?;
            }
        }
        Ok(())
    }

    pub fn entry(&self, kind: &str, platform: &str) -> Option<&PackEntry> {
        self.packs.get(kind)?.get(platform)
    }

    pub fn download_url(&self, entry: &PackEntry) -> String {
        format!("https://github.com/{}/releases/download/{}/{}", self.repository, entry.release, entry.asset)
    }
}

/// `ggml_commit` of the bundled CrispEmbed runtime.
pub fn runtime_ggml_commit() -> &'static str {
    static COMMIT: OnceLock<String> = OnceLock::new();
    COMMIT.get_or_init(|| {
        serde_json::from_str::<serde_json::Value>(RUNTIME_LOCK_JSON)
            .ok()
            .and_then(|v| v.get("ggml_commit").and_then(|c| c.as_str()).map(str::to_owned))
            .unwrap_or_default()
    })
}

/// The effective lock: the override when set, else the compiled one.
pub fn current() -> Result<&'static PackLock, String> {
    static LOCK: OnceLock<Result<PackLock, String>> = OnceLock::new();
    LOCK.get_or_init(|| {
        let (json, origin) = match std::env::var_os(LOCK_OVERRIDE_ENV).filter(|v| !v.is_empty()) {
            Some(path) => (
                std::fs::read_to_string(&path).map_err(|e| format!("{LOCK_OVERRIDE_ENV}: {e}"))?,
                Some(std::path::PathBuf::from(path).display().to_string()),
            ),
            None => (PACK_LOCK_JSON.to_owned(), None),
        };
        let mut lock = PackLock::parse(&json)?;
        lock.validate(runtime_ggml_commit())?;
        lock.override_path = origin;
        Ok(lock)
    })
    .as_ref()
    .map_err(Clone::clone)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub const GGML: &str = "3a27b6c665b191cb230be367db5c52d81dd3e2ac";

    pub fn entry_json(sha: &str, files: &str) -> String {
        format!(
            r#"{{"asset":"crispembed-cuda-backend-windows-x86_64.zip","release":"v0.17.22","sha256":"{sha}","bytes":10,
               "ggml_commit":"{GGML}","cuda":"13.0","min_driver":"580.65","module":"ggml-cuda.dll",
               "preload":["cudart64_13.dll"],"files":{files}}}"#
        )
    }

    pub fn lock_json(entry: &str) -> String {
        format!(
            r#"{{"schema":"crispembed-runtime-packs-v1","repository":"CrispStrobe/CrispEmbed","ggml_commit":"{GGML}",
               "packs":{{"cuda":{{"windows-x86_64":{entry}}}}}}}"#
        )
    }

    const SHA: &str = "0000000000000000000000000000000000000000000000000000000000000001";

    fn files() -> String {
        format!(r#"{{"ggml-cuda.dll":{{"sha256":"{SHA}","bytes":1}},"cudart64_13.dll":{{"sha256":"{SHA}","bytes":1}}}}"#)
    }

    #[test]
    fn compiled_locks_agree_on_ggml() {
        let lock = PackLock::parse(PACK_LOCK_JSON).unwrap();
        assert_eq!(lock.ggml_commit, runtime_ggml_commit(), "pack lock must target the bundled ggml");
        lock.validate(runtime_ggml_commit()).unwrap();
    }

    #[test]
    fn valid_entry_is_accepted_and_resolves_url() {
        let lock = PackLock::parse(&lock_json(&entry_json(SHA, &files()))).unwrap();
        lock.validate(GGML).unwrap();
        let entry = lock.entry("cuda", "windows-x86_64").unwrap();
        assert_eq!(
            lock.download_url(entry),
            "https://github.com/CrispStrobe/CrispEmbed/releases/download/v0.17.22/crispembed-cuda-backend-windows-x86_64.zip"
        );
        assert!(lock.entry("cuda", "linux-x86_64").is_none());
    }

    #[test]
    fn foreign_ggml_and_bad_pins_are_rejected() {
        let lock = PackLock::parse(&lock_json(&entry_json(SHA, &files()))).unwrap();
        assert!(lock.validate("ffffffffffffffffffffffffffffffffffffffff").is_err());
        let other = entry_json(SHA, &files()).replace(GGML, "1111111111111111111111111111111111111111");
        let lock = PackLock::parse(&lock_json(&other)).unwrap();
        assert!(lock.validate(GGML).unwrap_err().contains("built from ggml"));
        let bad_hash = PackLock::parse(&lock_json(&entry_json("ABC", &files()))).unwrap();
        assert!(bad_hash.validate(GGML).is_err());
        let traversal = files().replace("cudart64_13.dll", "..\\\\evil.dll");
        let bad_file = PackLock::parse(&lock_json(&entry_json(SHA, &traversal))).unwrap();
        assert!(bad_file.validate(GGML).is_err(), "preload no longer pinned / traversal name");
        let no_module = format!(r#"{{"cudart64_13.dll":{{"sha256":"{SHA}","bytes":1}}}}"#);
        let lock = PackLock::parse(&lock_json(&entry_json(SHA, &no_module))).unwrap();
        assert!(lock.validate(GGML).unwrap_err().contains("module"));
    }

    #[test]
    fn plain_file_names() {
        assert!(is_plain_file_name("cublasLt64_13.dll"));
        assert!(is_plain_file_name("libcublas.so.13"));
        for bad in ["", "..", "a/b", "a\\b", "C:x", ".hidden"] {
            assert!(!is_plain_file_name(bad), "{bad}");
        }
    }
}
