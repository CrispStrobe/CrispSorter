use std::env;
use std::path::Path;

fn main() {
    // lance-encoding (pulled in transitively via lancedb) compiles `.proto`
    // files at build time via `prost-build`, which spawns `protoc`. If the
    // user doesn't have it on PATH the whole build dies with
    //   Could not find `protoc`. ... Try installing protobuf-compiler ...
    // Fall back to a bundled binary via `protoc-bin-vendored`. Honour any
    // pre-existing `PROTOC` so users who have a system protoc (or want a
    // specific version) still win. On Windows `paths.ps1` also bootstraps
    // a real protoc release into `gh_temp/protoc/` and prepends it to
    // PATH, since lance-encoding additionally needs the bundled
    // `include/google/protobuf/*.proto` files which the vendored binary
    // doesn't ship with.
    if std::env::var_os("PROTOC").is_none() {
        if let Ok(path) = protoc_bin_vendored::protoc_bin_path() {
            std::env::set_var("PROTOC", path);
        }
    }

    // ── Native-lib runtime search (rpath) propagation ──────────────────────
    //
    // crispasr-sys (and crispembed-sys) use `links = "crispasr"` /
    // `links = "crispembed"` so their build scripts can publish
    // `cargo:LIB_DIR=…` metadata that we pick up here as
    // DEP_CRISPASR_LIB_DIR / DEP_CRISPEMBED_LIB_DIR.
    //
    // Why we do it here instead of in the -sys crates' build scripts:
    // `cargo:rustc-link-arg` only takes effect when emitted by the build
    // script of the package that owns the binary being linked. From a
    // transitive lib it's silently dropped. Emitting from this build.rs
    // gives the final tauri-app executable the right LC_RPATH (macOS) /
    // DT_RUNPATH (Linux) entries.
    //
    // The runtime entries we add:
    //
    //   * Absolute path to the cmake build dir's lib outputs — lets
    //     `cargo run` work directly out of the workspace, without copying
    //     anything around.
    //   * `@executable_path/../Frameworks` (macOS) /
    //     `$ORIGIN/../lib` (Linux) — lets the bundled .app / .deb find
    //     libcrispasr after the bundling step has copied it next to the
    //     executable. Windows needs no rpath; DLLs are looked up next to
    //     the .exe.
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    // Mobile targets (Android / iOS) don't use rpath — native libs are
    // bundled into the APK (jniLibs/) or linked statically via xcframework.
    if target_os != "android" && target_os != "ios" {
        for var in ["DEP_CRISPASR_LIB_DIR", "DEP_CRISPEMBED_LIB_DIR"] {
            if let Ok(build_dir) = env::var(var) {
                emit_rpath_for(&target_os, Path::new(&build_dir));
            }
        }
    }

    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows_attributes()))
        .expect("failed to run tauri-build");

    check_embedded_frontend(&target_os);
}

/// Opt-out for release builds that knowingly ship no window: CLI-only
/// benchmark binaries and the like.
const ALLOW_NO_FRONTEND: &str = "CRISPSORTER_ALLOW_NO_FRONTEND";

