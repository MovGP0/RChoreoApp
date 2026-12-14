use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use choreo_master_mobile_json::import;
use choreo_models::ChoreographyModel;
use choreo_models::ChoreographyModelMapper;

use crate::audio_player::actions::AudioPlayerAction;
use crate::audio_player::runtime::AudioPlayerRuntime;
use crate::audio_player::runtime::apply_player_sample;
use crate::audio_player::runtime::apply_player_sample_without_position;
use crate::audio_player::state::AudioPlayerChoreographyScene;
use crate::audio_player::state::AudioPlayerScene;
use crate::audio_player::types::AudioPlayerSample;
use crate::choreography_settings::actions::ChoreographySettingsAction;
use crate::observability::SpanGuard;
use crate::observability::current_trace_context;
use crate::observability::start_button_action_span;
use crate::observability::start_internal_span;
use crate::scenes::state::parse_timestamp_seconds;
use crate::settings::actions::SettingsAction;

use super::actions::ChoreoMainAction;
use super::actions::OpenAudioRequested;
use super::actions::OpenChoreoRequested;
use super::actions::OpenSvgFileCommand;
use super::behaviors::ChoreoMainBehaviorDependencies;
use super::behaviors::ChoreoMainBehaviors;
use super::messages::CloseDialogCommand;
use super::messages::OpenImageRequested;
use super::messages::ShowDialogCommand;
use super::open_audio_behavior;
use super::reducer::map_selected_scene_state;
use super::reducer::reduce;
use super::reducer::reduce_with_behaviors;
use super::reducer::sync_audio_position_internal;
use super::state::ChoreoMainState;
use super::store::ChoreoMainStore;
use crate::nav_bar::state::mode_option_from_index;

type SavePathPicker = dyn Fn(&Path) -> Option<std::path::PathBuf>;

#[derive(Clone, Default)]
pub struct ChoreoMainActionHandlers {
    pub pick_archive_path: Option<Rc<dyn Fn() -> Option<std::path::PathBuf>>>,
    pub pick_save_path: Option<Rc<SavePathPicker>>,
    pub pick_choreo_file: Option<Rc<dyn Fn() -> Option<OpenChoreoRequested>>>,
    pub pick_audio_path: Option<Rc<dyn Fn() -> Option<String>>>,
    pub pick_image_path: Option<Rc<dyn Fn() -> Option<String>>>,
    pub request_open_choreo: Option<Rc<dyn Fn(OpenChoreoRequested)>>,
    pub request_open_audio: Option<Rc<dyn Fn(OpenAudioRequested)>>,
    pub request_open_image: Option<Rc<dyn Fn(String)>>,
}

#[derive(Default)]
pub struct ChoreoMainRuntimeDependencies {
    pub action_handlers: ChoreoMainActionHandlers,
    pub behavior_dependencies: ChoreoMainBehaviorDependencies,
}

pub struct ChoreoMainRuntime {
    store: ChoreoMainStore,
    action_handlers: ChoreoMainActionHandlers,
    behaviors: ChoreoMainBehaviors,
    audio_runtime: RefCell<AudioPlayerRuntime>,
}

