use std::io;
use std::path::Path;
use std::path::PathBuf;

use choreo_master_mobile_json::export;
use choreo_models::ChoreographyModel;
use choreo_models::ChoreographyModelMapper;

use super::actions::SaveChoreoRequested;
use super::actions::SaveFormat;
use super::archive;
use super::behaviors::ChoreoMainBehaviors;
use super::files::Document;
use super::runtime::ChoreoMainActionHandlers;
use super::state::ChoreoMainState;

pub(super) fn resolve_music(
    choreography: &ChoreographyModel,
    source: Option<&str>,
) -> Option<String> {
    let settings = &choreography.settings;
    let abs = settings
        .music_path_absolute
        .as_ref()
        .filter(|s| !s.trim().is_empty());
    let relative = settings
        .music_path_relative
        .as_ref()
        .filter(|s| !s.trim().is_empty())
        .zip(source)
        .map(|(name, source)| {
            Path::new(source)
                .parent()
                .unwrap_or(Path::new(""))
                .join(name.replace('\\', "/"))
                .to_string_lossy()
                .into_owned()
        });
    abs.filter(|s| Path::new(s).is_file())
        .cloned()
        .or_else(|| relative.filter(|s| abs.is_none() || Path::new(s).is_file()))
        .or_else(|| abs.cloned())
}

pub(super) fn apply(
    state: &mut ChoreoMainState,
    request: SaveChoreoRequested,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
) -> io::Result<()> {
    let default_name = crate::i18n::t(crate::i18n::locale(), "ChoreographySectionTitle");
    let source = state
        .last_opened_choreo_file
        .as_deref()
        .unwrap_or(&default_name);
    let regular = matches!(request, SaveChoreoRequested::Current(_));
    let (path, format) = match request {
        SaveChoreoRequested::Current(path) => {
            if archive::extension(&path, "zip") {
                (PathBuf::from(path), SaveFormat::Archive)
            } else {
                (PathBuf::from(path), SaveFormat::Choreography)
            }
        }
        SaveChoreoRequested::As(format) => {
            let suffix = match format {
                SaveFormat::Choreography => "choreo",
                SaveFormat::Archive => "zip",
            };
            let suggestion = Path::new(source).with_extension(suffix);
            let Some(mut path) = super::files::destination(handlers, &suggestion)? else {
                return Ok(());
            };
            if path.extension().is_none() {
                path.set_extension(suffix);
                if path.exists() {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
            }
            if !archive::extension(&path.to_string_lossy(), suffix) {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            (path, format)
        }
    };
    let mut model = state.choreography_settings_state.choreography.clone();
    model.last_save_date = crate::time::SystemClock::now_utc();
    if regular && format == SaveFormat::Archive {
        return update_archive(state, behaviors, &path, &mut model);
    }
    let session = behaviors.media.borrow();
    let music = state
        .audio_player_state
        .last_opened_audio_file_path
        .clone()
        .filter(|s| {
            Path::new(s).is_file() || session.music.as_ref().is_some_and(|song| song.path == *s)
        })
        .or_else(|| resolve_music(&model, Some(source)));
    let song = session
        .music
        .as_ref()
        .filter(|item| Some(item.path.as_str()) == music.as_deref());
    let data = match format {
        SaveFormat::Choreography => {
            if let Some(song) = song {
                model.settings.music_path_absolute = None;
                model.settings.music_path_relative = Some(song.name.clone());
            } else if let Some(ref file) = music
                && Path::new(file).is_file()
            {
                let full = std::path::absolute(file)?;
                let dest = std::path::absolute(&path)?;
                model.settings.music_path_relative = dest
                    .parent()
                    .and_then(|base| full.strip_prefix(base).ok())
                    .map(|p| p.to_string_lossy().into_owned());
                model.settings.music_path_absolute = Some(full.to_string_lossy().into_owned());
            }
            serialize(&model)?
        }
        SaveFormat::Archive => {
            let music = if let Some(song) = song {
                Some(song.document()?)
            } else {
                Document::from_path(music.as_deref(), "mp3")?
            };
            let svg = state.svg_file_path.as_deref();
            let floor = if let Some(item) = session
                .floor
                .as_ref()
                .filter(|item| Some(item.path.as_str()) == svg)
            {
                Some(item.document()?)
            } else {
                Document::from_path(svg, "svg")?
            };
            model.settings.music_path_absolute = None;
            model.settings.music_path_relative = music.as_ref().map(|song| song.name.clone());
            let name = path
                .with_extension("choreo")
                .file_name()
                .ok_or(io::ErrorKind::InvalidInput)?
                .to_string_lossy()
                .into_owned();
            archive::write(
                Document {
                    name,
                    bytes: serialize(&model)?,
                },
                music,
                floor,
            )?
        }
    };
    drop(session);
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    behaviors.dialogs.save(&path, data, regular)?;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    super::files::write(&path, data)?;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if format == SaveFormat::Choreography {
        state.last_opened_choreo_file = Some(path.to_string_lossy().into_owned());
        let current = &mut state.choreography_settings_state.choreography;
        current.last_save_date = model.last_save_date;
        current.settings.music_path_absolute = model.settings.music_path_absolute;
        current.settings.music_path_relative = model.settings.music_path_relative;
        if let Some(behavior) = behaviors.open_choreo_file.as_ref() {
            behavior.remember_path(state.last_opened_choreo_file.as_deref());
        }
    }
    Ok(())
}

fn replacement(
    path: Option<&str>,
    saved: Option<&str>,
    asset: Option<&super::files::Asset>,
    extension: &str,
) -> io::Result<Option<Document>> {
    let Some(path) = path.filter(|path| !path.is_empty() && Some(*path) != saved) else {
        return Ok(None);
    };
    if let Some(item) = asset.filter(|item| item.path == path) {
        return item.document().map(Some);
    }
    Document::from_path(Some(path), extension)?
        .ok_or_else(|| io::ErrorKind::NotFound.into())
        .map(Some)
}

fn update_archive(
    state: &ChoreoMainState,
    behaviors: &ChoreoMainBehaviors,
    path: &Path,
    model: &mut ChoreographyModel,
) -> io::Result<()> {
    let mut session = behaviors.media.borrow_mut();
    let song = state
        .audio_player_state
        .last_opened_audio_file_path
        .as_deref();
    let svg = state.svg_file_path.as_deref();
    let music = replacement(
        song,
        session.archive.music_path.as_deref(),
        session.music.as_ref(),
        "mp3",
    )?;
    let floor = replacement(
        svg,
        session.archive.floor_path.as_deref(),
        session.floor.as_ref(),
        "svg",
    )?;
    let changed_music = music.is_some();
    let changed_floor = floor.is_some();
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let original = io::Cursor::new(&session.archive.bytes);
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let original = io::BufReader::new(std::fs::File::open(path)?);
    let data = archive::update(original, music, floor, |track| {
        model.settings.music_path_absolute = None;
        model.settings.music_path_relative = track;
        serialize(model)
    })?;
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    {
        if changed_music || changed_floor {
            behaviors.dialogs.save(path, data.clone(), true)?;
            session.archive.bytes = data;
        } else {
            behaviors.dialogs.save(path, data, true)?;
        }
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    super::files::write(path, data)?;
    if changed_music {
        session.archive.music_path = song.map(str::to_owned);
    }
    if changed_floor {
        session.archive.floor_path = svg.map(str::to_owned);
    }
    Ok(())
}

fn serialize(model: &ChoreographyModel) -> io::Result<Vec<u8>> {
    export(&ChoreographyModelMapper.map_to_json(model))
        .map(String::into_bytes)
        .map_err(io::Error::other)
}
