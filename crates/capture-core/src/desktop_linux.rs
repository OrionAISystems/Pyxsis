use crate::{store, store::Artifact, Region};
use anyhow::{bail, Context, Result};
use ashpd::desktop::{screenshot::Screenshot, ResponseError};
use std::{
    fs::{self, File},
    io::{self, BufReader, Read, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

pub fn init_dpi() {}

pub fn replace_file(from: &Path, to: &Path) -> Result<()> {
    fs::rename(from, to)?;
    Ok(())
}

pub fn open_path(path: &Path) -> Result<()> {
    let status = Command::new("xdg-open")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("Could not run xdg-open")?;
    if !status.success() {
        bail!("Could not open the requested capture path");
    }
    Ok(())
}

pub(crate) fn copy_png(mut png: File) -> Result<()> {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        bail!("A Wayland session is required to copy the image");
    }
    png.rewind()?;
    let status = Command::new("wl-copy")
        .args(["--type", "image/png"])
        .stdin(png)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("Could not run wl-copy")?;
    if !status.success() {
        bail!("Could not copy the image to the Wayland clipboard");
    }
    Ok(())
}

pub fn resolve(
    _monitor: Option<usize>,
    _window: Option<&str>,
    _region: Option<Region>,
) -> Result<Region> {
    bail!("Wayland targets are selected by the desktop portal. Use capture --select.")
}

pub fn screenshot(_region: Region, _output: Option<PathBuf>, _clipboard: bool) -> Result<Artifact> {
    bail!("Wayland targets are selected by the desktop portal. Use capture --select.")
}

pub fn select_region() -> Result<Option<Region>> {
    bail!("Wayland does not return desktop coordinates from its screenshot portal")
}

pub fn select_screenshot(output: Option<PathBuf>, clipboard: bool) -> Result<Option<Artifact>> {
    let path = store::output_path("screenshot", output)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let response = runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(120), async {
            let connection = ashpd::zbus::Connection::session().await?;
            let app_id = "com.orionaisystems.pyxsis"
                .parse()
                .expect("valid application ID");
            if ashpd::register_host_app_with_connection(connection.clone(), app_id)
                .await
                .is_err()
            {
                store::log_event(
                    "capture.portal_identity_unavailable",
                    "Install the Pyxsis desktop entry to identify capture requests",
                );
            }
            Screenshot::request()
                .connection(Some(connection))
                .interactive(true)
                .send()
                .await?
                .response()
        })
        .await
    })?;
    let screenshot = match response {
        Ok(screenshot) => screenshot,
        Err(ashpd::Error::Response(ResponseError::Cancelled)) => return Ok(None),
        Err(error) => return Err(error).context("Wayland screenshot portal failed"),
    };
    let source = url::Url::parse(screenshot.uri().as_str())?
        .to_file_path()
        .map_err(|()| anyhow::anyhow!("Screenshot portal returned a non-local image"))?;
    save_screenshot(&source, path, clipboard).map(Some)
}

fn save_screenshot(source: &Path, path: PathBuf, clipboard: bool) -> Result<Artifact> {
    const MAX_PNG_BYTES: u64 = 200 * 1024 * 1024;
    if !fs::metadata(source)?.is_file() {
        bail!("Screenshot portal returned a path that is not a regular file");
    }
    let mut source = File::open(source)?;
    let metadata = source.metadata()?;
    if !metadata.is_file() || metadata.len() > MAX_PNG_BYTES {
        bail!("Screenshot portal returned an invalid or oversized file");
    }
    let (width, height) = {
        let reader = png::Decoder::new(BufReader::new(&mut source)).read_info()?;
        let info = reader.info();
        (info.width, info.height)
    };
    let image = Region {
        x: 0,
        y: 0,
        width,
        height,
    };
    image.validate(image)?;
    source.rewind()?;
    let parent = path.parent().context("Output has no parent")?;
    let mut pending = tempfile::NamedTempFile::new_in(parent)?;
    let bytes = io::copy(&mut source.take(MAX_PNG_BYTES + 1), pending.as_file_mut())?;
    if bytes > MAX_PNG_BYTES {
        bail!("Screenshot portal returned an oversized file");
    }
    pending.as_file().sync_all()?;
    let output = pending.persist_noclobber(&path)?;
    let mut warnings = Vec::new();
    if clipboard {
        if let Err(error) = copy_png(output) {
            warnings.push(error.to_string());
        }
    }
    let artifact = Artifact {
        id: uuid::Uuid::new_v4().to_string(),
        kind: "screenshot".into(),
        path,
        bytes,
        width,
        height,
        created_at: store::now(),
        duration_ms: None,
        system_audio: false,
        warnings,
        region: None,
        coordinate_space: "image_pixels".into(),
    };
    store::remember(&artifact)?;
    store::log_event("capture.saved", &artifact.id);
    Ok(artifact)
}
