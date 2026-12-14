#![allow(unreachable_pub)]

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use choreo_components::audio_player::OpenAudioFileCommand;
use choreo_components::audio_player::actions::AudioPlayerAction;
use choreo_components::choreo_main::ChoreoMainActionHandlers;
use choreo_components::choreo_main::ChoreoMainBehaviorDependencies;
use choreo_components::choreo_main::ChoreoMainRuntime;
use choreo_components::choreo_main::ChoreoMainRuntimeDependencies;
use choreo_components::choreo_main::OpenAudioRequested;
use choreo_components::choreo_main::OpenImageRequested;
use choreo_components::choreo_main::ShowDialogCommand;
use choreo_components::choreo_main::actions::ChoreoMainAction;
use choreo_components::choreo_main::actions::OpenChoreoRequested;
use choreo_components::choreo_main::state::InteractionMode;
use choreo_components::choreography_settings::actions::ChoreographySettingsAction;
use choreo_components::choreography_settings::actions::UpdateSelectedSceneAction;
use choreo_components::observability::TraceContext;
use choreo_master_mobile_json::export;
use choreo_master_mobile_json::import;
use choreo_models::ChoreographyModel;
use choreo_models::ChoreographyModelMapper;
use crossbeam_channel::bounded;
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
fn runtime_forwards_open_audio_request_with_typed_trace_context() {
    let routed_requests: Rc<RefCell<Vec<OpenAudioRequested>>> = Rc::new(RefCell::new(Vec::new()));
    let routed_requests_for_handler = Rc::clone(&routed_requests);

    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
        action_handlers: ChoreoMainActionHandlers {
            request_open_audio: Some(Rc::new(move |request| {
                routed_requests_for_handler.borrow_mut().push(request);
            })),
            ..ChoreoMainActionHandlers::default()
        },
        ..ChoreoMainRuntimeDependencies::default()
    });

    let trace_context = TraceContext {
        trace_id_hex: Some("abc123".to_string()),
        span_id_hex: Some("def456".to_string()),
    };
    runtime.request_open_audio(OpenAudioRequested {
        file_path: "C:/track.mp3".to_string(),
        trace_context: Some(trace_context.clone()),
    });

    let routed_requests = routed_requests.borrow();
    let mut errors = Vec::new();

    check_eq!(errors, routed_requests.len(), 1);
    check_eq!(errors, routed_requests[0].file_path, "C:/track.mp3");
    let expected_trace_context = Some(trace_context);
    check_eq!(
        errors,
        routed_requests[0].trace_context,
        expected_trace_context
    );

    assert_no_errors(errors);
}

#[test]
fn runtime_routes_open_image_request_to_host_handler() {
    let routed_images: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let routed_images_for_handler = Rc::clone(&routed_images);
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
        action_handlers: ChoreoMainActionHandlers {
            request_open_image: Some(Rc::new(move |path| {
                routed_images_for_handler.borrow_mut().push(path);
            })),
            ..ChoreoMainActionHandlers::default()
        },
        ..ChoreoMainRuntimeDependencies::default()
    });

    runtime.request_open_image(OpenImageRequested {
        file_path: "C:/floor.svg".to_string(),
    });

    let routed_images = routed_images.borrow();
    assert_eq!(routed_images.as_slice(), ["C:/floor.svg"]);
}

#[test]
fn runtime_updates_dialog_and_interaction_mode_state() {
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());

    runtime.show_dialog(ShowDialogCommand {
        content: Some("Confirm".to_string()),
    });
    runtime.dispatch(ChoreoMainAction::SelectMode { index: 5 });

    let state = runtime.state();
    let state = state.borrow();
    let mut errors = Vec::new();

    check!(errors, state.is_dialog_open);
    check_eq!(errors, state.dialog_content.as_deref(), Some("Confirm"));
    check_eq!(errors, state.interaction_mode, InteractionMode::LineOfSight);

    assert_no_errors(errors);
}