impl ChoreoMainRuntime {
    #[must_use]
    pub fn new(deps: ChoreoMainRuntimeDependencies) -> Self {
        let ChoreoMainRuntimeDependencies {
            action_handlers,
            behavior_dependencies,
        } = deps;
        let behaviors = ChoreoMainBehaviors::from_dependencies(behavior_dependencies);
        let store = ChoreoMainStore::with_default_state();
        let audio_backend = store.state().borrow().settings_state.audio_player_backend;
        Self {
            store,
            action_handlers,
            behaviors,
            audio_runtime: RefCell::new(AudioPlayerRuntime::new(audio_backend)),
        }
    }

    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    pub(crate) fn poll_documents(&self, context: &egui::Context) {
        use super::portable::ResultEvent;
        let dialogs = &self.behaviors.dialogs;
        *dialogs.context.borrow_mut() = context.clone();
        while let Ok(event) = dialogs.receiver.try_recv() {
            let state = self.state();
            let mut state = state.borrow_mut();
            match event {
                ResultEvent::Opened(doc, handle) => {
                    let replaces = super::archive::extension(&doc.name, "zip")
                        || super::archive::extension(&doc.name, "choreo");
                    match self.open_document(&mut state, doc) {
                        Ok(()) if replaces => *dialogs.target.borrow_mut() = Some(handle),
                        Ok(()) => {}
                        Err(error) => show_open_error(&mut state, error),
                    }
                }
                ResultEvent::Saved(name, handle) => {
                    state.last_opened_choreo_file = Some(name);
                    *dialogs.target.borrow_mut() = Some(handle);
                }
                ResultEvent::Error(message) => reduce(
                    &mut state,
                    ChoreoMainAction::ShowDialog {
                        content: Some(message),
                    },
                ),
            }
        }
    }

    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    fn open_document(
        &self,
        state: &mut ChoreoMainState,
        doc: super::files::Document,
    ) -> std::io::Result<()> {
        use super::files::Asset;
        let mut audio = self.audio_runtime.borrow_mut();
        let handlers = &self.action_handlers;
        let behaviors = &self.behaviors;
        if super::archive::extension(&doc.name, "zip") {
            return open_bundle(state, doc.name, doc.bytes, handlers, behaviors, &mut audio);
        }
        if super::archive::extension(&doc.name, "choreo") {
            let request = OpenChoreoRequested {
                file_path: None,
                file_name: Some(doc.name),
                contents: String::from_utf8(doc.bytes).map_err(std::io::Error::other)?,
            };
            if !apply_open_choreo_request(state, request, None, handlers, behaviors, &mut audio) {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
        } else if super::archive::extension(&doc.name, "mp3") {
            let song = Asset::new(doc, ".mp3")?;
            route_open_audio_request(
                state,
                &mut audio,
                OpenAudioRequested {
                    file_path: song.path.clone(),
                    trace_context: None,
                },
                handlers,
                behaviors,
                false,
            );
            behaviors.media.borrow_mut().music = Some(song);
        } else if super::archive::extension(&doc.name, "svg") {
            let floor = Asset::new(doc, ".svg")?;
            apply_embedded_floor(state, Some(&floor));
            behaviors.media.borrow_mut().floor = Some(floor);
        }
        Ok(())
    }

    pub fn dispatch(&self, action: ChoreoMainAction) {
        let _span = action.starts_user_trace_span().then(|| {
            start_button_action_span(action.trace_source_component(), action.trace_action_type())
        });
        #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
        if self.behaviors.dialogs.pick(&action) {
            return;
        }
        if matches!(action, ChoreoMainAction::RequestOpenArchive) {
            if let Some(path) = self
                .action_handlers
                .pick_archive_path
                .as_ref()
                .and_then(|pick| pick())
            {
                self.route_external_file_path(&path.to_string_lossy());
            }
            return;
        }
        let action = action.with_trace_context_from_current_span();
        let state = self.store.state();
        let mut state = state.borrow_mut();
        let mut audio_runtime = self.audio_runtime.borrow_mut();
        {
            let _span = start_choreo_main_step_span("choreo.main.reduce", &action);
            reduce_with_behaviors(&mut state, action.clone());
        }
        {
            let _span = start_choreo_main_step_span("choreo.main.apply_behaviors", &action);
            apply_action_behaviors(&mut state, &action, &self.behaviors);
        }
        {
            let _span = start_choreo_main_step_span("choreo.main.audio_side_effects", &action);
            apply_audio_action_side_effects(&mut state, &mut audio_runtime, &action);
        }

        {
            let _span = start_choreo_main_step_span("choreo.main.consume_outgoing", &action);
            consume_outgoing_commands(
                &mut state,
                &self.action_handlers,
                &self.behaviors,
                &mut audio_runtime,
            );
        }
    }

    #[must_use]
    pub fn tick_audio_runtime(&self) -> bool {
        let state = self.store.state();
        let mut state = state.borrow_mut();
        let mut audio_runtime = self.audio_runtime.borrow_mut();
        poll_audio_runtime(&mut state, &mut audio_runtime)
    }

    #[must_use]
    pub fn audio_runtime_is_active(&self) -> bool {
        let state = self.store.state();
        let state = state.borrow();
        let audio_state = &state.audio_player_state;
        audio_state.has_player
            && (audio_state.is_playing || audio_state.pending_seek_position.is_some())
    }

    pub fn show_dialog(&self, command: ShowDialogCommand) {
        self.store.show_dialog(command);
    }

    pub fn hide_dialog(&self, command: CloseDialogCommand) {
        self.store.hide_dialog(command);
    }

    pub fn request_open_audio(&self, request: OpenAudioRequested) {
        let state = self.store.state();
        let mut state = state.borrow_mut();
        let mut audio_runtime = self.audio_runtime.borrow_mut();
        enqueue_open_audio_request(&mut state, request);
        consume_outgoing_commands(
            &mut state,
            &self.action_handlers,
            &self.behaviors,
            &mut audio_runtime,
        );
    }

    pub fn request_open_image(&self, request: OpenImageRequested) {
        let state = self.store.state();
        let mut state = state.borrow_mut();
        let mut audio_runtime = self.audio_runtime.borrow_mut();
        reduce_with_behaviors(
            &mut state,
            ChoreoMainAction::RequestOpenImage {
                file_path: request.file_path,
            },
        );
        consume_outgoing_commands(
            &mut state,
            &self.action_handlers,
            &self.behaviors,
            &mut audio_runtime,
        );
    }

    pub fn open_svg_file(&self, command: OpenSvgFileCommand) {
        let state = self.store.state();
        let mut state = state.borrow_mut();
        let action = ChoreoMainAction::ApplyOpenSvgFile(command);
        reduce_with_behaviors(&mut state, action.clone());
        apply_action_behaviors(&mut state, &action, &self.behaviors);
    }

    pub fn route_external_file_path(&self, file_path: &str) {
        if file_path.trim().is_empty() {
            return;
        }

        let extension = Path::new(file_path)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();

        if extension == "zip" {
            self.dispatch(ChoreoMainAction::RequestOpenChoreo(OpenChoreoRequested {
                file_path: Some(file_path.into()),
                file_name: None,
                contents: String::new(),
            }));
            return;
        }
        if extension == "choreo" {
            let Ok(contents) = std::fs::read_to_string(file_path) else {
                return;
            };
            let file_name = Path::new(file_path)
                .file_name()
                .map(|value| value.to_string_lossy().into_owned());
            let command = OpenChoreoRequested {
                file_path: Some(file_path.to_string()),
                file_name,
                contents,
            };
            let state = self.store.state();
            let mut state = state.borrow_mut();
            let mut audio_runtime = self.audio_runtime.borrow_mut();
            reduce_with_behaviors(&mut state, ChoreoMainAction::RequestOpenChoreo(command));
            consume_outgoing_commands(
                &mut state,
                &self.action_handlers,
                &self.behaviors,
                &mut audio_runtime,
            );
            return;
        }

        if extension == "svg" {
            self.request_open_image(OpenImageRequested {
                file_path: file_path.to_string(),
            });
            return;
        }

        if extension == "mp3" {
            self.request_open_audio(OpenAudioRequested {
                file_path: file_path.to_string(),
                trace_context: None,
            });
        }
    }

    #[must_use]
    pub fn store(&self) -> ChoreoMainStore {
        self.store.clone()
    }

    #[must_use]
    pub fn state(&self) -> Rc<RefCell<ChoreoMainState>> {
        self.store.state()
    }
}

pub(crate) fn consume_outgoing_commands(
    state: &mut ChoreoMainState,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
    audio_runtime: &mut AudioPlayerRuntime,
) {
    let audio_requests = state.outgoing_audio_requests.clone();
    let choreo_requests = state.outgoing_open_choreo_requests.clone();
    let save_requests = state.outgoing_save_choreo_requests.clone();
    let open_svg_commands = state.outgoing_open_svg_commands.clone();

    for request in choreo_requests {
        let mut span = start_command_route_span("choreo.main.route_open_choreo_request");
        span.set_bool_attribute(
            "choreo.command.has_contents",
            !request.contents.trim().is_empty(),
        );
        span.set_bool_attribute(
            "choreo.command.has_file_path",
            request
                .file_path
                .as_ref()
                .is_some_and(|path| !path.trim().is_empty()),
        );
        route_open_choreo_request(state, request, handlers, behaviors, audio_runtime);
    }

    for request in audio_requests {
        let mut span = start_command_route_span_with_trace_context(
            "choreo.main.route_open_audio_request",
            request.trace_context.as_ref(),
        );
        span.set_bool_attribute(
            "choreo.command.has_file_path",
            !request.file_path.trim().is_empty(),
        );
        route_open_audio_request(state, audio_runtime, request, handlers, behaviors, true);
    }

    for request in save_requests {
        let mut span = start_command_route_span("choreo.main.apply_save_choreo_request");
        let result = super::save::apply(state, request, handlers, behaviors);
        span.set_bool_attribute("choreo.success", result.is_ok());
        if let Err(error) = result {
            log::warn!("Save failed: {error}");
            reduce(
                state,
                ChoreoMainAction::ShowDialog {
                    content: Some(crate::i18n::t(crate::i18n::locale(), "FileSaveFailed")),
                },
            );
        }
    }

    for command in open_svg_commands {
        let mut span = start_command_route_span("choreo.main.route_open_svg_command");
        span.set_bool_attribute(
            "choreo.command.has_file_path",
            !command.file_path.trim().is_empty(),
        );
        route_open_svg_command(command, state, handlers, behaviors);
    }

    reduce(state, ChoreoMainAction::ClearOutgoingCommands);
}

fn route_open_choreo_request(
    state: &mut ChoreoMainState,
    request: OpenChoreoRequested,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
    audio_runtime: &mut AudioPlayerRuntime,
) {
    let mut span = start_command_route_span("choreo.main.resolve_open_choreo_request");
    if let Some(path) = request
        .file_path
        .as_deref()
        .filter(|s| super::archive::extension(s, "zip"))
    {
        let result = std::fs::read(path).and_then(|bytes| {
            open_bundle(
                state,
                path.to_owned(),
                bytes,
                handlers,
                behaviors,
                audio_runtime,
            )
        });
        if let Err(error) = result {
            span.set_bool_attribute("choreo.success", false);
            show_open_error(state, error);
        }
        return;
    }
    let resolved_request = if request.contents.trim().is_empty() {
        handlers
            .pick_choreo_file
            .as_ref()
            .and_then(|pick_choreo_file| pick_choreo_file())
    } else {
        Some(request)
    };

    let Some(resolved_request) = resolved_request else {
        span.set_bool_attribute("choreo.success", false);
        return;
    };
    span.set_bool_attribute("choreo.success", true);

    if let Some(request_open_choreo) = handlers.request_open_choreo.as_ref() {
        request_open_choreo(resolved_request.clone());
    }

    if !apply_open_choreo_request(
        state,
        resolved_request.clone(),
        None,
        handlers,
        behaviors,
        audio_runtime,
    ) {
        span.set_bool_attribute("choreo.success", false);
        show_open_error(state, std::io::ErrorKind::InvalidData.into());
    } else if let Some(behavior) = behaviors.open_choreo_file.as_ref() {
        behavior.sync_last_opened_choreo_preference(&resolved_request);
    }
}

fn show_open_error(state: &mut ChoreoMainState, error: std::io::Error) {
    log::warn!("Open failed: {error}");
    reduce(
        state,
        ChoreoMainAction::ShowDialog {
            content: Some(crate::i18n::t(crate::i18n::locale(), "FileOpenFailed")),
        },
    );
}

fn open_bundle(
    state: &mut ChoreoMainState,
    path: String,
    bytes: Vec<u8>,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
    audio_runtime: &mut AudioPlayerRuntime,
) -> std::io::Result<()> {
    use super::files::Asset;
    let bundle = super::archive::read(&bytes)?;
    let request = OpenChoreoRequested {
        file_path: Some(path),
        file_name: Some(bundle.choreo.name),
        contents: String::from_utf8(bundle.choreo.bytes).map_err(std::io::Error::other)?,
    };
    let mut assets = super::files::Media {
        archive: Default::default(),
        music: bundle
            .music
            .map(|doc| Asset::new(doc, ".mp3"))
            .transpose()?,
        floor: bundle
            .floor
            .map(|doc| Asset::new(doc, ".svg"))
            .transpose()?,
    };
    assets.archive.music_path = assets.music.as_ref().map(|asset| asset.path.clone());
    assets.archive.floor_path = assets.floor.as_ref().map(|asset| asset.path.clone());
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    {
        assets.archive.bytes = bytes;
    }
    if !apply_open_choreo_request(
        state,
        request,
        Some(assets),
        handlers,
        behaviors,
        audio_runtime,
    ) {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    if let Some(behavior) = behaviors.open_choreo_file.as_ref() {
        behavior.remember_path(state.last_opened_choreo_file.as_deref());
    }
    Ok(())
}

fn apply_open_choreo_request(
    state: &mut ChoreoMainState,
    request: OpenChoreoRequested,
    assets: Option<super::files::Media>,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
    audio_runtime: &mut AudioPlayerRuntime,
) -> bool {
    let mut span = start_command_route_span("choreo.main.apply_open_choreo_request");
    let Ok(json_model) = import(&request.contents) else {
        span.set_bool_attribute("choreo.success", false);
        return false;
    };

    let mapper = ChoreographyModelMapper;
    let mut choreography = mapper.map_to_model(&json_model);
    let music = if let Some(media) = assets.as_ref() {
        // Never follow external file references from an archive.
        choreography.settings.music_path_absolute = None;
        choreography.settings.music_path_relative =
            media.music.as_ref().map(|asset| asset.name.clone());
        media.music.as_ref().map(|asset| asset.path.clone())
    } else {
        super::save::resolve_music(&choreography, request.file_path.as_deref())
    };
    let selected_scene = choreography.scenes.first().map(map_selected_scene_state);
    let audio_request = music.map(|file_path| OpenAudioRequested {
        file_path,
        trace_context: current_trace_context(),
    });

    reduce(
        state,
        ChoreoMainAction::UpdateSceneSearchText(String::new()),
    );
    reduce(
        state,
        ChoreoMainAction::ChoreographySettingsAction(
            ChoreographySettingsAction::LoadChoreography {
                choreography: Box::new(choreography.clone()),
                selected_scene,
            },
        ),
    );
    reduce(
        state,
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::SetScenes {
            scenes: map_audio_player_scenes(&choreography),
            selected_scene_id: choreography.scenes.first().map(|scene| scene.scene_id.0),
            choreography_scenes: map_audio_player_choreography_scenes(&choreography),
        }),
    );
    reduce(
        state,
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::UpdateTicksAndLinkState),
    );
    let last_opened_choreo_file = request.file_path.clone().or(request.file_name.clone());
    state.last_opened_choreo_file = last_opened_choreo_file;
    state.draw_floor_request_count += 1;

