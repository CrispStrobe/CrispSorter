//! Compliance invariants that are cheaper to enforce than to re-audit.
//!
//! Nothing here runs at runtime. These are source-level guards for properties
//! that an audit established once and that a later change could silently
//! reverse — the class of regression that no functional test notices because
//! the code still works, it just stops being compliant.
//!
//! See `docs/ai-act.md` for what each invariant is protecting and why.

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("src-tauri has a parent")
            .to_path_buf()
    }

    /// Every `.rs` file under `dir`, except this one — it necessarily contains
    /// the very identifiers it forbids.
    fn rust_sources_in(dir: PathBuf) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![dir];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
                    && path.file_name().and_then(|n| n.to_str()) != Some("compliance.rs")
                {
                    out.push(path);
                }
            }
        }
        out
    }

    /// The app crate only. Use where the invariant is about what *CrispSorter*
    /// does, as opposed to what exists anywhere in the workspace.
    fn rust_sources_except_self() -> Vec<PathBuf> {
        rust_sources_in(Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))
    }

    /// Every Rust source in the workspace, not just `src-tauri/`.
    ///
    /// The watermark guard used to scan the app crate alone, which quietly
    /// assumed synthesis could only ever live there. The workspace has nine
    /// members; a future generation path in one of them would have been
    /// invisible — the same "scoped to the wrong tree" failure that let the
    /// AIToolkit panels ship unaudited (docs/ai-act.md § 5). Widened
    /// 2026-08-02.
    fn workspace_rust_sources() -> Vec<PathBuf> {
        let root = repo_root();
        let mut out = rust_sources_except_self();
        out.extend(rust_sources_in(root.join("crisp-index-server/src")));
        out.extend(rust_sources_in(root.join("crisp-index-protocol/src")));
        let Ok(entries) = std::fs::read_dir(root.join("crates")) else {
            return out;
        };
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                out.extend(rust_sources_in(entry.path().join("src")));
            }
        }
        out
    }

    /// AI Act Art 50(2): synthesised audio must carry a machine-readable mark.
    ///
    /// CrispASR gives us this for free *by default* — `Session::synthesize`
    /// watermarks, while `synthesize_raw` emits unmarked audio and refuses
    /// unless `accept_marking_responsibility()` was called first. So the
    /// compliant state is simply "we never reach for the raw path", and the
    /// failure mode is a future caller adding one line to silence that refusal
    /// without realising what the refusal was for.
    ///
    /// If you are here because this test failed: taking marking responsibility
    /// is a real legal position, not a build fix. Read `docs/ai-act.md` first,
    /// and if the decision is genuinely to emit unmarked audio, record who
    /// decided it and why — then update this test deliberately.
    #[test]
    fn tts_never_bypasses_the_synthetic_audio_watermark() {
        let mut offenders = Vec::new();
        for path in workspace_rust_sources() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for needle in ["synthesize_raw", "accept_marking_responsibility"] {
                if text.contains(needle) {
                    offenders.push(format!("{}: {needle}", path.display()));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "unmarked speech synthesis reached the tree — see docs/ai-act.md \
             before changing this test:\n  {}",
            offenders.join("\n  ")
        );
    }

    /// "Research only, must never ship" is a policy until something enforces it.
    ///
    /// `images-crisplens-identify` turns on 1:N face identification — asking
    /// CrispLens *who* is in a picture, by matching against a gallery of N
    /// identities. That is the Annex III(1) reading we do not want to argue
    /// with, so no build recipe may name the feature: not `default`, not a CI
    /// or release `--features` string, not a bundle config.
    ///
    /// Scanning the workflows is crude but it catches the realistic mistake —
    /// somebody appending the feature to a `--features` line while chasing a
    /// build error, months from now, without reading Cargo.toml's warning.
    #[test]
    fn no_build_recipe_enables_face_identification() {
        let repo = repo_root();
        let mut offenders = Vec::new();

        // Every workflow, not a hardcoded pair. Naming `ci.yml` and
        // `release.yml` made the guard silently blind to a third workflow —
        // and adding one is not the kind of change anybody would think to
        // re-audit. Enumerated 2026-08-02.
        let mut workflows: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(repo.join(".github/workflows")) {
            for entry in entries.flatten() {
                let path = entry.path();
                let ext = path.extension().and_then(|e| e.to_str());
                if matches!(ext, Some("yml") | Some("yaml")) {
                    workflows.push(path);
                }
            }
        }
        assert!(
            !workflows.is_empty(),
            "no workflows found — this guard would pass by scanning nothing"
        );

        for path in &workflows {
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            for (n, line) in text.lines().enumerate() {
                // The feature is *described* in comments on purpose; only an
                // actual --features list turning it on is a problem.
                let enables = line.contains("--features") || line.contains("tauri_args");
                if enables && line.contains("images-crisplens-identify") {
                    offenders.push(format!("{name}:{}: {}", n + 1, line.trim()));
                }
            }
        }

        // And it must not be a default feature of the app.
        let manifest = std::fs::read_to_string(repo.join("src-tauri/Cargo.toml"))
            .expect("read src-tauri/Cargo.toml");
        for line in manifest.lines() {
            let l = line.trim();
            if l.starts_with("default") && l.contains("images-crisplens-identify") {
                offenders.push(format!("Cargo.toml default: {l}"));
            }
        }

        assert!(
            offenders.is_empty(),
            "a build recipe enables 1:N face identification — read \
             docs/ai-act.md before changing this test:\n  {}",
            offenders.join("\n  ")
        );
    }

    /// Annex III(1)(b): inferring age or gender from a face is biometric
    /// **categorisation**, a different limb from identification and one the
    /// feature guard above does not cover.
    ///
    /// `crisplens_protocol::Face` carries `estimated_age` and
    /// `estimated_gender`, and it arrives with the *parent* feature
    /// `images-crisplens` — which is legitimately allowed to be enabled,
    /// because the rest of that surface (settings, auth, watchfolders,
    /// semantic search) identifies nobody. So the boundary that matters is not
    /// "is the feature on" but "does CrispSorter ever read those fields".
    ///
    /// Today it reads neither. Deserialising a struct that happens to have the
    /// columns is not categorisation; surfacing them would be. Pinned
    /// 2026-08-02 so that stays a decision rather than a diff nobody flagged.
    #[test]
    fn no_inferred_biometric_attribute_is_ever_read() {
        let mut offenders = Vec::new();
        for path in rust_sources_except_self() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for needle in ["estimated_age", "estimated_gender"] {
                if text.contains(needle) {
                    offenders.push(format!("{}: {needle}", path.display()));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "CrispSorter reads an inferred biometric attribute (age/gender). \
             That is Annex III(1)(b) biometric categorisation, not the \
             identification limb the feature guard covers — read \
             docs/ai-act.md before changing this test:\n  {}",
            offenders.join("\n  ")
        );
    }

    // ── Sandbox invariants (PLAN P36.6) ────────────────────────────────
    //
    // Not AI Act obligations, but the same class of regression and so the
    // same treatment: a property an audit established once, that a later
    // change reverses silently because the code still works. Somebody adds
    // a `Command::new` months from now and nothing says the Mac App Store
    // build just stopped being submittable — it builds, it runs, it is
    // simply no longer shippable, and the first sign is a review rejection.

    /// Spawning a process must live behind `feature = "sidecars"`.
    ///
    /// App Sandbox denies fork/exec of anything outside the app bundle, so
    /// every `Command::new` in the tree is a thing the `desktop-mas` and
    /// iOS builds cannot do. The flag is what makes that checkable: gated
    /// code is code the sandboxed artifact does not contain.
    ///
    /// The check is deliberately crude — a file either has the feature
    /// somewhere in it or it does not. Proving that a *particular* spawn
    /// sits inside a particular `cfg` needs a parser, and the realistic
    /// mistake is not a subtly mis-scoped attribute; it is a new spawn in a
    /// file that never thought about the sandbox at all.
    ///
    /// If you are here because this test failed: the fix is a
    /// `#[cfg(feature = "sidecars")]` on the spawning path plus an
    /// in-process fallback (or an honest error) for builds without it. See
    /// PLAN.md P36.2 for the resolution chosen for each existing site.
    #[test]
    fn no_process_spawn_outside_the_sidecars_feature() {
        // Files whose spawns are already gated, with what a sandboxed build
        // reaches instead. Listed rather than inferred so that adding a file
        // here is a deliberate act with a stated substitute.
        // `drives/filen.rs` and `drives/internxt.rs` used to be rows here.
        // They are gone: `desktop` now implies `drive-filen-native` and
        // `drive-internxt-native`, so the Python-CLI drives they gated were
        // dead code in every shipped artifact and were deleted rather than
        // kept as an unreachable fallback. There is no longer a spawn to
        // gate, which is a stronger guarantee than gating one.
        let gated: [(&str, &str); 10] = [
            (
                "lib.rs",
                "mod no_sidecars — HTTP client without the launcher",
            ),
            (
                "tts/mod.rs",
                "CrispASR synthesis, watermarked, played by the webview",
            ),
            ("extractors/ocr.rs", "CrispEmbed / PaddleOCR / ocrs tiers"),
            (
                "extractors/ocr_worker.rs",
                "CPU pixel-budget profile unavailable without sidecars",
            ),
            (
                "ocr_word_evidence.rs",
                "explicit System Tesseract adapter unavailable without sidecars",
            ),
            ("audio/ffmpeg_fallback.rs", "the glint decode tier"),
            ("volume/mod.rs", "getattrlist(2) / getfsstat(2) on macOS"),
            (
                "cli/ocr_paddle_process.rs",
                "isolated Paddle worker unavailable without sidecars",
            ),
            ("platform_share.rs", "NSWorkspace via Launch Services"),
            ("gpu_runtime/nvidia.rs", "no NVIDIA detection; the CUDA pack is not offered"),
        ];

        let mut offenders = Vec::new();
        let mut seen_gated = Vec::new();
        for path in rust_sources_except_self() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if !text.contains("Command::new") {
                continue;
            }
            // `#[cfg(test)]` code never ships, so a spawn in a test module
            // is not a sandbox problem. Only whole test files are exempt —
            // a file that mixes both still has to gate the real path.
            // Compare on forward slashes. `Path::display()` uses the
            // platform separator, so on Windows every multi-segment entry in
            // `gated` (seven of the eight) could never match and the
            // "guard is still watching its files" assertion below failed
            // unconditionally — the guard was effectively Linux-only.
            let display = path.display().to_string().replace('\\', "/");
            let is_gated = text.contains("feature = \"sidecars\"");
            if is_gated {
                if let Some((name, _)) = gated.iter().find(|(n, _)| display.ends_with(n)) {
                    seen_gated.push(*name);
                }
                continue;
            }
            offenders.push(display);
        }

        assert!(
            offenders.is_empty(),
            "a process spawn is reachable from a sandboxed build. Gate it \
             behind `feature = \"sidecars\"` and give the sandboxed path an \
             in-process substitute — see PLAN.md P36.2:\n  {}",
            offenders.join("\n  ")
        );

        // And the guard must still be looking at the files it was written
        // for. A rename or a move would otherwise leave it passing over an
        // empty set, which is the failure mode every guard in this file is
        // written to avoid.
        for (name, substitute) in gated {
            assert!(
                seen_gated.contains(&name),
                "{name} no longer contains a `sidecars`-gated spawn. Either \
                 the spawn is gone (delete this row) or the file moved and \
                 the guard is no longer watching it. Sandboxed builds were \
                 relying on: {substitute}"
            );
        }
    }

    /// `dev-tools` must not reach a shipped artifact.
    ///
    /// It gates `index_promote_cb_archive`, which runs an interpreter named
    /// by an environment variable against a script path chosen by the
    /// caller. That is arbitrary code execution wearing a Tauri command's
    /// clothes; it is a developer convenience and nothing else.
    ///
    /// Same shape as `no_build_recipe_enables_face_identification`, and for
    /// the same reason: the realistic mistake is somebody appending the
    /// feature to a `--features` line while chasing a build error.
    #[test]
    fn no_build_recipe_enables_dev_tools() {
        let repo = repo_root();
        let mut offenders = Vec::new();

        let mut workflows: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(repo.join(".github/workflows")) {
            for entry in entries.flatten() {
                let path = entry.path();
                let ext = path.extension().and_then(|e| e.to_str());
                if matches!(ext, Some("yml") | Some("yaml")) {
                    workflows.push(path);
                }
            }
        }
        assert!(
            !workflows.is_empty(),
            "no workflows found — this guard would pass by scanning nothing"
        );

        for path in &workflows {
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            for (n, line) in text.lines().enumerate() {
                let enables = line.contains("--features") || line.contains("tauri_args");
                if enables && line.contains("dev-tools") {
                    offenders.push(format!("{name}:{}: {}", n + 1, line.trim()));
                }
            }
        }

        let manifest = std::fs::read_to_string(repo.join("src-tauri/Cargo.toml"))
            .expect("read src-tauri/Cargo.toml");
        for line in manifest.lines() {
            let l = line.trim();
            // `dev-tools = []` is the declaration; `default = [...]` or any
            // other feature listing it is what would turn it on.
            if l.starts_with("dev-tools =") {
                continue;
            }
            if l.contains("\"dev-tools\"") && !l.starts_with('#') {
                offenders.push(format!("Cargo.toml: {l}"));
            }
        }

        assert!(
            offenders.is_empty(),
            "a build recipe enables `dev-tools`, which carries a route that \
             executes a caller-chosen script. See PLAN.md P36.4:\n  {}",
            offenders.join("\n  ")
        );
    }

    /// Nothing reaches a third-party AI provider without passing the consent
    /// gate — PLAN P36.13, App Review 5.1.2(i).
    ///
    /// > You must clearly disclose where personal data will be shared with
    /// > third parties, **including with third-party AI**, and obtain explicit
    /// > permission before doing so. […] Apps that share user data without
    /// > user consent […] may be removed from sale.
    ///
    /// The gate lives at one choke point — `LLMClient.query`, just before the
    /// remote branch — precisely so no call site has to remember it. This test
    /// pins that arrangement, because the realistic regression is not someone
    /// deleting the gate; it is someone adding a *second* path to a provider
    /// and never learning the first one existed.
    ///
    /// If you are here because this failed: route the new path through
    /// `ensureThirdPartyConsent(providerId, baseUrl)` before it sends
    /// anything. Do not add the file to an exemption list — an unconsented
    /// egress path is the thing the guideline penalises.
    #[test]
    fn no_third_party_ai_call_bypasses_the_consent_gate() {
        let root = repo_root().join("src/lib/llm");
        let client = root.join("client.ts");
        let text = std::fs::read_to_string(&client).expect("read src/lib/llm/client.ts");

        assert!(
            text.contains("ensureThirdPartyConsent("),
            "the LLM client no longer calls the consent gate — every remote \
             request would now leave without permission. See PLAN.md P36.13."
        );

        // The gate has to sit *before* the request, not merely be imported.
        let gate_at = text
            .find("await ensureThirdPartyConsent(")
            .expect("the gate must be awaited, not just imported");
        let first_post = text
            .find("/chat/completions")
            .expect("client.ts posts to /chat/completions; if that moved, re-point this guard");
        assert!(
            gate_at < first_post,
            "the consent gate runs after the request is built — it must come first"
        );

        // And the module it depends on has to still be there.
        assert!(
            root.join("thirdPartyConsent.ts").exists(),
            "src/lib/llm/thirdPartyConsent.ts is gone; the gate cannot work"
        );
    }

    /// The private-backend surfaces stay out of shipped builds.
    ///
    /// PLAN P36.16. `aitoolkit` is an HTTP client for
    /// backends that live in private repos, so for every user who is not on
    /// the dev team they are tabs that connect to nothing — Guideline 2.1,
    /// the same failure as the dead OCR tab.
    ///
    /// `aitoolkit` carries more than dead weight, which is why it is pinned
    /// rather than left to judgement: it is the app's only
    /// image-generation surface and its only *unwatermarked* audio surface
    /// (`/api/tts/synthesize`, classified as such in
    /// `the_aitoolkit_client_exposes_no_unclassified_endpoint` above).
    /// Shipping it re-opens the third-party-AI consent and age-rating
    /// questions (P36.13, P36.14) for a feature nobody outside this team
    /// can reach.
    ///
    /// If you are here because this test failed: enabling one of these for
    /// a release means answering Apple's AI questionnaire differently. That
    /// is a decision, not a build fix.
    #[test]
    fn no_build_recipe_enables_a_private_backend_surface() {
        let repo = repo_root();
        let mut offenders = Vec::new();
        let gated = ["aitoolkit"];

        let mut workflows: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(repo.join(".github/workflows")) {
            for entry in entries.flatten() {
                let path = entry.path();
                let ext = path.extension().and_then(|e| e.to_str());
                if matches!(ext, Some("yml") | Some("yaml")) {
                    workflows.push(path);
                }
            }
        }
        assert!(
            !workflows.is_empty(),
            "no workflows found — this guard would pass by scanning nothing"
        );

        for path in &workflows {
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            for (n, line) in text.lines().enumerate() {
                let enables = line.contains("--features") || line.contains("tauri_args");
                if !enables {
                    continue;
                }
                // `cargo test` may enable these, and should. The requirement
                // is "not shipped", not "never compiled" — unlike
                // `dev-tools`, this is code we want kept working, and a
                // 2,820-line client that CI never type-checks rots. What
                // must stay clean is anything that produces an artifact:
                // `tauri_args` (bundling) and `cargo build`.
                if line.contains("cargo test") {
                    continue;
                }
                for feature in gated {
                    // Match the feature as a list element, not as a
                    // substring: `cloud-backup` must not be found inside a
                    // hypothetical `cloud-backup-tests`, and `aitoolkit`
                    // must not match a longer name either.
                    let named = line
                        .split(|c: char| c == ',' || c == ' ' || c == '\'' || c == '"')
                        .any(|token| token == feature);
                    if named {
                        offenders.push(format!("{name}:{}: {}", n + 1, line.trim()));
                    }
                }
            }
        }

        let manifest = std::fs::read_to_string(repo.join("src-tauri/Cargo.toml"))
            .expect("read src-tauri/Cargo.toml");
        for line in manifest.lines() {
            let l = line.trim();
            if l.starts_with('#') {
                continue;
            }
            for feature in gated {
                // The declaration itself (`aitoolkit = []`) is fine; another
                // feature listing it in its array is what turns it on.
                if l.starts_with(&format!("{feature} =")) {
                    continue;
                }
                if l.contains(&format!("\"{feature}\"")) {
                    offenders.push(format!("Cargo.toml: {l}"));
                }
            }
        }

        assert!(
            offenders.is_empty(),
            "a build recipe enables a private-backend surface. This reaches a \
             backend no user outside this team can run — see PLAN.md \
             P36.16:\n  {}",
            offenders.join("\n  ")
        );
    }

    /// The Mac App Store SKU differs from the `.dmg` by one feature.
    ///
    /// Pinned because the split is easy to undo by accident: someone adds a
    /// dependency to `desktop-mas` to fix a build, and the two SKUs quietly
    /// stop being the same product. `desktop-mas` must be `desktop` plus the
    /// native drives — never `sidecars`, which is the whole point, and never
    /// a third thing the `.dmg` does not also have.
    #[test]
    fn the_mac_app_store_sku_is_desktop_minus_spawning() {
        let manifest = std::fs::read_to_string(repo_root().join("src-tauri/Cargo.toml"))
            .expect("read src-tauri/Cargo.toml");
        let line = manifest
            .lines()
            .find(|l| l.trim_start().starts_with("desktop-mas"))
            .expect("`desktop-mas` is the Mac App Store feature; it must exist");

        assert!(
            !line.contains("sidecars"),
            "`desktop-mas` enables `sidecars`, so the sandboxed build now \
             spawns processes and is not submittable: {line}"
        );
        assert!(
            line.contains("desktop"),
            "`desktop-mas` must build on `desktop`: {line}"
        );

        // The native drive clients must be *reachable* from `desktop-mas`,
        // not necessarily named on its line. They moved into `desktop`
        // itself when the Python-CLI drives were retired, so requiring them
        // literally here would fail on a topology that satisfies the
        // invariant more strongly than before: there is no longer a
        // subprocess drive for a sandboxed build to avoid.
        let desktop_line = manifest
            .lines()
            .find(|l| l.trim_start().starts_with("desktop ="))
            .expect("`desktop` feature must exist");
        for required in ["drive-filen-native", "drive-internxt-native"] {
            assert!(
                line.contains(required) || desktop_line.contains(required),
                "`{required}` is reachable from neither `desktop-mas` nor \
                 `desktop`, so the sandboxed build has no Filen/Internxt \
                 transport at all:\n  desktop-mas = {line}\n  desktop = {desktop_line}"
            );
        }

        // And `sidecars` must not have crept into `default`, which would put
        // the spawn paths into every build including mobile.
        for l in manifest.lines() {
            let l = l.trim();
            if l.starts_with("default") && l.contains("sidecars") {
                panic!("`sidecars` is a default feature: {l}");
            }
        }
    }

    /// Licence consent is per model, all the way down to CrispEmbed.
    ///
    /// The user consents to one model key in the GUI. That must reach
    /// CrispEmbed's own download gate as that one model's licence tag for that
    /// one call (`license_consent::resolve_registry_model`), never as
    /// `CRISPEMBED_ACCEPT_LICENSE`: the variable is process-wide, races with
    /// other threads, and accepts every model sharing the tag — or every
    /// restricted model at all with `all`.
    ///
    /// If you are here because this test failed: do not set the variable to
    /// make a download work. Route the call through `resolve_registry_model`.
    #[test]
    fn licence_consent_never_becomes_a_native_blanket() {
        for path in workspace_rust_sources() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for (n, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                assert!(
                    !code.contains("CRISPEMBED_ACCEPT_LICENSE"),
                    "{}:{} touches CRISPEMBED_ACCEPT_LICENSE: {line}",
                    path.display(),
                    n + 1
                );
            }
        }

        let consent = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/index/license_consent.rs"),
        )
        .expect("read license_consent.rs");
        assert!(
            consent.contains("resolve_model_accepting(name, auto_download, &spdx)"),
            "restricted registry models must reach CrispEmbed with their own licence tag"
        );
        assert!(
            consent.contains(r#"if spdx == "all" || spdx == "*""#),
            "the per-model path must refuse a blanket licence tag"
        );

        let commands = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/index/tauri_commands.rs"),
        )
        .expect("read tauri_commands.rs")
        // A Windows checkout has CRLF endings; the body is sliced at "\n}\n".
        .replace("\r\n", "\n");
        let start = commands
            .find("pub async fn embedder_download_registry_model(")
            .expect("the GUI registry download command moved; re-point this guard");
        let body = &commands[start..start + commands[start..].find("\n}\n").unwrap_or(0)];
        assert!(body.contains("license_consent::resolve_registry_model(&name"));
        assert!(!body.contains("CrispEmbed::resolve_model("));
    }

    /// The generic registry-download consent dialog names the model the user
    /// picked, its licence and its terms — not the Jina-v5 / CC-BY-NC-4.0
    /// sentence, which is only correct for the Jina dialogs.
    #[test]
    fn generic_licence_dialog_is_built_for_the_selected_model() {
        let root = repo_root();
        let settings = std::fs::read_to_string(root.join("src/lib/components/Settings.svelte"))
            .expect("read Settings.svelte");
        let start = settings
            .find("async function downloadRegistryModel")
            .expect("downloadRegistryModel moved; re-point this guard");
        let end = start
            + settings[start..]
                .find("function selectRegistryModel")
                .expect("end marker");
        let body = &settings[start..end];
        assert!(
            body.contains("buildLicenseConsentDialog("),
            "dialog must be built per model"
        );
        assert!(
            body.contains("'embedder_model_license_info'"),
            "dialog must use the model's real licence info"
        );
        assert!(
            !body.contains("non_commercial_confirm"),
            "the Jina-specific text must not be the generic dialog"
        );

        let i18n = std::fs::read_to_string(root.join("src/lib/i18n.svelte.ts")).expect("read i18n");
        let confirms: Vec<&str> = i18n
            .lines()
            .filter(|l| l.trim_start().starts_with("registry_license_confirm:"))
            .collect();
        assert_eq!(confirms.len(), 2, "EN and DE both carry the generic text");
        for line in confirms {
            assert!(
                line.contains("{model}") && line.contains("{license}"),
                "{line}"
            );
            assert!(!line.to_ascii_lowercase().contains("jina"), "{line}");
        }
    }

    /// Every `.svelte` file under the frontend `src/`.
    fn svelte_sources() -> Vec<PathBuf> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("src-tauri has a parent")
            .join("src");
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("svelte") {
                    out.push(path);
                }
            }
        }
        out
    }

    /// The client calls that return model-generated content. Calling any of
    /// them makes the calling view an Art 50 surface.
    ///
    /// **Two clients, not one.** The first five are `AIToolkitClient` methods —
    /// a remote HTTP backend. `llmClient.query(` is the *local* path
    /// (`src/lib/llm/client.ts` → `POST /chat/completions`), and it is the one
    /// the app actually leans on: chat answers, batch metadata, the Settings
    /// benchmark. It was missing from this list until the 2026-08-02 audit,
    /// which meant `Chat.svelte` — the flagship generative surface — matched no
    /// needle and was reviewed by nobody. Its badge and gate were correct, but
    /// by hand: deleting either would have passed CI.
    ///
    /// That is the § 5 lesson recurring one layer in. The first version of this
    /// guard was scoped to the wrong *tree* (Rust, not Svelte); this one was
    /// scoped to the wrong *client* (remote, not local). When adding a
    /// generative call anywhere, add its needle here first.
    const GENERATIVE_CALLS: [&str; 6] = [
        ".chat(",
        ".translate(",
        ".vision(",         // captioning — generated text about an image
        ".generateImage(",  // synthetic image
        ".tts(",            // synthetic audio, marked by the backend in-band
        "llmClient.query(", // the local LLM — chat, batch metadata, benchmark
    ];

    /// Art 50: a view that generates content must disclose it and must satisfy
    /// the intended-purpose gate.
    ///
    /// The Rust-only guard above cannot see this class of surface at all: the
    /// AIToolkit panels are TypeScript calling a remote HTTP backend, so no
    /// Rust identifier appears and no Rust command is involved. That is exactly
    /// how a fully wired image-generation and (unwatermarked) speech-synthesis
    /// surface shipped while `docs/ai-act.md` recorded both as absent — found
    /// in the 2026-08-01 audit.
    ///
    /// If you are here because this test failed: you added a generative call to
    /// a view that carries neither `AiGeneratedBadge` nor `IntendedPurposeGate`.
    /// Add both — do not add the file to an exemption list.
    #[test]
    fn every_generative_frontend_surface_discloses_and_gates() {
        let mut offenders = Vec::new();
        for path in svelte_sources() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let calls: Vec<&str> = GENERATIVE_CALLS
                .iter()
                .copied()
                .filter(|needle| text.contains(needle))
                .collect();
            if calls.is_empty() {
                continue;
            }
            let mut missing = Vec::new();
            if !text.contains("AiGeneratedBadge") {
                missing.push("AiGeneratedBadge");
            }
            if !text.contains("IntendedPurposeGate") {
                missing.push("IntendedPurposeGate");
            }
            if !missing.is_empty() {
                offenders.push(format!(
                    "{}: generates via {} but lacks {}",
                    path.display(),
                    calls.join(", "),
                    missing.join(" + ")
                ));
            }
        }
        assert!(
            offenders.is_empty(),
            "an undisclosed generative surface reached the frontend — see \
             docs/ai-act.md before changing this test:\n  {}",
            offenders.join("\n  ")
        );
    }

    /// Art 50(2): a marked artifact is only marked if the client actually uses
    /// the marked copy.
    ///
    /// The AIToolkit backend marks every generated image and returns the marked
    /// bytes in `b64_json`, keeping the provider's ORIGINAL (unmarked) `url`
    /// alongside it — explicitly "so the client never has to be trusted to mark
    /// on download". CrispSorter then did `img?.url ?? img?.b64_json`, which
    /// prefers the unmarked original and throws the marking away. The output was
    /// unmarked in the one place it counts: the file the user saves.
    ///
    /// Nothing about that reads as a compliance bug at review time — it looks
    /// like ordinary "prefer a URL over a data blob". So it is pinned: the image
    /// source must come from `markedImageSrc`, which encodes the preference once.
    #[test]
    fn generated_images_are_taken_from_the_marked_copy() {
        let mut offenders = Vec::new();
        for path in svelte_sources() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if !text.contains(".generateImage(") {
                continue;
            }
            if !text.contains("markedImageSrc") {
                offenders.push(format!(
                    "{}: generates images without markedImageSrc",
                    path.display()
                ));
            }
            // The specific shape that caused this: reaching for `.url` first.
            if text.contains("?.url ??") || text.contains(".url ?? ") {
                offenders.push(format!(
                    "{}: prefers the unmarked provider url over the marked b64_json",
                    path.display()
                ));
            }
        }
        assert!(
            offenders.is_empty(),
            "a generated image is being shown from the unmarked source — see \
             docs/ai-act.md § 5:\n  {}",
            offenders.join("\n  ")
        );
    }

    /// A new backend endpoint is how the *next* unaudited generative surface
    /// arrives — the client gains a method, a view calls it, and nothing in the
    /// tree records whether its output is generated or merely rendered.
    ///
    /// So the client's endpoint list is pinned. Adding one fails here until
    /// somebody classifies it and, if it generates content, adds its call to
    /// `GENERATIVE_CALLS` above so the disclosure guard covers it.
    #[test]
    fn the_aitoolkit_client_exposes_no_unclassified_endpoint() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("src-tauri has a parent")
            .join("src/lib/aitoolkit.ts");
        let text = std::fs::read_to_string(&path).expect("read src/lib/aitoolkit.ts");

        // Endpoints reviewed on 2026-08-01, and what each returns.
        let reviewed = [
            "/api/health",             // status — not content
            "/api/config",             // capability probe — not content
            "/api/auth/login",         // auth — not content
            "/api/providers",          // capability probe — not content
            "/api/extract",            // renders text already in the file
            "/api/ocr",                // renders pixels
            "/api/transcription/sync", // renders real audio
            "/api/chat/completions",   // GENERATES text
            "/api/translate/text",     // GENERATES text
            "/api/vision/analyze",     // GENERATES text (captioning)
            "/api/images/generate",    // GENERATES images
            "/api/tts/synthesize",     // GENERATES audio (no watermark)
        ];

        let mut unknown = Vec::new();
        for (idx, _) in text.match_indices("/api/") {
            let rest = &text[idx..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || "/_-.".contains(c)))
                .unwrap_or(rest.len());
            let endpoint = &rest[..end];
            if !reviewed.contains(&endpoint) && !unknown.contains(&endpoint.to_string()) {
                unknown.push(endpoint.to_string());
            }
        }

        assert!(
            unknown.is_empty(),
            "the AIToolkit client reaches an endpoint no audit has classified. \
             Decide whether it returns generated content; if it does, add its \
             call to GENERATIVE_CALLS and mark the surface. See \
             docs/ai-act.md:\n  {}",
            unknown.join("\n  ")
        );
    }

    /// The scan has to actually be looking at files, or the assertion above is
    /// vacuously true and would keep passing after a refactor moved `src/`.
    #[test]
    fn the_source_scan_finds_the_tree_it_is_meant_to_guard() {
        let sources = rust_sources_except_self();
        assert!(
            sources.len() > 50,
            "expected the crate's source tree, found {} files — the guard above \
             would pass for the wrong reason",
            sources.len()
        );
        assert!(
            sources.iter().any(|p| p.ends_with("asr/mod.rs")),
            "asr/mod.rs is where synthesis lives; if it is not in the scan the \
             guard is not guarding anything"
        );

        // Same for the frontend scan. A moved or renamed `src/` would make the
        // disclosure guard pass by finding nothing at all.
        let views = svelte_sources();
        assert!(
            views.len() > 15,
            "expected the frontend component tree, found {} .svelte files",
            views.len()
        );
        assert!(
            views
                .iter()
                .any(|p| p.ends_with("AIToolkitCapability.svelte")),
            "AIToolkitCapability.svelte is the surface that generates images and \
             unwatermarked speech; if it is not in the scan the guard is not \
             guarding anything"
        );
        assert!(
            views.iter().any(|p| {
                std::fs::read_to_string(p)
                    .map(|t| GENERATIVE_CALLS.iter().any(|n| t.contains(n)))
                    .unwrap_or(false)
            }),
            "no view matched any generative call — the needles have drifted from \
             the client's method names and the guard now passes vacuously"
        );

        // `generated_images_are_taken_from_the_marked_copy` only inspects files
        // containing `.generateImage(`. If that string stops appearing — renamed
        // method, moved call — the guard reviews nothing and reports success,
        // which is precisely the state that let the unmarked-url bug ship.
        assert!(
            views.iter().any(|p| {
                std::fs::read_to_string(p)
                    .map(|t| t.contains(".generateImage("))
                    .unwrap_or(false)
            }),
            "no view calls .generateImage() — the marked-image guard is inspecting \
             nothing; re-point it at wherever image generation moved"
        );

        // "At least one view matches" is a weak floor: it was satisfied by the
        // AIToolkit panels for the whole time Chat.svelte matched nothing. Name
        // the surface that must always be covered, so the needles cannot drift
        // off the app's primary generative path while the guard still reports
        // success on a secondary one.
        let chat = views
            .iter()
            .find(|p| p.ends_with("Chat.svelte"))
            .expect("Chat.svelte is in the component tree");
        let chat_text = std::fs::read_to_string(chat).expect("read Chat.svelte");
        assert!(
            GENERATIVE_CALLS.iter().any(|n| chat_text.contains(n)),
            "Chat.svelte matches no generative needle. It is the app's main \
             generative surface, so either the local client was renamed (update \
             GENERATIVE_CALLS) or chat moved — and until then the disclosure \
             guard is not looking at it. See docs/ai-act.md § 5."
        );
    }

    /// The disclosure guard reads `.svelte` files, because a badge belongs on a
    /// view. But `llmClient.query(` is reachable from plain `.ts` too, and a
    /// generative call in a module has no badge to carry — so the guard above
    /// cannot express the invariant for those callers.
    ///
    /// So they are pinned by name instead. `batch/store.svelte.ts` drives batch
    /// metadata inference and its output is disclosed where it is *rendered*,
    /// in `BatchReview.svelte`. A new module-level caller has no such story
    /// until somebody writes one, which is the point of failing here.
    #[test]
    fn no_unreviewed_module_generates_text() {
        let root = repo_root().join("src");
        let reviewed = ["store.svelte.ts"];
        let mut offenders = Vec::new();
        let mut stack = vec![root];
        let mut scanned = 0usize;
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(|e| e.to_str()) != Some("ts") {
                    continue;
                }
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                // client.ts *defines* the method; it is not a caller.
                if name == "client.ts" {
                    continue;
                }
                scanned += 1;
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                if text.contains("llmClient.query(") && !reviewed.contains(&name) {
                    offenders.push(path.display().to_string());
                }
            }
        }
        assert!(
            scanned > 5,
            "the .ts scan found {scanned} files — too few to be real"
        );
        assert!(
            offenders.is_empty(),
            "a module generates text and no audit has said where that output is \
             disclosed. Add the disclosure at the view that renders it, then add \
             the module here. See docs/ai-act.md § 2b:\n  {}",
            offenders.join("\n  ")
        );
    }
}
