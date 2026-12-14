use std::io;
use std::io::Cursor;
use std::io::Read;
use std::io::Write;
use std::path::Path;

use zip::CompressionMethod;
use zip::ZipArchive;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::files::Document;

// Keep provider paths and the source machine's directory layout out of the bundle.
pub(super) fn write(
    choreo: Document,
    music: Option<Document>,
    floor: Option<Document>,
) -> io::Result<Vec<u8>> {
    finish(
        ZipWriter::new(Cursor::new(Vec::new())),
        choreo,
        music,
        floor,
    )
}

fn finish(
    mut archive: ZipWriter<Cursor<Vec<u8>>>,
    choreo: Document,
    music: Option<Document>,
    floor: Option<Document>,
) -> io::Result<Vec<u8>> {
    for item in [Some(choreo), music, floor].into_iter().flatten() {
        let method = if extension(&item.name, "mp3") {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        archive.start_file(
            &item.name,
            SimpleFileOptions::default().compression_method(method),
        )?;
        archive.write_all(&item.bytes)?;
    }
    Ok(archive.finish()?.into_inner())
}

pub(super) fn extension(name: &str, suffix: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(suffix))
}

enum Payload {
    Choreography,
    Music,
    Floor,
}

fn payload(path: &Path) -> Option<Payload> {
    let name = path.file_name()?.to_str()?;
    if path.starts_with("__MACOSX") || name.starts_with("._") {
        None
    } else if extension(name, "choreo") {
        Some(Payload::Choreography)
    } else if extension(name, "mp3") {
        Some(Payload::Music)
    } else if extension(name, "svg") {
        Some(Payload::Floor)
    } else {
        None
    }
}

pub(super) struct Bundle {
    pub choreo: Document,
    pub music: Option<Document>,
    pub floor: Option<Document>,
}

// Paths identify the media the user selected, independently of their ZIP entry names.
#[derive(Default)]
pub(super) struct Source {
    pub music_path: Option<String>,
    pub floor_path: Option<String>,
    // Browser and mobile document handles may not be readable again without a picker.
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    pub bytes: Vec<u8>,
}

fn sibling(entry: &str, name: &str) -> String {
    match entry.rsplit_once('/') {
        Some((dir, _)) => format!("{dir}/{name}"),
        None => name.to_owned(),
    }
}

fn relative_to_choreo(choreo: &str, music: &str) -> String {
    let mut parts = music.split('/').peekable();
    let mut up = String::new();
    if let Some((parent, _)) = choreo.rsplit_once('/') {
        for dir in parent.split('/') {
            if up.is_empty() && parts.peek() == Some(&dir) {
                parts.next();
            } else {
                up.push_str("../");
            }
        }
    }
    up + &parts.collect::<Vec<_>>().join("/")
}

// Reuse the compressed bytes and metadata of every entry the user did not replace.
pub(super) fn update(
    original: impl Read + io::Seek,
    mut music: Option<Document>,
    mut floor: Option<Document>,
    serialize: impl FnOnce(Option<String>) -> io::Result<Vec<u8>>,
) -> io::Result<Vec<u8>> {
    let mut input = ZipArchive::new(original)?;
    let mut output = ZipWriter::new(Cursor::new(Vec::new()));
    output.set_raw_comment(input.comment().into())?;
    let mut choreo = None;
    let mut song = None;
    let mut plan = None;
    for index in 0..input.len() {
        let file = input.by_index_raw(index)?;
        if !file.is_dir() {
            let path = file.enclosed_name().ok_or(io::ErrorKind::InvalidData)?;
            let target = match payload(&path) {
                Some(Payload::Choreography) => Some((&mut choreo, true)),
                Some(Payload::Music) => Some((&mut song, music.is_some())),
                Some(Payload::Floor) => Some((&mut plan, floor.is_some())),
                None => None,
            };
            if let Some((slot, replace)) = target {
                if slot.replace(file.name()?.into_owned()).is_some() {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                if replace {
                    continue;
                }
            }
        }
        output.raw_copy_file(file)?;
    }
    let name = choreo.ok_or(io::ErrorKind::InvalidData)?;
    for (replacement, old) in [(&mut music, &song), (&mut floor, &plan)] {
        if let Some(doc) = replacement {
            doc.name = sibling(old.as_deref().unwrap_or(&name), &doc.name);
        }
    }
    let track = music.as_ref().map(|doc| &doc.name).or(song.as_ref());
    let bytes = serialize(track.map(|track| relative_to_choreo(&name, track)))?;
    finish(output, Document { name, bytes }, music, floor)
}

pub(super) fn read(bytes: &[u8]) -> io::Result<Bundle> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut choreo = None;
    let mut music = None;
    let mut floor = None;
    let invalid = || io::Error::from(io::ErrorKind::InvalidData);
    // Never extract archive paths. Only the three recognized payloads are read.
    for index in 0..archive.len() {
        let file = archive.by_index(index)?;
        if file.is_dir() {
            continue;
        }
        let path = file.enclosed_name().ok_or_else(invalid)?;
        if file.is_symlink() {
            return Err(invalid());
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(invalid)?;
        let (target, limit) = match payload(&path) {
            Some(Payload::Choreography) => (&mut choreo, 64_u64 << 20),
            Some(Payload::Music) => (&mut music, 256_u64 << 20),
            Some(Payload::Floor) => (&mut floor, 32_u64 << 20),
            None => continue,
        };
        if target.is_some() || file.size() > limit || name.contains(['\\', '/', ':']) {
            return Err(invalid());
        }
        let mut bytes = Vec::new();
        file.take(limit + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(invalid());
        }
        *target = Some(Document {
            name: name.to_owned(),
            bytes,
        });
    }
    Ok(Bundle {
        choreo: choreo.ok_or_else(invalid)?,
        music,
        floor,
    })
}