#[test]
fn runtime_uses_pick_choreo_handler_to_load_selected_file() {
    let mut choreography = ChoreographyModel {
        name: "Loaded choreo".to_string(),
        ..ChoreographyModel::default()
    };
    choreography.scenes = vec![choreo_models::SceneModel {
        scene_id: choreo_master_mobile_json::SceneId(1),
        positions: Vec::new(),
        name: "Intro".to_string(),
        text: None,
        fixed_positions: false,
        timestamp: Some("00:01.500".to_string()),
        variation_depth: 0,
        variations: Vec::new(),
        current_variation: Vec::new(),
        color: choreo_master_mobile_json::Color::transparent(),
    }];
    let mapper = ChoreographyModelMapper;
    let contents = export(&mapper.map_to_json(&choreography))
        .expect("test choreography should serialize to json");

    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
        action_handlers: ChoreoMainActionHandlers {
            pick_choreo_file: Some(Rc::new(move || {
                Some(OpenChoreoRequested {
                    file_path: Some("C:/demo.choreo".to_string()),
                    file_name: Some("demo.choreo".to_string()),
                    contents: contents.clone(),
                })
            })),
            ..ChoreoMainActionHandlers::default()
        },
        ..ChoreoMainRuntimeDependencies::default()
    });

    runtime.dispatch(ChoreoMainAction::RequestOpenChoreo(OpenChoreoRequested {
        file_path: None,
        file_name: None,
        contents: String::new(),
    }));

    let state = runtime.state();
    let state = state.borrow();
    let mut errors = Vec::new();

    check_eq!(errors, state.scenes.len(), 1);
    check_eq!(errors, state.scenes[0].name, "Intro");
    check_eq!(errors, state.selected_scene_index, Some(0));
    check_eq!(errors, state.floor_scene_name.as_deref(), Some("Intro"));
    check_eq!(
        errors,
        state.choreography_settings_state.name,
        "Loaded choreo"
    );

    assert_no_errors(errors);
}

#[test]
fn startup_keeps_the_audio_panel_and_timestamps_for_an_external_file() {
    let file = create_temp_file("choreo");
    write_test_wav(&file.path().with_extension("wav"));
    fs::write(
        file.path(),
        r#"{
        "Settings": {"MusicPathRelative": "test.wav"},
        "Floor": {}, "Roles": [], "Dancers": [],
        "Scenes": [{"Name": "Start", "Timestamp": "00:00:00.1250000"}]
    }"#,
    )
    .expect("test choreography should be written");

    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    runtime.route_external_file_path(&file.path().to_string_lossy());
    runtime.dispatch(ChoreoMainAction::Initialize);

    let state = runtime.state();
    let state = state.borrow();
    let mut errors = Vec::new();
    check!(errors, state.audio_player_state.has_player);
    check!(errors, state.is_audio_player_open);
    check_eq!(
        errors,
        state
            .scene_models
            .first()
            .and_then(|scene| scene.timestamp.as_deref()),
        Some("00:00:00.1250000")
    );
    assert_no_errors(errors);
}

#[test]
fn playback_follows_imported_clock_timestamps_through_a_hold_and_spline() {
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    let contents = r#"{
        "Settings": {},
        "Floor": {"SizeFront": 5, "SizeBack": 5, "SizeLeft": 5, "SizeRight": 5},
        "Roles": [{"$id": "1"}],
        "Dancers": [{"$id": "2", "Role": {"$ref": "1"}, "Shortcut": "A"}],
        "Scenes": [
            {"Name": "Start", "Timestamp": "00:00:00.0000000",
             "Positions": [{"Dancer": {"$ref": "2"}, "X": 0, "Y": 0}]},
            {"Name": "Leave", "Timestamp": "00:00:05.8000000",
             "Positions": [{"Dancer": {"$ref": "2"}, "X": 0, "Y": 0,
                            "BX": 0, "BY": 4, "CX": 4, "CY": 4}]},
            {"Name": "Arrive", "Timestamp": "00:00:21.5000000",
             "Positions": [{"Dancer": {"$ref": "2"}, "X": 4, "Y": 0}]}
        ]
    }"#;
    runtime.dispatch(ChoreoMainAction::RequestOpenChoreo(OpenChoreoRequested {
        file_path: None,
        file_name: Some("spline.choreo".to_string()),
        contents: contents.to_string(),
    }));

    let sample = |position| {
        runtime.dispatch(ChoreoMainAction::AudioPlayerAction(
            AudioPlayerAction::PlayerPositionSampled { position },
        ));
        runtime.dispatch(ChoreoMainAction::AudioPlayerAction(
            AudioPlayerAction::PublishPositionIfChanged,
        ));
        runtime
            .state()
            .borrow()
            .floor_state
            .rendered_positions
            .first()
            .expect("the imported dancer should appear on the floor")
            .point
    };

    let mut errors = Vec::new();
    let start = sample(0.0);
    let held = sample(4.0);
    check_eq!(errors, held, start);
    let midpoint = sample(13.65);
    {
        let state = runtime.state();
        let state = state.borrow();
        check_eq!(errors, state.selected_scene_index, Some(1));
        check!(errors, state.floor_state.interpolated_positions.first().is_some_and(
            |point| (point.x - 2.0).abs() < 0.001 && (point.y - 3.0).abs() < 0.001
        ));
    }
    let end = sample(21.5);
    check!(errors, start.x < midpoint.x && midpoint.x < end.x);
    check!(errors, midpoint.y < start.y && midpoint.y < end.y);
    let state = runtime.state();
    let state = state.borrow();
    check_eq!(errors, state.selected_scene_index, Some(2));
    check_eq!(
        errors,
        state
            .scene_models
            .get(1)
            .and_then(|scene| scene.timestamp.as_deref()),
        Some("00:00:05.8000000")
    );
    assert_no_errors(errors);
}

