//! Shared bounded NDJSON transport for the text and experimental document workers.
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::time::Instant;

const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const MAX_ID_BYTES: usize = 256;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    pub(super) id: String,
    pub(super) path: PathBuf,
    #[serde(default)]
    pub(super) args: Vec<String>,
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
            if !seen {
                return Ok(Frame::Eof);
            }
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
        if end.is_some() {
            break;
        }
    }
    Ok(if oversize {
        Frame::Oversize
    } else {
        Frame::Line(line)
    })
}

fn error(id: Option<&str>, message: String, started: Instant) -> Value {
    json!({"id": id, "ok": false, "error": message, "elapsed_ms": started.elapsed().as_millis() as u64})
}

fn handle(frame: Frame, recognize: &mut impl FnMut(&Request) -> Result<Value, String>) -> Value {
    let started = Instant::now();
    let line = match frame {
        Frame::Line(line) => line,
        Frame::Oversize => {
            return error(
                None,
                "request exceeds the NDJSON line limit".into(),
                started,
            )
        }
        Frame::Eof => unreachable!("EOF is handled by the read loop"),
    };
    let request: Request = match serde_json::from_slice(&line) {
        Ok(request) => request,
        Err(e) => return error(None, format!("invalid request: {e}"), started),
    };
    if request.id.trim().is_empty() || request.id.len() > MAX_ID_BYTES {
        return error(
            None,
            "request id must be nonempty and at most 256 bytes".into(),
            started,
        );
    }
    match recognize(&request) {
        Ok(mut response) => {
            response["id"] = json!(request.id);
            // A partial page includes the original block evidence and error.
            if response.get("ok").is_none() {
                response["ok"] = json!(true);
            }
            response["elapsed_ms"] = json!(started.elapsed().as_millis() as u64);
            response
        }
        Err(message) => error(Some(&request.id), message, started),
    }
}

pub(super) fn serve(
    mut reader: impl BufRead,
    mut writer: impl Write,
    mut recognize: impl FnMut(&Request) -> Result<Value, String>,
) -> Result<(), String> {
    loop {
        let frame = read_frame(&mut reader, MAX_REQUEST_BYTES)
            .map_err(|e| format!("read OCR request: {e}"))?;
        if matches!(frame, Frame::Eof) {
            return Ok(());
        }
        let response = handle(frame, &mut recognize);
        let mut bytes =
            serde_json::to_vec(&response).map_err(|e| format!("serialize response: {e}"))?;
        if bytes.len() >= 16 * 1024 * 1024 {
            bytes = serde_json::to_vec(&json!({"id": response["id"], "ok": false,
                "error": "OCR response exceeded the NDJSON limit", "elapsed_ms": response["elapsed_ms"]}))
                .map_err(|e| e.to_string())?;
        }
        writer
            .write_all(&bytes)
            .map_err(|e| format!("write OCR response: {e}"))?;
        writer
            .write_all(b"\n")
            .and_then(|_| writer.flush())
            .map_err(|e| format!("flush OCR response: {e}"))?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};

    #[test]
    fn bounded_frame_drain_preserves_following_requests() {
        let mut reader = BufReader::with_capacity(3, Cursor::new(b"1234567890\n{}\n"));
        assert!(matches!(
            read_frame(&mut reader, 5).unwrap(),
            Frame::Oversize
        ));
        let Frame::Line(line) = read_frame(&mut reader, 5).unwrap() else {
            panic!("missing next frame");
        };
        assert_eq!(line, b"{}\n");
        assert!(matches!(read_frame(&mut reader, 5).unwrap(), Frame::Eof));
    }

    #[test]
    fn eof_without_newline_is_a_complete_frame() {
        let mut reader = Cursor::new(b"{}");
        let Frame::Line(line) = read_frame(&mut reader, 2).unwrap() else {
            panic!("missing frame");
        };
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
            if request.id == "b" {
                return Err("simulated failure".into());
            }
            Ok(json!({"text": request.path.to_string_lossy(), "engine":"fake", "chars":3}))
        })
        .unwrap();
        let lines: Vec<Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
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
}
