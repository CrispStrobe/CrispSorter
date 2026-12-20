//! Isolated Paddle process. Do not link the desktop runtime into this binary.
use clap::Parser;
use std::path::PathBuf;

#[path = "../../../../src-tauri/src/cli/ocr_paddle.rs"]
mod ocr_paddle;
#[path = "../../../../src-tauri/src/cli/ocr_worker_protocol.rs"]
mod ocr_worker_protocol;

#[allow(dead_code)]
#[path = "../../../../src-tauri/src/extractors/image_input.rs"]
pub mod image_input;
#[allow(dead_code)]
#[path = "../../../../src-tauri/src/extractors/page_source.rs"]
pub mod page_source;
mod extractors {
    pub use super::page_source;
    pub use super::image_input;
}

#[derive(Parser)]
enum Args {
    OcrBatchWorker {
        #[arg(long)]
        paddle_profile: PathBuf,
        #[arg(long)]
        offline: bool,
    },
}

fn main() -> Result<(), String> {
    let Args::OcrBatchWorker { paddle_profile, .. } = Args::parse();
    ocr_paddle::run(&paddle_profile)
}

// Also exercise the parent CLI's process boundary in the isolated CI target.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../../src-tauri/src/cli/ocr_paddle_process.rs"]
mod ocr_paddle_process;