#[test]
fn runtime_saves_current_choreography_back_to_last_opened_file() {
    let temp_file = create_temp_file("choreo");
    let mut choreography = ChoreographyModel {
        name: "Before save".to_string(),
        ..ChoreographyModel::default()
    };
    choreography.scenes = vec![choreo_models::SceneModel {
        scene_id: choreo_master_mobile_json::SceneId(1),
        positions: Vec::new(),
        name: "Intro".to_string(),
        text: None,
        fixed_positions: false,
        timestamp: Some("1".to_string()),
        variation_depth: 0,
        variations: Vec::new(),
        current_variation: Vec::new(),
        color: choreo_master_mobile_json::Color::transparent(),
    }];
    let mapper = ChoreographyModelMapper;
    let contents = export(&mapper.map_to_json(&choreography))
        .expect("test choreography should serialize to json");
    fs::write(temp_file.path(), &contents).expect("temp .choreo file should be created");

    let file_path = temp_file.path().to_string_lossy().into_owned();
    let file_name = temp_file
        .path()
        .file_name()
        .and_then(|value| value.to_str())
        .expect("temp file should have a name")
        .to_string();
    let contents_for_picker = contents.clone();
    let file_path_for_picker = file_path.clone();
    let file_name_for_picker = file_name.clone();

    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
        action_handlers: ChoreoMainActionHandlers {
            pick_choreo_file: Some(Rc::new(move || {
                Some(OpenChoreoRequested {
                    file_path: Some(file_path_for_picker.clone()),
                    file_name: Some(file_name_for_picker.clone()),
                    contents: contents_for_picker.clone(),
                })
            })),
            ..ChoreoMainActionHandlers::default()
        },
        ..ChoreoMainRuntimeDependencies::default()
    });

    runtime.dispatch(ChoreoMainAction::RequestOpenChoreo(OpenChoreoRequested {
        file_path: None,
        file_name: None,
        contents: String::new(),
    }));
    runtime.dispatch(ChoreoMainAction::ChoreographySettingsAction(
        ChoreographySettingsAction::UpdateName("Saved choreo".to_string()),
    ));
    runtime.dispatch(ChoreoMainAction::ChoreographySettingsAction(
        ChoreographySettingsAction::UpdateSelectedScene(UpdateSelectedSceneAction::SceneName(
            "Saved intro".to_string(),
        )),
    ));
    runtime.dispatch(ChoreoMainAction::RequestSaveChoreo);

    let saved_contents =
        fs::read_to_string(temp_file.path()).expect("saved .choreo file should be readable");
    let saved_json = import(&saved_contents).expect("saved .choreo contents should import");

    let mut errors = Vec::new();

    check_eq!(errors, saved_json.name, "Saved choreo");
    check_eq!(errors, saved_json.scenes.len(), 1);
    check_eq!(errors, saved_json.scenes[0].name, "Saved intro");

    assert_no_errors(errors);
}