    if audio_request.is_none()
        && state
            .audio_player_state
            .last_opened_audio_file_path
            .is_some()
    {
        audio_runtime.close();
        reduce(
            state,
            ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::CloseAudioFile),
        );
        state.audio_player_state.last_opened_audio_file_path = None;
    }
    if let Some(audio_request) = audio_request {
        route_open_audio_request(
            state,
            audio_runtime,
            audio_request,
            handlers,
            behaviors,
            false,
        );
    }

    let mut session = behaviors.media.borrow_mut();
    let reset_floor = assets.is_some()
        || session
            .floor
            .as_ref()
            .is_some_and(|f| Some(&f.path) == state.svg_file_path.as_ref());
    *session = assets.unwrap_or_default();
    if reset_floor {
        apply_embedded_floor(state, session.floor.as_ref());
    }
    span.set_bool_attribute("choreo.success", true);
    true
}

fn apply_embedded_floor(state: &mut ChoreoMainState, asset: Option<&super::files::Asset>) {
    let path = asset.map(|f| f.path.clone());
    state.svg_file_path = path.clone();
    #[cfg(target_arch = "wasm32")]
    {
        state.floor_state.svg_source_path = path;
        state.floor_state.svg_source_bytes = asset.map(|f| f.bytes.clone());
        state.floor_state.svg_source_size = state
            .floor_state
            .svg_source_bytes
            .as_deref()
            .and_then(crate::floor::reducer::svg_source_size_from_bytes);
    }
    super::reducer::refresh_floor_projection(state);
    state.draw_floor_request_count += 1;
}

