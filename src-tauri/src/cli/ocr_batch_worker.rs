//! Resident, text-only OCR subprocess protocol. One request at a time keeps the
//! existing non-Sync native pipeline safe; the same process reuses the loaded
//! contexts on subsequent requests with matching settings. Controllers own
//! durable checkpointing, request timeouts, retries and sharding.
use super::{dispatch_ocr, ocr_options, Cli, Command, OutFormat};
use clap::{CommandFactory, FromArgMatches};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::time::Instant;

const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const MAX_REQUEST_ARGS: usize = 128;
const MAX_ID_BYTES: usize = 256;
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: String,
    path: PathBuf,
    #[serde(default)]
    args: Vec<String>,
}

enum Frame {
    Eof,
    Oversize,
    Line(Vec<u8>),
}

/// Never allocate in proportion to an unbounded line; drain a rejected frame
/// before continuing so a bad request cannot poison later valid requests.
fn read_frame(reader: &mut impl BufRead, limit: usize) -> std::io::Result<Frame> {
    let mut line = Vec::new();
    let mut seen = false;
    let mut oversize = false;
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            if !seen { return Ok(Frame::Eof); }
            break;
        }
        seen = true;
        let end = buf.iter().position(|byte| *byte == b'\n');
        let n = end.map_or(buf.len(), |index| index + 1);
        if !oversize && n <= limit.saturating_sub(line.len()) {
            line.extend_from_slice(&buf[..n]);
        } else {
            oversize = true;
            line.clear();
        }
        reader.consume(n);
        if end.is_some() { break; }
    }
    Ok(if oversize { Frame::Oversize } else { Frame::Line(line) })
}

fn recognize(parser: &mut clap::Command, request: &Request) -> Result<Value, String> {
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
    let mut response = None;
    dispatch_ocr(cli.command, OutFormat::Json, explicit, Some(&mut response))?;
    let response = response.ok_or_else(|| "OCR returned no result payload".to_string())?;
    if response["text"].as_str().map_or(true, |s| s.len() > MAX_TEXT_BYTES) {
        return Err("OCR text exceeded the worker response limit".into());
    }
    Ok(response)
}

fn error(id: Option<&str>, message: String, started: Instant) -> Value {
    json!({"id": id, "ok": false, "error": message, "elapsed_ms": started.elapsed().as_millis() as u64})
}

fn handle(frame: Frame, recognize: &mut impl FnMut(&Request) -> Result<Value, String>) -> Value {
    let started = Instant::now();
    let line = match frame {
        Frame::Line(line) => line,
        Frame::Oversize => return error(None, "request exceeds the NDJSON line limit".into(), started),
        Frame::Eof => unreachable!("EOF is handled by the read loop"),
    };
    let request: Request = match serde_json::from_slice(&line) {
        Ok(request) => request,
        Err(e) => return error(None, format!("invalid request: {e}"), started),
    };
    if request.id.trim().is_empty() || request.id.len() > MAX_ID_BYTES {
        return error(None, "request id must be nonempty and at most 256 bytes".into(), started);
    }
    match recognize(&request) {
        Ok(mut response) => {
            response["id"] = json!(request.id);
            response["ok"] = json!(true);
            response["elapsed_ms"] = json!(started.elapsed().as_millis() as u64);
            response
        }
        Err(message) => error(Some(&request.id), message, started),
    }
}

fn serve(
    mut reader: impl BufRead,
    mut writer: impl Write,
    mut recognize: impl FnMut(&Request) -> Result<Value, String>,
) -> Result<(), String> {
    loop {
        let frame = read_frame(&mut reader, MAX_REQUEST_BYTES).map_err(|e| format!("read OCR request: {e}"))?;
        if matches!(frame, Frame::Eof) { return Ok(()); }
        let response = handle(frame, &mut recognize);
        serde_json::to_writer(&mut writer, &response).map_err(|e| format!("write OCR response: {e}"))?;
        writer.write_all(b"\n").and_then(|_| writer.flush())
            .map_err(|e| format!("flush OCR response: {e}"))?;
    }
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
    use std::io::{BufReader, Cursor};

    #[test]
    fn bounded_frame_drain_preserves_following_requests() {
        let mut reader = BufReader::with_capacity(3, Cursor::new(b"1234567890\n{}\n"));
        assert!(matches!(read_frame(&mut reader, 5).unwrap(), Frame::Oversize));
        let Frame::Line(line) = read_frame(&mut reader, 5).unwrap() else { panic!("missing next frame"); };
        assert_eq!(line, b"{}\n");
        assert!(matches!(read_frame(&mut reader, 5).unwrap(), Frame::Eof));
    }

    #[test]
    fn eof_without_newline_is_a_complete_frame() {
        let mut reader = Cursor::new(b"{}");
        let Frame::Line(line) = read_frame(&mut reader, 2).unwrap() else { panic!("missing frame"); };
        assert_eq!(line, b"{}");
        assert!(matches!(read_frame(&mut reader, 2).unwrap(), Frame::Eof));
    }

    #[test]
    fn one_worker_continues_after_bad_input_and_page_error() {
        let input = br#"{"id":"a","path":"one.png"}
not json
{"id":"b","path":"two.png"}
{"id":"c","path":"three.png"}
"#;
        let mut output = Vec::new();
        let mut calls = 0;
        serve(Cursor::new(input), &mut output, |request| {
            calls += 1;
            if request.id == "b" { return Err("simulated failure".into()); }
            Ok(json!({"text": request.path.to_string_lossy(), "engine":"fake", "chars":3}))
        }).unwrap();
        let lines: Vec<Value> = String::from_utf8(output).unwrap().lines()
            .map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(calls, 3);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0]["id"], "a");
        assert_eq!(lines[0]["ok"], true);
        assert_eq!(lines[0]["text"], "one.png");
        assert_eq!(lines[1]["id"], Value::Null);
        assert_eq!(lines[1]["ok"], false);
        assert_eq!(lines[2]["id"], "b");
        assert_eq!(lines[2]["error"], "simulated failure");
        assert_eq!(lines[3]["id"], "c");
        assert_eq!(lines[3]["ok"], true);
        assert!(lines.iter().all(|line| line["elapsed_ms"].is_u64()));
    }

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
            let missing = Request { id: "m".into(), path: path.with_extension("missing"), args: vec![] };
            assert!(recognize(&mut parser, &missing).unwrap_err().contains("regular file"));
        }).unwrap().join().unwrap();
    }
}
