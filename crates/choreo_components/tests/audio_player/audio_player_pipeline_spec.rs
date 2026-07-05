use std::fs;
use std::rc::Rc;
use std::sync::mpsc::channel;

use choreo_master_mobile_json::Color;
use choreo_master_mobile_json::SceneId;
use choreo_models::ChoreographyModel;
use choreo_models::SceneModel;
use choreo_models::SettingsPreferenceKeys;

use choreo_components::audio_player::AudioPlayerBackend;
use choreo_components::audio_player::AudioPlayerPipelineDependencies;
use choreo_components::audio_player::OpenAudioFileCommand;
use choreo_components::audio_player::build_audio_player_pipeline;
use choreo_components::audio_player::messages::CloseAudioFileCommand;
use choreo_components::audio_player::messages::LinkSceneToPositionCommand;
use choreo_components::audio_player::runtime::AudioPlayerRuntime;
use choreo_components::audio_player::state::AudioPlayerState;
use choreo_components::global::GlobalStateActor;
use choreo_components::global::SceneViewModel;
use choreo_components::preferences::InMemoryPreferences;
use choreo_components::preferences::Preferences;
use tempfile::TempDir;

macro_rules! check_eq {
    ($errors:expr, $left:expr, $right:expr) => {
        if $left != $right {
            $errors.push(format!(
                "{} != {} (left = {:?}, right = {:?})",
                stringify!($left),
                stringify!($right),
                $left,
                $right
            ));
        }
    };
}

macro_rules! check {
    ($errors:expr, $condition:expr) => {
        if $condition {
        } else {
            $errors.push(format!("condition failed: {}", stringify!($condition)));
        }
    };
}

fn assert_no_errors(errors: Vec<String>) {
    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

#[test]
fn build_pipeline_handles_open_and_close_commands() {
    let (open_tx, open_rx) = channel();
    let (close_tx, close_rx) = channel();
    let (link_tx, link_rx) = channel();
    let (position_tx, _position_rx) = channel();

    let preferences = Rc::new(InMemoryPreferences::new());
    preferences.set_string(
        SettingsPreferenceKeys::AUDIO_PLAYER_BACKEND,
        AudioPlayerBackend::Rodio.as_preference().to_string(),
    );
    let global_state = GlobalStateActor::new();

    let pipeline = build_audio_player_pipeline(AudioPlayerPipelineDependencies {
        global_state_store: Rc::clone(&global_state),
        open_audio_receiver: open_rx,
        close_audio_receiver: close_rx,
        position_changed_senders: vec![position_tx],
        link_scene_receiver: link_rx,
        preferences: preferences.clone(),
        haptic_feedback: None,
    });

    let audio_file = create_temp_audio_file();
    let file_path = audio_file.path().to_string_lossy().into_owned();
    let mut state = AudioPlayerState::default();
    let mut runtime = AudioPlayerRuntime::new(AudioPlayerBackend::Awedio);

    let mut errors = Vec::new();

    open_tx
        .send(OpenAudioFileCommand {
            file_path: file_path.clone(),
            trace_context: None,
        })
        .expect("open command should send");
    pipeline.open_audio_file.poll(&mut state, &mut runtime);

    check!(errors, state.has_player);
    check!(errors, state.has_stream_factory);
    check_eq!(
        errors,
        state.last_opened_audio_file_path.as_deref(),
        Some(file_path.as_str())
    );
    check_eq!(
        errors,
        preferences
            .get_string(SettingsPreferenceKeys::LAST_OPENED_AUDIO_FILE, "")
            .as_str(),
        file_path.as_str()
    );

    close_tx
        .send(CloseAudioFileCommand {
            trace_context: None,
        })
        .expect("close command should send");
    pipeline.close_audio_file.poll(&mut state, &mut runtime);

    check!(errors, !state.has_player);
    check!(errors, !runtime.has_player());

    assert_no_errors(errors);

    let _ = link_tx;
}

#[test]
fn pipeline_links_scene_and_publishes_position_changed_event() {
    let (open_tx, open_rx) = channel();
    let (close_tx, close_rx) = channel();
    let (link_tx, link_rx) = channel();
    let (position_tx, position_rx) = channel();

    let preferences = Rc::new(InMemoryPreferences::new());
    let global_state = GlobalStateActor::new();
    let mut errors = Vec::new();

    check!(
        errors,
        global_state.try_update(|state| {
            state.scenes = vec![
                scene_view_model(1, "A", Some(1.0)),
                scene_view_model(2, "B", None),
                scene_view_model(3, "C", Some(5.0)),
            ];
            state.selected_scene = state.scenes.get(1).cloned();
            state.choreography = ChoreographyModel {
                scenes: vec![
                    scene_model(1, "A", Some("1.0")),
                    scene_model(2, "B", None),
                    scene_model(3, "C", Some("5.0")),
                ],
                ..ChoreographyModel::default()
            };
        })
    );

    let pipeline = build_audio_player_pipeline(AudioPlayerPipelineDependencies {
        global_state_store: Rc::clone(&global_state),
        open_audio_receiver: open_rx,
        close_audio_receiver: close_rx,
        position_changed_senders: vec![position_tx],
        link_scene_receiver: link_rx,
        preferences,
        haptic_feedback: None,
    });

    let mut state = AudioPlayerState {
        position: 2.1,
        ..AudioPlayerState::default()
    };
    let mut runtime = AudioPlayerRuntime::new(AudioPlayerBackend::Rodio);

    pipeline.ticks.poll(&mut state, &mut runtime);

    link_tx
        .send(LinkSceneToPositionCommand {
            trace_context: None,
        })
        .expect("link command should send");
    pipeline.link_scene.poll(&mut state, None);

    check_eq!(errors, state.scenes[1].timestamp, Some(2.1));
    check_eq!(
        errors,
        state.choreography_scenes[1].timestamp.as_deref(),
        Some("2.1")
    );

    state.position = 3.0;
    pipeline.position_changed.poll(&mut state);
    let event = position_rx.recv().expect("position event should be sent");
    check_eq!(errors, event.position_seconds, 3.0);
    check!(errors, event.trace_context.is_none());

    assert_no_errors(errors);

    let _ = open_tx;
    let _ = close_tx;
}

fn scene_model(scene_id: i32, name: &str, timestamp: Option<&str>) -> SceneModel {
    SceneModel {
        scene_id: SceneId(scene_id),
        positions: Vec::new(),
        name: name.to_string(),
        text: None,
        fixed_positions: false,
        timestamp: timestamp.map(str::to_string),
        variation_depth: 0,
        variations: Vec::new(),
        current_variation: Vec::new(),
        color: Color::transparent(),
    }
}

fn scene_view_model(scene_id: i32, name: &str, timestamp: Option<f64>) -> SceneViewModel {
    let mut scene = SceneViewModel::new(SceneId(scene_id), name, Color::transparent());
    scene.timestamp = timestamp;
    scene
}

struct TempAudioFile {
    _temp_dir: TempDir,
    path: std::path::PathBuf,
}

impl TempAudioFile {
    fn path(&self) -> &std::path::Path {
        &self.path
    }
}

fn create_temp_audio_file() -> TempAudioFile {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let path = temp_dir.path().join("audio.mp3");
    fs::write(&path, b"audio-test").expect("temp audio file should be writable");
    TempAudioFile {
        _temp_dir: temp_dir,
        path,
    }
}