fn route_open_svg_command(
    command: OpenSvgFileCommand,
    state: &mut ChoreoMainState,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
) {
    let mut span = start_command_route_span("choreo.main.resolve_open_svg_command");
    if command.file_path.trim().is_empty() {
        if let Some(request_open_image) = handlers.request_open_image.as_ref() {
            span.set_bool_attribute("choreo.success", false);
            request_open_image(command.file_path);
            return;
        }

        if let Some(pick_image_path) = handlers.pick_image_path.as_ref()
            && let Some(file_path) = pick_image_path()
        {
            route_open_svg_command(OpenSvgFileCommand { file_path }, state, handlers, behaviors);
        }
        span.set_bool_attribute("choreo.success", false);
        return;
    }

    let action = ChoreoMainAction::ApplyOpenSvgFile(command.clone());
    reduce_with_behaviors(state, action.clone());
    apply_action_behaviors(state, &action, behaviors);

    if let Some(request_open_image) = handlers.request_open_image.as_ref() {
        span.set_bool_attribute("choreo.success", true);
        request_open_image(command.file_path);
    }
    span.set_bool_attribute("choreo.success", true);
}

pub(crate) fn apply_action_behaviors(
    state: &mut ChoreoMainState,
    action: &ChoreoMainAction,
    behaviors: &ChoreoMainBehaviors,
) {
    let mut span = start_command_route_span("choreo.main.apply_action_behaviors");
    span.set_string_attribute("choreo.action.type", action.trace_action_type());
    match action {
        ChoreoMainAction::Initialize => {
            if let Some(behavior) = behaviors.open_choreo_file.as_ref() {
                behavior.initialize(state);
            }
            if let Some(behavior) = behaviors.open_svg_file.as_ref() {
                behavior.initialize(state);
            }
        }
        ChoreoMainAction::SelectMode { index } => {
            if let Some(mode) = mode_option_from_index(*index)
                && let Some(behavior) = behaviors.apply_interaction_mode.as_ref()
            {
                behavior.apply(mode);
            }
        }
        ChoreoMainAction::ApplyOpenSvgFile(command) => {
            if let Some(behavior) = behaviors.open_svg_file.as_ref() {
                behavior.sync_external_state(command.file_path.as_str());
            }
        }
        ChoreoMainAction::ApplyInteractionMode { mode, .. } => {
            if let Some(behavior) = behaviors.apply_interaction_mode.as_ref() {
                behavior.apply(*mode);
            }
        }
        _ => {}
    }
    span.set_bool_attribute("choreo.success", true);
}