/// Refuses a release build of the desktop binary that would not embed the
/// frontend.
///
/// Tauri embeds `frontendDist` only when the `tauri` crate is built with its
/// `custom-protocol` feature, which the tauri CLI adds (`tauri build`). A plain
/// `cargo build --release` leaves it off, so the binary loads `devUrl`
/// (`http://localhost:1420`) and shows a blank window, and it silently
/// replaces `target/release/crispsorter.exe`. The same happens with the
/// feature on when `frontendDist` holds no `index.html` (frontend not built).
///
/// Debug builds are left alone: `cargo run` against `npm run dev` is the
/// normal development loop. `tauri dev --release` is recognised by the
/// `TAURI_ENV_PLATFORM` variable the tauri CLI exports to cargo.
///
/// The check sets a cfg that `main.rs` turns into a `compile_error!`, so it
/// stops the binary before it is linked (the old executable stays in place)
/// while `cargo test --release --lib`, which never compiles `main.rs`, still
/// builds.
fn check_embedded_frontend(target_os: &str) {
    println!("cargo:rustc-check-cfg=cfg(crispsorter_no_embedded_frontend)");
    println!("cargo:rerun-if-env-changed={ALLOW_NO_FRONTEND}");
    println!("cargo:rerun-if-env-changed=TAURI_ENV_PLATFORM");
    if target_os == "android" || target_os == "ios" {
        return;
    }
    if env::var("PROFILE").as_deref() != Ok("release") {
        return;
    }
    if env::var(ALLOW_NO_FRONTEND).is_ok_and(|v| v == "1") {
        println!(
            "cargo:warning=release build without an embedded frontend ({ALLOW_NO_FRONTEND}=1): the app window will be blank"
        );
        return;
    }
    let problem = if tauri_build::is_dev() {
        if env::var_os("TAURI_ENV_PLATFORM").is_some() {
            return;
        }
        "the tauri crate is built without its `custom-protocol` feature, so the app would load the          dev server URL instead of an embedded frontend"
            .to_string()
    } else {
        let index = frontend_dist().join("index.html");
        println!("cargo:rerun-if-changed={}", index.display());
        if index.is_file() {
            return;
        }
        format!("{} is missing (run `npm run build` first)", index.display())
    };
    println!("cargo:warning=release build of crispsorter refused: {problem}.");
    println!(
        "cargo:warning=build the app with `npm run tauri build` (or `npm run build` and then cargo with `--features tauri/custom-protocol`); for a CLI-only binary set {ALLOW_NO_FRONTEND}=1."
    );
    println!("cargo:rustc-cfg=crispsorter_no_embedded_frontend");
}

/// `build.frontendDist` from `tauri.conf.json`, resolved against `src-tauri/`.
fn frontend_dist() -> std::path::PathBuf {
    let manifest_dir = std::path::PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let dist = std::fs::read_to_string(manifest_dir.join("tauri.conf.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|conf| conf["build"]["frontendDist"].as_str().map(str::to_owned))
        .unwrap_or_else(|| "../build".to_owned());
    manifest_dir.join(dist)
}

/// The Common Controls v6 manifest (Tauri's default app manifest), embedded by
/// the MSVC linker into *every* linked target instead of through Tauri's
/// resource file, which only reaches `[[bin]]` targets.
///
/// Since Tauri 2.12 the lib unit-test binary (`cargo test --lib`) imports
/// `TaskDialogIndirect` from comctl32, which only v6 exports; without the
/// manifest Windows loads v5 and the test binary dies before `main` with
/// 0xc0000139 STATUS_ENTRYPOINT_NOT_FOUND. `cargo:rustc-link-arg-tests` would
/// not help: Cargo applies it to integration tests, not to lib unit tests.
/// This is the arrangement `tauri_build::WindowsAttributes::new_without_app_manifest`
/// documents. Other targets (windows-gnu, macOS, Linux, mobile) keep Tauri's default.
fn windows_attributes() -> tauri_build::WindowsAttributes {
    let msvc = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !msvc {
        return tauri_build::WindowsAttributes::new();
    }
    let manifest = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("windows-app-manifest.xml");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    tauri_build::WindowsAttributes::new_without_app_manifest()
}

fn emit_rpath_for(target_os: &str, build_dir: &Path) {
    // Cover both layouts:
    //   * CrispASR / build-flutter-bundle convention: libs in
    //     `<build>/src/` + `<build>/ggml/src/`.
    //   * CrispEmbed convention (flat): libs at `<build>/` itself
    //     (libcrispembed.dylib, libggml*.dylib all in the same dir).
    //
    // dyld silently skips rpath entries that don't exist on disk, so
    // emitting both is harmless and keeps consumer code identical
    // across the two layouts.
    let lib_dir = build_dir.join("src");
    let ggml_dir = build_dir.join("ggml").join("src");
    match target_os {
        "macos" => {
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", ggml_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks");
            println!("cargo:rustc-link-arg=-Wl,-rpath,@loader_path/../Frameworks");
        }
        "linux" => {
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", build_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", ggml_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib");
            println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
        }
        _ => {}
    }
}
