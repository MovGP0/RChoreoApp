use std::io;
use std::path::Path;
use std::path::PathBuf;

use super::archive;
use super::runtime::ChoreoMainActionHandlers;

pub(super) struct Document {
    pub name: String,
    pub bytes: Vec<u8>,
}

impl Document {
    pub(super) fn from_path(path: Option<&str>, suffix: &str) -> io::Result<Option<Self>> {
        let Some(file) = path.filter(|s| archive::extension(s, suffix) && Path::new(s).is_file())
        else {
            return Ok(None);
        };
        let name = Path::new(file)
            .file_name()
            .ok_or(io::ErrorKind::InvalidInput)?
            .to_string_lossy()
            .into_owned();
        Ok(Some(Self {
            name,
            bytes: std::fs::read(file)?,
        }))
    }
}

#[derive(Default)]
pub(super) struct Media {
    pub archive: archive::Source,
    pub music: Option<Asset>,
    pub floor: Option<Asset>,
}

// Player and renderer consume a local path. Keep its backing resource alive for the session.
pub(super) struct Asset {
    pub name: String,
    pub path: String,
    #[cfg(not(target_arch = "wasm32"))]
    _file: tempfile::TempPath,
    #[cfg(target_arch = "wasm32")]
    pub bytes: Vec<u8>,
}

impl Asset {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn new(document: Document, suffix: &str) -> io::Result<Self> {
        use std::io::Write;
        let mut builder = tempfile::Builder::new();
        builder.suffix(suffix);
        #[cfg(target_os = "android")]
        let mut file = builder.tempfile_in(super::portable::cache_dir()?)?;
        #[cfg(not(target_os = "android"))]
        let mut file = builder.tempfile()?;
        file.write_all(&document.bytes)?;
        let file = file.into_temp_path();
        Ok(Self {
            name: document.name,
            path: file.to_string_lossy().into_owned(),
            _file: file,
        })
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn new(document: Document, suffix: &str) -> io::Result<Self> {
        let mime = if suffix == ".mp3" {
            "audio/mpeg"
        } else {
            "image/svg+xml"
        };
        let path = super::portable::object_url(&document.bytes, mime)?;
        Ok(Self {
            name: document.name,
            path,
            bytes: document.bytes,
        })
    }

    pub(super) fn document(&self) -> io::Result<Document> {
        #[cfg(target_arch = "wasm32")]
        let bytes = self.bytes.clone();
        #[cfg(not(target_arch = "wasm32"))]
        let bytes = std::fs::read(&self.path)?;
        Ok(Document {
            name: self.name.clone(),
            bytes,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for Asset {
    fn drop(&mut self) {
        let _ = web_sys::Url::revoke_object_url(&self.path);
    }
}

pub(super) fn destination(
    handlers: &ChoreoMainActionHandlers,
    suggestion: &Path,
) -> io::Result<Option<PathBuf>> {
    if let Some(pick) = &handlers.pick_save_path {
        return Ok(pick(suggestion));
    }
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    return Ok(suggestion.file_name().map(PathBuf::from));
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(super) fn write(path: &Path, bytes: Vec<u8>) -> io::Result<()> {
    use std::io::Write;
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    tmp.write_all(&bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