fn route_open_audio_request(
    state: &mut ChoreoMainState,
    audio_runtime: &mut AudioPlayerRuntime,
    request: OpenAudioRequested,
    handlers: &ChoreoMainActionHandlers,
    behaviors: &ChoreoMainBehaviors,
    allow_picker_fallback: bool,
) {
    let mut request = request;
    if request.trace_context.is_none() {
        request.trace_context = current_trace_context();
    }
    let mut span = start_command_route_span_with_trace_context(
        "choreo.main.resolve_open_audio_request",
        request.trace_context.as_ref(),
    );
    span.set_bool_attribute(
        "choreo.command.has_file_path",
        !request.file_path.trim().is_empty(),
    );
    if !request.file_path.trim().is_empty() {
        if let Some(behavior) = behaviors.open_audio.as_ref() {
            behavior.apply(request.clone());
        }
        apply_open_audio_request(state, audio_runtime, request.file_path.as_str());
        if let Some(request_open_audio) = handlers.request_open_audio.as_ref() {
            request_open_audio(request);
        }
        reduce(state, ChoreoMainAction::OpenAudioPanel);
        span.set_bool_attribute("choreo.success", true);
        return;
    }

    if let Some(request_open_audio) = handlers.request_open_audio.as_ref() {
        request_open_audio(request);
        reduce(state, ChoreoMainAction::OpenAudioPanel);
        span.set_bool_attribute("choreo.success", true);
        return;
    }

    if allow_picker_fallback
        && let Some(pick_audio_path) = handlers.pick_audio_path.as_ref()
        && let Some(file_path) = pick_audio_path()
    {
        route_open_audio_request(
            state,
            audio_runtime,
            OpenAudioRequested {
                file_path,
                trace_context: request.trace_context,
            },
            handlers,
            behaviors,
            false,
        );
        span.set_bool_attribute("choreo.success", true);
        return;
    }
    span.set_bool_attribute("choreo.success", false);
}

