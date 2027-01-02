//! ggml's backend registry, reached through the ggml libraries CrispEmbed
//! already loaded into this process.
//!
//! The symbols are looked up at run time instead of linked: `crispembed-sys`
//! links only `crispembed`, the shipped runtime archives differ per platform
//! in which ggml import libraries they carry, and every function used here is
//! part of ggml's stable public C API (`ggml-backend.h`). If the lookup fails
//! (a build without CrispEmbed, or a statically linked mobile runtime), every
//! caller gets `None` and treats the registry as unavailable.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;
use std::sync::OnceLock;

type Dev = *mut c_void;
type Reg = *mut c_void;

struct Api {
    // Kept alive for the life of the process; dropping would unload ggml.
    _libs: Vec<libloading::Library>,
    dev_count: unsafe extern "C" fn() -> usize,
    dev_get: unsafe extern "C" fn(usize) -> Dev,
    dev_name: unsafe extern "C" fn(Dev) -> *const c_char,
    dev_description: unsafe extern "C" fn(Dev) -> *const c_char,
    dev_type: unsafe extern "C" fn(Dev) -> c_int,
    dev_memory: unsafe extern "C" fn(Dev, *mut usize, *mut usize),
    dev_backend_reg: unsafe extern "C" fn(Dev) -> Reg,
    reg_name: unsafe extern "C" fn(Reg) -> *const c_char,
    load: unsafe extern "C" fn(*const c_char) -> Reg,
}

/// One registered ggml device, as the registry reports it.
#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct Device {
    /// Backend (registry) name: `CPU`, `Vulkan`, `CUDA`, `MTL`, ...
    pub backend: String,
    /// Device name as `crispembed_set_gpu_backend` matches it: `Vulkan1`, `CUDA0`.
    pub name: String,
    pub description: String,
    /// `cpu` / `gpu` (discrete) / `igpu` (integrated) / `accel` / `other`.
    pub kind: String,
    /// Total device memory in bytes, when asked for and reported.
    pub memory_total: Option<u64>,
}

fn libraries() -> Result<Vec<libloading::Library>, String> {
    #[cfg(windows)]
    {
        use libloading::os::windows::Library;
        // ggml.dll holds the registry, ggml-base.dll the device accessors. Both
        // are hard imports of crispembed.dll, so they are already loaded.
        let mut libs = Vec::new();
        for name in ["ggml.dll", "ggml-base.dll"] {
            let lib = Library::open_already_loaded(name).map_err(|e| format!("{name} is not loaded: {e}"))?;
            libs.push(libloading::Library::from(lib));
        }
        Ok(libs)
    }
    #[cfg(unix)]
    {
        // libggml / libggml-base are DT_NEEDED of libcrispembed, which the
        // executable links, so they are in the global symbol scope.
        Ok(vec![libloading::Library::from(libloading::os::unix::Library::this())])
    }
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let libs = libraries().ok()?;
        // SAFETY: the signatures mirror ggml-backend.h; each symbol is looked
        // up by its exact exported name and only called through these types.
        unsafe {
            fn find<T: Copy>(libs: &[libloading::Library], name: &[u8]) -> Option<T> {
                libs.iter().find_map(|lib| unsafe { lib.get::<T>(name).ok().map(|s| *s) })
            }
            Some(Api {
                dev_count: find(&libs, b"ggml_backend_dev_count\0")?,
                dev_get: find(&libs, b"ggml_backend_dev_get\0")?,
                dev_name: find(&libs, b"ggml_backend_dev_name\0")?,
                dev_description: find(&libs, b"ggml_backend_dev_description\0")?,
                dev_type: find(&libs, b"ggml_backend_dev_type\0")?,
                dev_memory: find(&libs, b"ggml_backend_dev_memory\0")?,
                dev_backend_reg: find(&libs, b"ggml_backend_dev_backend_reg\0")?,
                reg_name: find(&libs, b"ggml_backend_reg_name\0")?,
                load: find(&libs, b"ggml_backend_load\0")?,
                _libs: libs,
            })
        }
    })
    .as_ref()
}

