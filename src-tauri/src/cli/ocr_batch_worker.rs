//! Resident, text-only OCR subprocess protocol. One request at a time keeps the
//! existing non-Sync native pipeline safe; the same process reuses the loaded
//! contexts on subsequent requests with matching settings. Controllers own
//! durable checkpointing, request timeouts, retries and sharding.
use super::{dispatch_ocr, ocr_options, Cli, Command, OutFormat};
use clap::{CommandFactory, FromArgMatches};
use super::ocr_worker_protocol::{serve, Request};
use serde_json::Value;
use std::io::IsTerminal;

const MAX_REQUEST_ARGS: usize = 128;
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

fn request_cli(parser: &mut clap::Command, request: &Request) -> Result<(Cli, std::collections::HashSet<String>), String> {
    if !request.path.is_absolute() || !request.path.is_file() {
        return Err("path must identify an absolute local regular file".into());
    }
    if request.args.len() > MAX_REQUEST_ARGS {
        return Err("too many OCR arguments".into());
    }
    // Parse the existing complete CLI grammar rather than maintaining a
    // separate, inevitably drifting copy of model and preprocessing flags.
    let mut args = vec![std::ffi::OsString::from("crispsorter"), "ocr".into(), request.path.as_os_str().to_owned()];
    args.extend(request.args.iter().map(|arg| std::ffi::OsString::from(arg.as_str())));
    let matches = parser.try_get_matches_from_mut(args).map_err(|error| error.to_string())?;
    for name in ["format", "log_verbosity", "accept_license", "yes", "offline", "accept_intended_purpose"] {
        if matches.value_source(name) == Some(clap::parser::ValueSource::CommandLine) {
            return Err(format!("process-global flag '{name}' must be set on the worker command, not on a request"));
        }
    }
    let explicit = matches.subcommand_matches("ocr")
        .map(ocr_options::explicit_options).unwrap_or_default();
    let cli = Cli::from_arg_matches(&matches).map_err(|error| error.to_string())?;
    let Command::Ocr { ref render, ref out, pdfa, ref stamp, .. } = cli.command else {
        return Err("expected OCR request".into());
    };
    if render != "text" || out.is_some() || pdfa || stamp.is_some() {
        return Err("worker accepts only text output, without --out, --pdfa or --stamp".into());
    }
    Ok((cli, explicit))
}

fn recognize(parser: &mut clap::Command, request: &Request) -> Result<Value, String> {
    let (cli, explicit) = request_cli(parser, request)?;
    let mut response = None;
    dispatch_ocr(cli.command, OutFormat::Json, explicit, Some(&mut response))?;
    let response = response.ok_or_else(|| "OCR returned no result payload".to_string())?;
    if response["text"].as_str().map_or(true, |s| s.len() > MAX_TEXT_BYTES) {
        return Err("OCR text exceeded the worker response limit".into());
    }
    Ok(response)
}

pub(super) fn run() -> Result<(), String> {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err("ocr-batch-worker expects redirected NDJSON stdin, not an interactive terminal".into());
    }
    let mut parser = Cli::command();
    serve(stdin.lock(), std::io::stdout().lock(), |request| recognize(&mut parser, request))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worker_rejects_process_flags_and_file_output_before_recognition() {
        // The large CLI parser requires the same stack accommodation as the CLI
        // itself and the existing clap-tree tests.
        std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(|| {
            let file = tempfile::NamedTempFile::new().unwrap();
            let path = file.path().canonicalize().unwrap();
            let mut parser = Cli::command();
            for (args, expected) in [
                (vec!["--offline"], "process-global flag"),
                (vec!["--accept-license"], "process-global flag"),
                (vec!["--download-models"], "process-global flag"),
                (vec!["--format", "json"], "process-global flag"),
                (vec!["--render", "hocr"], "only text output"),
                (vec!["--out", "never-created.txt"], "only text output"),
            ] {
                let request = Request { id: "p".into(), path: path.clone(), args: args.into_iter().map(str::to_owned).collect() };
                let result = recognize(&mut parser, &request).unwrap_err();
                assert!(result.contains(expected), "{result}");
            }
            let journal = tempfile::tempdir().unwrap();
            let journal = journal.path().canonicalize().unwrap();
            let request = Request {
                id: "j".into(),
                path: path.clone(),
                args: vec!["--stream-pages".into(), "--page-journal".into(), journal.to_string_lossy().into_owned()],
            };
            let (cli, _) = request_cli(&mut parser, &request).unwrap();
            let Command::Ocr { ref render, stream_pages, ref page_journal, ref out, pdfa, ref stamp, .. } =
                cli.command
            else {
                panic!("expected OCR request");
            };
            assert_eq!(render, "text");
            assert!(stream_pages);
            assert_eq!(page_journal.as_deref(), Some(journal.as_path()));
            assert!(out.is_none() && !pdfa && stamp.is_none());
            let missing = Request { id: "m".into(), path: path.with_extension("missing"), args: vec![] };
            assert!(recognize(&mut parser, &missing).unwrap_err().contains("regular file"));
        }).unwrap().join().unwrap();
    }
}