fn apply_open_audio_request(
    state: &mut ChoreoMainState,
    audio_runtime: &mut AudioPlayerRuntime,
    file_path: &str,
) {
    let mut span = start_command_route_span("choreo.main.apply_open_audio_request");
    if file_path.trim().is_empty() {
        span.set_bool_attribute("choreo.success", false);
        return;
    }

    let file_exists = Path::new(file_path).is_file()
        || (cfg!(target_arch = "wasm32") && file_path.starts_with("blob:"));
    span.set_bool_attribute("choreo.file.exists", file_exists);
    audio_runtime.set_backend(state.settings_state.audio_player_backend);
    if file_exists {
        audio_runtime.open_file(file_path.to_string());
    } else {
        audio_runtime.close();
    }

    reduce(
        state,
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::OpenAudioFile {
            file_path: file_path.to_string(),
            file_exists,
        }),
    );

    if file_exists && let Some(sample) = audio_runtime.sample() {
        crate::audio_player::runtime::apply_player_sample(&mut state.audio_player_state, sample);
    }
    span.set_bool_attribute("choreo.success", true);
}

pub(crate) fn apply_audio_action_side_effects(
    state: &mut ChoreoMainState,
    audio_runtime: &mut AudioPlayerRuntime,
    action: &ChoreoMainAction,
) {
    let mut span = start_command_route_span("choreo.main.audio_side_effects");
    span.set_string_attribute("choreo.action.type", action.trace_action_type());
    match action {
        ChoreoMainAction::SettingsAction(SettingsAction::UpdateAudioPlayerBackend { backend }) => {
            switch_audio_backend(state, audio_runtime, *backend);
        }
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::TogglePlayPause) => {
            audio_runtime.toggle_play_pause();
        }
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::Stop) => {
            audio_runtime.stop();
        }
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::SeekToPosition { position }) => {
            audio_runtime.seek(*position);
        }
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::PositionDragStarted) => {
            if state.audio_player_state.was_playing_before_drag {
                audio_runtime.pause();
            }
        }
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::PositionDragCompleted {
            position,
        }) => {
            if state.audio_player_state.is_playing {
                audio_runtime.seek_and_play(*position);
            } else {
                audio_runtime.seek(*position);
            }
        }
        ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::SpeedChanged { speed }) => {
            audio_runtime.set_speed(*speed);
        }
        _ => {}
    }
    span.set_bool_attribute("choreo.success", true);
}

