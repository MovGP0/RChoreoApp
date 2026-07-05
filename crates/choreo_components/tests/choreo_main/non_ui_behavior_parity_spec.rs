use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::sync_channel;

use crate::choreo_main::Report;
use choreo_components::audio_player::OpenAudioFileCommand;
use choreo_components::choreo_main::ChoreoMainBehaviorDependencies;
use choreo_components::choreo_main::ChoreoMainRuntime;
use choreo_components::choreo_main::ChoreoMainRuntimeDependencies;
use choreo_components::choreo_main::OpenAudioRequested;
use choreo_components::choreo_main::OpenImageRequested;
use choreo_components::choreo_main::OpenSvgFileCommand;
use choreo_components::choreo_main::actions::ChoreoMainAction;
use choreo_components::global::GlobalStateActor;
use choreo_components::global::GlobalStateModel;
use choreo_components::preferences::InMemoryPreferences;
use choreo_components::preferences::Preferences;
use choreo_models::SettingsPreferenceKeys;
use choreo_state_machine::ApplicationStateMachine;
use choreo_state_machine::StateKind;
use crossbeam_channel::bounded;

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
fn non_ui_behavior_parity_spec() {
    let suite = rspec::describe("choreo_main non-ui behavior parity", (), |spec| {
        spec.it(
            "forwards open-audio requests to audio command sender",
            |_| {
                let (open_audio_sender, open_audio_receiver) = bounded::<OpenAudioFileCommand>(8);
                let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                    behavior_dependencies: ChoreoMainBehaviorDependencies {
                        open_audio_sender: Some(open_audio_sender),
                        ..ChoreoMainBehaviorDependencies::default()
                    },
                    ..ChoreoMainRuntimeDependencies::default()
                });

                binding.request_open_audio(OpenAudioRequested {
                    file_path: "C:/song.mp3".to_string(),
                    trace_context: None,
                });

                let forwarded = open_audio_receiver
                    .try_recv()
                    .expect("open-audio command should be forwarded");
                assert_eq!(forwarded.file_path, "C:/song.mp3");
            },
        );

        spec.it(
            "applies open-image through open-svg behavior with global/preference/draw side effects",
            |_| {
                let global_state_store = GlobalStateActor::new();
                let preferences: Rc<dyn Preferences> = Rc::new(InMemoryPreferences::new());
                let (draw_floor_sender, draw_floor_receiver) = sync_channel(8);
                let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                    behavior_dependencies: ChoreoMainBehaviorDependencies {
                        global_state_store: Some(Rc::clone(&global_state_store)),
                        preferences: Some(Rc::clone(&preferences)),
                        draw_floor_sender: Some(draw_floor_sender),
                        ..ChoreoMainBehaviorDependencies::default()
                    },
                    ..ChoreoMainRuntimeDependencies::default()
                });

                binding.request_open_image(OpenImageRequested {
                    file_path: "C:/floor.svg".to_string(),
                });

                let state = binding.state();
                let mut errors = Vec::new();

                check_eq!(
                    errors,
                    state.borrow().svg_file_path.as_deref(),
                    Some("C:/floor.svg")
                );
                global_state_store.drain();
                let global_svg = global_state_store
                    .try_with_state(|state| state.svg_file_path.clone())
                    .expect("global state should be readable");
                check_eq!(errors, global_svg.as_deref(), Some("C:/floor.svg"));
                check_eq!(
                    errors,
                    preferences.get_string(SettingsPreferenceKeys::LAST_OPENED_SVG_FILE, ""),
                    "C:/floor.svg"
                );
                check!(errors, draw_floor_receiver.try_recv().is_ok());

                assert_no_errors(errors);
            },
        );

        spec.it(
            "uses the image picker result for empty open-image requests",
            |_| {
                let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                    action_handlers: choreo_components::choreo_main::ChoreoMainActionHandlers {
                        pick_image_path: Some(Rc::new(|| Some("C:/picked-floor.svg".to_string()))),
                        ..choreo_components::choreo_main::ChoreoMainActionHandlers::default()
                    },
                    ..ChoreoMainRuntimeDependencies::default()
                });

                binding.request_open_image(OpenImageRequested {
                    file_path: String::new(),
                });

                let state = binding.state();
                let mut errors = Vec::new();

                check_eq!(
                    errors,
                    state.borrow().svg_file_path.as_deref(),
                    Some("C:/picked-floor.svg")
                );
                check_eq!(
                    errors,
                    state.borrow().floor_state.svg_path.as_deref(),
                    Some("C:/picked-floor.svg")
                );

                assert_no_errors(errors);
            },
        );

        spec.it(
            "applies direct open-svg actions through external side effects outside the reducer",
            |_| {
                let global_state_store = GlobalStateActor::new();
                let preferences: Rc<dyn Preferences> = Rc::new(InMemoryPreferences::new());
                let (draw_floor_sender, draw_floor_receiver) = sync_channel(8);
                let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                    behavior_dependencies: ChoreoMainBehaviorDependencies {
                        global_state_store: Some(Rc::clone(&global_state_store)),
                        preferences: Some(Rc::clone(&preferences)),
                        draw_floor_sender: Some(draw_floor_sender),
                        ..ChoreoMainBehaviorDependencies::default()
                    },
                    ..ChoreoMainRuntimeDependencies::default()
                });

                binding.dispatch(ChoreoMainAction::ApplyOpenSvgFile(OpenSvgFileCommand {
                    file_path: "C:/direct-floor.svg".to_string(),
                }));

                let state = binding.state();
                let mut errors = Vec::new();

                check_eq!(
                    errors,
                    state.borrow().svg_file_path.as_deref(),
                    Some("C:/direct-floor.svg")
                );
                global_state_store.drain();
                let global_svg = global_state_store
                    .try_with_state(|state| state.svg_file_path.clone())
                    .expect("global state should be readable");
                check_eq!(errors, global_svg.as_deref(), Some("C:/direct-floor.svg"));
                check_eq!(
                    errors,
                    preferences.get_string(SettingsPreferenceKeys::LAST_OPENED_SVG_FILE, ""),
                    "C:/direct-floor.svg"
                );
                check!(errors, draw_floor_receiver.try_recv().is_ok());

                assert_no_errors(errors);
            },
        );

        spec.it(
            "applies interaction mode transitions to the state machine",
            |_| {
                let global_state_store = GlobalStateActor::new();
                let state_machine = Rc::new(RefCell::new(
                    ApplicationStateMachine::with_default_transitions(Box::new(
                        GlobalStateModel::default(),
                    )),
                ));
                let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                    behavior_dependencies: ChoreoMainBehaviorDependencies {
                        global_state_store: Some(global_state_store),
                        state_machine: Some(Rc::clone(&state_machine)),
                        ..ChoreoMainBehaviorDependencies::default()
                    },
                    ..ChoreoMainRuntimeDependencies::default()
                });

                binding.dispatch(ChoreoMainAction::SelectMode { index: 1 });

                assert_eq!(
                    state_machine.borrow().state().kind(),
                    StateKind::MovePositionsState
                );
            },
        );
    });

    let report = crate::choreo_main::run_suite(&suite);
    assert!(report.is_success());
}
