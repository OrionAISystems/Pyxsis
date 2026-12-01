use crate::Region;
use anyhow::{bail, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct Session {
    pub id: String,
    pub state: String,
    pub error: Option<String>,
}

pub fn check_supported() -> Result<()> {
    bail!(UNAVAILABLE)
}

pub const UNAVAILABLE: &str =
    "Recording requires a Wayland ScreenCast backend, which Pyxsis does not provide yet";

pub fn status() -> Result<Option<Session>> {
    Ok(None)
}

pub fn start(
    _worker: &Path,
    _region: Region,
    _output: Option<PathBuf>,
    _fps: u32,
    _system_audio: bool,
    _duration_limit: u32,
) -> Result<Session> {
    bail!(UNAVAILABLE)
}

pub fn stop() -> Result<Session> {
    bail!("No recording is active")
}

pub fn run_worker(_id: &str) -> Result<()> {
    check_supported()
}