fn switch_audio_backend(
    state: &mut ChoreoMainState,
    audio_runtime: &mut AudioPlayerRuntime,
    backend: crate::audio_player::AudioPlayerBackend,
) {
    let mut span = start_command_route_span("choreo.main.switch_audio_backend");
    let backend = backend.normalize_for_current_target();
    if audio_runtime.backend() == backend {
        span.set_bool_attribute("choreo.audio.backend_changed", false);
        return;
    }
    span.set_bool_attribute("choreo.audio.backend_changed", true);

    let had_player = audio_runtime.has_player();
    let previous_sample = audio_runtime.sample();
    audio_runtime.set_backend(backend);

    if !had_player {
        span.set_bool_attribute("choreo.success", true);
        return;
    }

    let Some(file_path) = state.audio_player_state.last_opened_audio_file_path.clone() else {
        span.set_bool_attribute("choreo.success", false);
        return;
    };

    apply_open_audio_request(state, audio_runtime, file_path.as_str());
    restore_audio_player_sample(audio_runtime, previous_sample);

    if let Some(sample) = audio_runtime.sample() {
        apply_player_sample(&mut state.audio_player_state, sample);
    }
    span.set_bool_attribute("choreo.success", true);
}

fn restore_audio_player_sample(
    audio_runtime: &mut AudioPlayerRuntime,
    sample: Option<AudioPlayerSample>,
) {
    let Some(sample) = sample else {
        return;
    };

    audio_runtime.set_speed(sample.speed);
    audio_runtime.set_volume(sample.volume);
    audio_runtime.set_balance(sample.balance);
    audio_runtime.set_loop(sample.loop_enabled);

    if sample.is_playing {
        audio_runtime.seek_and_play(sample.position);
    } else if sample.position > 0.0 {
        audio_runtime.seek(sample.position);
    }
}

pub(crate) fn poll_audio_runtime(
    state: &mut ChoreoMainState,
    audio_runtime: &mut AudioPlayerRuntime,
) -> bool {
    let Some(sample) = audio_runtime.sample() else {
        return false;
    };

    apply_player_sample_without_position(&mut state.audio_player_state, sample);

    let effects = crate::audio_player::reducer::reduce(
        &mut state.audio_player_state,
        AudioPlayerAction::PlayerPositionSampled {
            position: sample.position,
        },
    );
    debug_assert!(effects.is_empty());

    let effects = crate::audio_player::reducer::reduce(
        &mut state.audio_player_state,
        AudioPlayerAction::PublishPositionIfChanged,
    );
    for effect in effects {
        match effect {
            crate::audio_player::reducer::AudioPlayerEffect::PositionChangedPublished {
                position_seconds,
            } => {
                sync_audio_position_internal(state, position_seconds);
            }
        }
    }

    state.audio_player_state.has_player
        && (state.audio_player_state.is_playing
            || (cfg!(target_arch = "wasm32") && sample.duration == 0.0)
            || state.audio_player_state.pending_seek_position.is_some())
}