/// Is the ggml registry reachable in this process at all?
pub fn available() -> bool {
    api().is_some()
}

fn text(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: ggml returns NUL-terminated static strings owned by the backend.
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
}

/// `enum ggml_backend_dev_type` → stable lowercase name.
pub fn kind_name(value: c_int) -> &'static str {
    match value {
        0 => "cpu",
        1 => "gpu",
        2 => "igpu",
        3 => "accel",
        _ => "other",
    }
}

/// Every registered device. The first call initialises the registry (Vulkan
/// instance, CUDA device query), exactly what CrispEmbed's first model init
/// would do. `with_memory` additionally asks each device for its memory, which
/// creates a CUDA context, so it is for on-demand diagnostics only.
pub fn devices(with_memory: bool) -> Option<Vec<Device>> {
    let api = api()?;
    let mut out = Vec::new();
    // SAFETY: indices come from ggml_backend_dev_count; device and registry
    // handles are owned by the registry for the life of the process.
    unsafe {
        for i in 0..(api.dev_count)() {
            let dev = (api.dev_get)(i);
            if dev.is_null() {
                continue;
            }
            let reg = (api.dev_backend_reg)(dev);
            let memory_total = with_memory.then(|| {
                let (mut free, mut total) = (0usize, 0usize);
                (api.dev_memory)(dev, &mut free, &mut total);
                total as u64
            }).filter(|t| *t > 0);
            out.push(Device {
                backend: if reg.is_null() { String::new() } else { text((api.reg_name)(reg)) },
                name: text((api.dev_name)(dev)),
                description: text((api.dev_description)(dev)),
                kind: kind_name((api.dev_type)(dev)).to_owned(),
                memory_total,
            });
        }
    }
    Some(out)
}

/// Load a ggml backend module (e.g. the CUDA pack's `ggml-cuda.dll`) into the
/// registry. `preload` are dependency libraries loaded first by full path.
/// Returns the registered backend's name.
pub fn load_module(module: &Path, preload: &[std::path::PathBuf]) -> Result<String, String> {
    let api = api().ok_or("ggml registry is not available in this process")?;
    #[cfg(windows)]
    {
        use libloading::os::windows::{Library, LOAD_WITH_ALTERED_SEARCH_PATH};
        static PRELOADED: std::sync::Mutex<Vec<Library>> = std::sync::Mutex::new(Vec::new());
        for path in preload {
            // SAFETY: NVIDIA's runtime DLLs have no DllMain side effects
            // beyond their own initialisation. Altered search path makes each
            // one resolve its siblings (cublas -> cublasLt -> cudart) from the
            // pack directory instead of PATH.
            let lib = unsafe { Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH) }
                .map_err(|e| format!("cannot load {}: {e}", path.display()))?;
            PRELOADED.lock().map_err(|_| "preload lock poisoned")?.push(lib);
        }
    }
    #[cfg(not(windows))]
    let _ = preload; // RUNPATH=$ORIGIN inside the pack resolves the CUDA libraries.
    let path = module.to_str().ok_or("module path is not valid UTF-8")?;
    let c_path = CString::new(path).map_err(|_| "module path contains NUL")?;
    // SAFETY: ggml_backend_load copies the path; a null result means "not loaded".
    let reg = unsafe { (api.load)(c_path.as_ptr()) };
    if reg.is_null() {
        return Err(format!(
            "ggml could not load {} (missing NVIDIA driver, unsupported GPU, or a module built for another ggml)",
            module.display()
        ));
    }
    // SAFETY: non-null registry handle just returned by ggml.
    Ok(text(unsafe { (api.reg_name)(reg) }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn device_kinds_follow_ggml_enum_order() {
        // enum ggml_backend_dev_type { CPU, GPU, IGPU, ACCEL, META }
        assert_eq!(super::kind_name(0), "cpu");
        assert_eq!(super::kind_name(1), "gpu");
        assert_eq!(super::kind_name(2), "igpu");
        assert_eq!(super::kind_name(3), "accel");
        assert_eq!(super::kind_name(4), "other");
    }
}