#[test]
fn runtime_uses_pick_audio_handler_to_open_selected_file_and_show_audio_panel() {
    let (open_audio_sender, open_audio_receiver) = bounded::<OpenAudioFileCommand>(8);
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
        action_handlers: ChoreoMainActionHandlers {
            pick_audio_path: Some(Rc::new(|| Some("C:/music.mp3".to_string()))),
            ..ChoreoMainActionHandlers::default()
        },
        behavior_dependencies: ChoreoMainBehaviorDependencies {
            open_audio_sender: Some(open_audio_sender),
            ..ChoreoMainBehaviorDependencies::default()
        },
    });

    runtime.dispatch(ChoreoMainAction::RequestOpenAudio(OpenAudioRequested {
        file_path: String::new(),
        trace_context: None,
    }));

    let forwarded = open_audio_receiver
        .try_recv()
        .expect("picker fallback should forward selected audio file");
    let mut errors = Vec::new();

    check_eq!(errors, forwarded.file_path, "C:/music.mp3");
    check!(errors, runtime.state().borrow().is_audio_player_open);

    assert_no_errors(errors);
}

#[test]
fn runtime_opens_audio_file_and_toggles_play_pause_from_main_audio_actions() {
    let temp_file = create_temp_file("wav");
    write_test_wav(temp_file.path());
    let file_path = temp_file.path().to_string_lossy().into_owned();

    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());

    runtime.request_open_audio(OpenAudioRequested {
        file_path: file_path.clone(),
        trace_context: None,
    });

    let mut errors = Vec::new();

    {
        let state = runtime.state();
        let state = state.borrow();

        check_eq!(
            errors,
            state
                .audio_player_state
                .last_opened_audio_file_path
                .as_deref(),
            Some(file_path.as_str())
        );
        check!(errors, state.audio_player_state.has_player);
        check!(errors, state.is_audio_player_open);
        check!(errors, !state.audio_player_state.is_playing);
    }

    runtime.dispatch(ChoreoMainAction::AudioPlayerAction(
        AudioPlayerAction::TogglePlayPause,
    ));
    let became_playing = wait_until(
        Duration::from_millis(400),
        Duration::from_millis(20),
        || {
            let _ = runtime.tick_audio_runtime();
            runtime.state().borrow().audio_player_state.is_playing
        },
    );

    let state = runtime.state();
    let state = state.borrow();

    check!(errors, state.audio_player_state.has_player);
    check!(errors, became_playing);
    check!(errors, state.audio_player_state.is_playing);

    assert_no_errors(errors);
}

#[test]
fn runtime_tick_clears_pending_seek_only_after_runtime_acknowledges_position() {
    let temp_file = create_temp_file("wav");
    write_test_wav(temp_file.path());
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());

    runtime.request_open_audio(OpenAudioRequested {
        file_path: temp_file.path().to_string_lossy().into_owned(),
        trace_context: None,
    });
    runtime.dispatch(ChoreoMainAction::AudioPlayerAction(
        AudioPlayerAction::PositionDragStarted,
    ));
    runtime.dispatch(ChoreoMainAction::AudioPlayerAction(
        AudioPlayerAction::PositionDragCompleted { position: 0.25 },
    ));

    let mut errors = Vec::new();

    {
        let state = runtime.state();
        let state = state.borrow();

        check_eq!(
            errors,
            state.audio_player_state.pending_seek_position,
            Some(0.25)
        );
    }

    let acknowledged = wait_until(
        Duration::from_millis(400),
        Duration::from_millis(20),
        || {
            let _ = runtime.tick_audio_runtime();
            runtime
                .state()
                .borrow()
                .audio_player_state
                .pending_seek_position
                .is_none()
        },
    );

    let state = runtime.state();
    let state = state.borrow();

    check!(errors, acknowledged);
    check!(
        errors,
        state.audio_player_state.pending_seek_position.is_none()
    );
    check_eq!(errors, state.audio_player_state.position, 0.25);

    assert_no_errors(errors);
}

struct TempFile {
    _temp_dir: TempDir,
    path: std::path::PathBuf,
}

impl TempFile {
    fn path(&self) -> &Path {
        &self.path
    }
}

fn create_temp_file(extension: &str) -> TempFile {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let path = temp_dir.path().join(format!("test.{extension}"));
    TempFile {
        _temp_dir: temp_dir,
        path,
    }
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

fn wait_until(timeout: Duration, interval: Duration, mut predicate: impl FnMut() -> bool) -> bool {
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        if predicate() {
            return true;
        }
        thread::sleep(interval);
    }
    predicate()
}
