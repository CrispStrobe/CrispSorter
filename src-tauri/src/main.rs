// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

// Set by build.rs for a release build that would not embed the frontend (a
// plain `cargo build --release`). Stops the build before the existing
// executable is overwritten; build.rs prints the reason and the opt-out.
#[cfg(all(crispsorter_no_embedded_frontend, not(test)))]
compile_error!(
    "this release binary would have no embedded frontend: build it with `npm run tauri build`,      or set CRISPSORTER_ALLOW_NO_FRONTEND=1 for a CLI-only binary (see the build-script warnings)"
);

fn main() -> ExitCode {
    // Release builds use `windows_subsystem = "windows"` which detaches from
    // any console. When the user launches the app from PowerShell / cmd they
    // still expect to see stdout. `AttachConsole(ATTACH_PARENT_PROCESS)`
    // reattaches to the parent's console if one exists; no-op (returns 0)
    // when double-clicked from Explorer.
    #[cfg(all(windows, not(debug_assertions)))]
    unsafe {
        extern "system" {
            fn AttachConsole(process_id: u32) -> i32;
        }
        const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF; // (DWORD)-1
        AttachConsole(ATTACH_PARENT_PROCESS);
    }

    // PLAN P8.2 — CLI mode. If argv[1] is a recognised subcommand,
    // skip GUI bootstrap and run the CLI to completion. Anything else
    // (no args = double-click launch; or unknown args = let Tauri / OS
    // decide) falls through to the GUI.
    //
    // We sniff argv[1] before clap so the GUI launch (no args) doesn't
    // pay any clap-parsing cost. Tauri itself passes its own args
    // (e.g. `--debug` in dev mode) which we don't want to claim.
    // Scan all args (not just argv[1]) so `--format text catalog scan ...`
    // is recognised. Stops at the first known subcommand. Skips any
    // `--flag value` pair that precedes the subcommand by leaving the
    // detection to clap downstream — we only need a positive hit.
    // One model cache for the app, the CLI and the OCR worker child,
    // resolved while the process is still single-threaded.
    tauri_app_lib::model_cache::init_process();
    let args: Vec<String> = std::env::args().collect();
    // Load the optional CUDA pack and pick CrispEmbed's device before anything
    // initialises a model: the GUI, the CLI and the OCR worker child all start
    // here. Commands that only print help/version skip the registry init.
    let trivial = args.iter().skip(1).any(|a| {
        matches!(a.as_str(), "version" | "--version" | "-V" | "help" | "--help" | "-h" | "completion" | "manpage")
    });
    if !trivial {
        tauri_app_lib::gpu_runtime::activate_process();
    }
    if args.get(1).map(String::as_str) == Some("--crispsorter-ocr-worker") {
        if args.len() != 4 {
            eprintln!("OCR worker requires request and response paths");
            return ExitCode::FAILURE;
        }
        return match tauri_app_lib::extractors::ocr_worker::execute(
            std::path::Path::new(&args[2]), std::path::Path::new(&args[3])) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("{error:#}"); ExitCode::FAILURE }
        };
    }
    let cli_mode = args
        .iter()
        .skip(1)
        .any(|a| tauri_app_lib::cli::SUBCOMMANDS.contains(&a.as_str()));
    if cli_mode {
        return tauri_app_lib::cli::run();
    }

    tauri_app_lib::run();
    ExitCode::SUCCESS
}