fn map_audio_player_scenes(choreography: &ChoreographyModel) -> Vec<AudioPlayerScene> {
    choreography
        .scenes
        .iter()
        .map(|scene| AudioPlayerScene {
            scene_id: scene.scene_id.0,
            name: scene.name.clone(),
            timestamp: scene.timestamp.as_deref().and_then(parse_timestamp_seconds),
        })
        .collect()
}

fn map_audio_player_choreography_scenes(
    choreography: &ChoreographyModel,
) -> Vec<AudioPlayerChoreographyScene> {
    choreography
        .scenes
        .iter()
        .map(|scene| AudioPlayerChoreographyScene {
            scene_id: scene.scene_id.0,
            timestamp: scene.timestamp.clone(),
        })
        .collect()
}

pub(crate) fn enqueue_open_audio_request(state: &mut ChoreoMainState, request: OpenAudioRequested) {
    open_audio_behavior::request_open_audio(state, request);
}

fn start_choreo_main_step_span(name: &'static str, action: &ChoreoMainAction) -> SpanGuard {
    if !action.starts_user_trace_span() {
        return SpanGuard::empty();
    }

    let mut span = start_internal_span(name, None);
    span.set_string_attribute("choreo.action.type", action.trace_action_type());
    span.set_string_attribute(
        "choreo.ui.source",
        action.trace_source_component().to_string(),
    );
    span
}

fn start_command_route_span(name: &'static str) -> SpanGuard {
    start_command_route_span_with_trace_context(name, None)
}

fn start_command_route_span_with_trace_context(
    name: &'static str,
    trace_context: Option<&crate::observability::TraceContext>,
) -> SpanGuard {
    if current_trace_context().is_some() {
        return start_internal_span(name, None);
    }

    if trace_context.is_some() {
        return start_internal_span(name, trace_context);
    }

    SpanGuard::empty()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::path::PathBuf;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;

    use crate::audio_player::AudioPlayerBackend;
    use crate::audio_player::runtime::AudioPlayerRuntime;
    use crate::choreo_main::reducer::reduce;
    use crate::choreo_main::state::ChoreoMainState;
    use crate::settings::actions::SettingsAction;

    use super::apply_audio_action_side_effects;
    use super::apply_open_audio_request;

    #[test]
    fn updating_audio_backend_in_settings_switches_runtime_backend_for_open_audio() {
        let mut state = ChoreoMainState::default();
        let mut runtime = AudioPlayerRuntime::new(AudioPlayerBackend::Rodio);
        let path = unique_temp_file("wav");
        write_test_wav(&path);
        let file_path = path.to_string_lossy().into_owned();

        apply_open_audio_request(&mut state, &mut runtime, file_path.as_str());

        reduce(
            &mut state,
            crate::choreo_main::actions::ChoreoMainAction::SettingsAction(
                SettingsAction::UpdateAudioPlayerBackend {
                    backend: AudioPlayerBackend::Awedio,
                },
            ),
        );

        let action = crate::choreo_main::actions::ChoreoMainAction::SettingsAction(
            SettingsAction::UpdateAudioPlayerBackend {
                backend: AudioPlayerBackend::Awedio,
            },
        );
        apply_audio_action_side_effects(&mut state, &mut runtime, &action);

        assert_eq!(runtime.backend(), AudioPlayerBackend::Awedio);
        assert!(runtime.has_player());

        let _ = fs::remove_file(path);
    }

    fn unique_temp_file(extension: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        let mut path = std::env::temp_dir();
        path.push(format!("rchoreo_audio_backend_switch_{nanos}.{extension}"));
        path
    }

    fn write_test_wav(path: &Path) {
        let sample_rate = 8_000_u32;
        let sample_count = 8_000_usize;
        let data_size = (sample_count * std::mem::size_of::<i16>()) as u32;
        let mut bytes = Vec::with_capacity(44 + data_size as usize);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16_u32.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        bytes.extend_from_slice(&16_u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_size.to_le_bytes());
        for index in 0..sample_count {
            let sample = if index % 32 < 16 {
                i16::MAX / 6
            } else {
                -(i16::MAX / 6)
            };
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        fs::write(path, bytes).expect("test wav file should be written");
    }
}
