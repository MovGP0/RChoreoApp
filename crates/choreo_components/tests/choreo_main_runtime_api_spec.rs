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

fn floor_frame(
    context: &egui::Context,
    runtime: &ChoreoMainRuntime,
    events: Vec<egui::Event>,
) -> Vec<egui::Pos2> {
    floor_overlay(context, runtime, events)
        .handles
        .into_iter()
        .map(|(pos, _)| pos)
        .collect()
}

#[derive(Default)]
struct SplineOverlay {
    handles: Vec<(egui::Pos2, egui::Color32)>,
    path_starts: Vec<egui::Pos2>,
}

fn floor_overlay(
    context: &egui::Context,
    runtime: &ChoreoMainRuntime,
    events: Vec<egui::Event>,
) -> SplineOverlay {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        )),
        events,
        ..egui::RawInput::default()
    };
    let mut actions = Vec::new();
    let output = context.run_ui(input, |ui| {
        actions = choreo_components::app_shell::ui::draw_main_page(ui, &runtime.state().borrow());
    });
    let mut overlay = SplineOverlay::default();
    for shape in &output.shapes {
        match &shape.shape {
            egui::Shape::Circle(c) if c.radius == 12.0 && c.fill == egui::Color32::TRANSPARENT => {
                overlay.handles.push((c.center, c.stroke.color));
            }
            egui::Shape::CubicBezier(curve) if !overlay.path_starts.contains(&curve.points[0]) => {
                overlay.path_starts.push(curve.points[0]);
            }
            egui::Shape::Text(t) => assert!(
                !matches!(t.galley.text(), "B" | "C"),
                "unexpected handle label"
            ),
            _ => {}
        }
    }
    output.drop_without_applying_deltas();
    for action in actions {
        runtime.dispatch(action);
    }

    overlay
}

fn mouse_fixture() -> (egui::Context, ChoreoMainRuntime) {
    let file = create_temp_file("choreo");
    fs::write(file.path(),r##"{
        "Settings": {}, "Floor": {"SizeFront":4,"SizeBack":4,"SizeLeft":4,"SizeRight":4},
        "Roles":[{"$id":"1"}],
        "Dancers":[{"$id":"2","Role":{"$ref":"1"},"Shortcut":"1","Color":"#FFFF1100"},{"$id":"3","Role":{"$ref":"1"},"Shortcut":"2","Color":"#FF00AAFF"}],
        "Scenes":[
            {"Name":"A","Timestamp":"0","Positions":[
                {"Dancer":{"$ref":"2"},"X":-2,"Y":0,"O":90,"HeadAngle":0,"BX":-1,"BY":1.5,"CX":1,"CY":1.5},
                {"Dancer":{"$ref":"3"},"X":2,"Y":0}]},
            {"Name":"D","Timestamp":"2","Positions":[
                {"Dancer":{"$ref":"3"},"X":2,"Y":0},
                {"Dancer":{"$ref":"2"},"X":2,"Y":2}]}]
    }"##).unwrap();
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    runtime.route_external_file_path(&file.path().to_string_lossy());
    let ctx = egui::Context::default();
    for _ in 0..4 {
        floor_frame(&ctx, &runtime, vec![]);
    }
    (ctx, runtime)
}

fn mouse_drag(
    ctx: &egui::Context,
    runtime: &ChoreoMainRuntime,
    start: egui::Pos2,
    delta: egui::Vec2,
) {
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    floor_frame(ctx, runtime, vec![egui::Event::PointerMoved(start)]);
    floor_frame(ctx, runtime, vec![button(start, true)]);
    if delta != egui::Vec2::ZERO {
        for step in 1..=4 {
            floor_frame(
                ctx,
                runtime,
                vec![egui::Event::PointerMoved(
                    start + delta * (step as f32 / 4.),
                )],
            );
        }
    }
    floor_frame(ctx, runtime, vec![button(start + delta, false)]);
}

#[test]
fn mouse_tools_rotate_scale_and_aim_without_panning() {
    for index in 2..=8 {
        let (ctx, runtime) = mouse_fixture();
        runtime.dispatch(ChoreoMainAction::SelectMode { index });
        let floor = runtime.state().borrow().floor_state.clone();
        let screen = |i: usize| {
            let p = floor.rendered_positions[i].point;
            egui::pos2(p.x as f32 + 4., p.y as f32 + 88.)
        };
        let meter = floor.floor_width as f32 / 8.;
        if index == 3 {
            mouse_drag(&ctx, &runtime, screen(1), egui::Vec2::ZERO);
        }
        let delta = if index == 4 {
            egui::vec2(-meter, 0.)
        } else {
            egui::vec2(0., 2. * meter)
        };
        mouse_drag(&ctx, &runtime, screen(0), delta);
        let state = runtime.state();
        let s = state.borrow();
        assert_eq!(
            s.floor_state.transformation_matrix, floor.transformation_matrix,
            "mode {index}"
        );
        let points = &s.scene_models[0].positions;
        match index {
            2 => assert!(points[0].y < -1. && points[1].y > 1.),
            3 => assert!(points[0].y < -1. && points[1].x == 2. && points[1].y == 0.),
            4 => assert!((points[0].x + 3.).abs() < 0.001 && (points[1].x - 3.).abs() < 0.001),
            6 => assert_eq!(points[0].orientation, Some(0.)),
            7 => assert_eq!(points[0].head_angle, Some(-90.)),
            _ => assert_eq!(points[0].x, -2.),
        }
    }
}

#[test]
fn mouse_spline_handles_follow_selection_and_cannot_be_dragged_while_hidden() {
    let (ctx, runtime) = mouse_fixture();
    runtime.dispatch(ChoreoMainAction::SelectMode { index: 8 });
    let overlay = || floor_overlay(&ctx, &runtime, vec![]);
    let click = |pos| mouse_drag(&ctx, &runtime, pos, egui::Vec2::ZERO);
    let floor = runtime.state().borrow().floor_state.clone();
    // Let egui finish fading in the floor before comparing its exact colors.
    for _ in 0..16 {
        overlay();
    }
    let overview = overlay();
    assert!(overview.handles.is_empty());
    assert_eq!(overview.path_starts.len(), 2);
    let mut previous = None;
    for dancer in &floor.rendered_positions {
        click(egui::pos2(
            dancer.point.x as f32 + 4.,
            dancer.point.y as f32 + 88.,
        ));
        let focus = overlay();
        assert_eq!(focus.path_starts.len(), 2);
        assert_eq!(focus.handles.len(), 2);
        let [r, g, b, a] = dancer.fill_color;
        let color = egui::Color32::from_rgba_unmultiplied(r, g, b, a);
        assert!(
            focus.handles.iter().all(|(_, ink)| *ink == color),
            "got {:?}, expected {color:?}",
            focus.handles
        );
        if let Some((old_handle, old_color)) = previous {
            assert_ne!(old_color, color);
            let original = runtime.state().borrow().scene_models.clone();
            mouse_drag(&ctx, &runtime, old_handle, egui::vec2(0., -24.));
            assert_eq!(runtime.state().borrow().scene_models, original);
        }
        previous = Some(focus.handles[0]);
    }
    let control = overlay().handles[1].0;
    mouse_drag(&ctx, &runtime, control, egui::vec2(0., -24.));
    assert!(
        runtime.state().borrow().scene_models[0].positions[1]
            .curve2_y
            .unwrap()
            > 0.
    );
    let hidden = overlay().handles[1].0;
    click(egui::pos2(150., 180.));
    assert!(overlay().handles.is_empty());
    let original = runtime.state().borrow().scene_models.clone();
    mouse_drag(&ctx, &runtime, hidden, egui::vec2(0., 36.));
    assert_eq!(runtime.state().borrow().scene_models, original);
}

fn desktop_wheel(delta: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        delta: egui::vec2(0., delta),
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn mouse_dropdown_selects_spline_without_sending_input_to_the_floor() {
    use egui::{pos2, vec2};
    let (ctx, runtime) = mouse_fixture();
    let click = |p| mouse_drag(&ctx, &runtime, p, egui::Vec2::ZERO);
    let frame = || floor_frame(&ctx, &runtime, vec![]);
    let matrix = || runtime.state().borrow().floor_state.transformation_matrix;
    let original = matrix();
    click(pos2(460., 42.));
    for _ in 0..5 {
        frame();
    }
    assert!(egui::Popup::is_id_open(
        &ctx,
        egui::Id::unique("main_page_mode_dropdown").with("popup")
    ));
    floor_frame(
        &ctx,
        &runtime,
        vec![
            egui::Event::PointerMoved(pos2(460., 300.)),
            desktop_wheel(-8.),
        ],
    );
    for _ in 0..42 {
        frame();
    }
    click(pos2(460., 378.));
    let handles = frame();
    assert_eq!(
        runtime.state().borrow().interaction_mode,
        InteractionMode::MovementSpline
    );
    assert_eq!(matrix(), original, "menu scroll leaked to floor");
    assert!(
        runtime
            .state()
            .borrow()
            .floor_state
            .last_pointer_pressed
            .is_none(),
        "menu click leaked to floor"
    );
    assert!(handles.is_empty());
    let p = runtime.state().borrow().floor_state.rendered_positions[0].point;
    click(pos2(p.x as f32 + 4., p.y as f32 + 88.));
    let handles = frame();
    assert_eq!(handles.len(), 2);
    mouse_drag(&ctx, &runtime, handles[0], vec2(-24., 0.));
    assert!(
        runtime.state().borrow().scene_models[0].positions[0]
            .curve1_x
            .unwrap()
            < -1.1
    );
    assert_eq!(matrix(), original);
}

#[test]
fn mouse_drag_in_move_mode_edits_the_dancer_instead_of_the_viewport() {
    let (ctx, runtime) = mouse_fixture();
    let original = runtime.state().borrow().floor_state.transformation_matrix;
    let center = runtime.state().borrow().floor_state.rendered_positions[0].point;
    let dancer = egui::pos2(center.x as f32 + 4., center.y as f32 + 88.);
    runtime.dispatch(ChoreoMainAction::SelectMode { index: 1 });
    let scale = runtime.state().borrow().floor_state.floor_width as f32 / 8.;
    mouse_drag(&ctx, &runtime, dancer, egui::vec2(scale, -scale));
    let state = runtime.state();
    let s = state.borrow();
    assert_eq!(s.floor_state.transformation_matrix, original);
    let p = &s.scene_models[0].positions[0];
    assert!((p.x + 1.).abs() < 0.001 && (p.y - 1.).abs() < 0.001);
    assert_eq!(
        s.scene_models[0],
        s.choreography_settings_state.choreography.scenes[0]
    );
    assert_eq!(s.scene_models[0].positions[1].x, 2.);
}

#[test]
fn mouse_background_pan_belongs_to_view_and_middle_button() {
    let (ctx, runtime) = mouse_fixture();
    let matrix = || runtime.state().borrow().floor_state.transformation_matrix;
    let before = matrix();
    let start = egui::pos2(150., 180.);
    let delta = egui::vec2(36., 24.);
    runtime.dispatch(ChoreoMainAction::SelectMode { index: 8 });
    mouse_drag(&ctx, &runtime, start, delta);
    assert_eq!(matrix(), before);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Middle,
        modifiers: egui::Modifiers::NONE,
    };
    floor_frame(
        &ctx,
        &runtime,
        vec![egui::Event::PointerMoved(start), button(start, true)],
    );
    floor_frame(
        &ctx,
        &runtime,
        vec![egui::Event::PointerMoved(start + delta)],
    );
    floor_frame(&ctx, &runtime, vec![button(start + delta, false)]);
    assert_ne!(matrix(), before);
}

#[test]
fn mouse_mode_switch_after_panning_keeps_the_same_view_and_releases_the_old_tool() {
    let (ctx, runtime) = mouse_fixture();
    let matrix = || runtime.state().borrow().floor_state.transformation_matrix;
    let before = matrix();
    mouse_drag(&ctx, &runtime, egui::pos2(190., 200.), egui::vec2(36., 24.));
    let after = matrix();
    assert_ne!(before, after);
    for mode in [8, 6, 8, 1, 0] {
        runtime.dispatch(ChoreoMainAction::SelectMode { index: mode });
        assert!(floor_frame(&ctx, &runtime, vec![]).is_empty());
        assert_eq!(matrix(), after);
        if mode == 8 {
            let p = runtime.state().borrow().floor_state.rendered_positions[0].point;
            mouse_drag(
                &ctx,
                &runtime,
                egui::pos2(p.x as f32 + 4., p.y as f32 + 88.),
                egui::Vec2::ZERO,
            );
            assert_eq!(floor_frame(&ctx, &runtime, vec![]).len(), 2);
        }
    }
}

#[test]
fn mouse_wheel_zooms_and_mouse_release_outside_floor_stops_pan() {
    let (ctx, runtime) = mouse_fixture();
    let cursor = egui::pos2(350., 300.);
    let matrix = || runtime.state().borrow().floor_state.transformation_matrix;
    mouse_drag(&ctx, &runtime, cursor, egui::vec2(0., -278.));
    let after = matrix();
    floor_frame(&ctx, &runtime, vec![egui::Event::PointerMoved(cursor)]);
    assert_eq!(matrix(), after, "hover after release must not pan");
    floor_frame(&ctx, &runtime, vec![desktop_wheel(3.)]);
    assert!(matrix().scale_x > after.scale_x);
}

fn floor_swipe(
    context: &egui::Context,
    runtime: &ChoreoMainRuntime,
    start: egui::Pos2,
    delta: egui::Vec2,
) {
    use egui::Event;
    let frame = |events| {
        floor_frame(context, runtime, events);
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let touch = |pos, phase| Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase,
        pos,
        force: None,
    };
    frame(vec![
        touch(start, egui::TouchPhase::Start),
        Event::PointerMoved(start),
        button(start, true),
    ]);
    let end = start + delta;
    if delta != egui::Vec2::ZERO {
        for step in 1..=8 {
            let pos = start + delta * (step as f32 / 8.0);
            frame(vec![
                touch(pos, egui::TouchPhase::Move),
                Event::PointerMoved(pos),
            ]);
        }
    }
    frame(vec![
        touch(end, egui::TouchPhase::End),
        button(end, false),
        Event::PointerGone,
    ]);
}

#[test]
fn movement_spline_pinch_cancels_drag_and_preserves_quadratic() {
    use egui::{Event, TouchPhase, vec2};
    let file = create_temp_file("choreo");
    fs::write(
        file.path(),
        r#"{
        "Settings": {}, "Floor": {"SizeFront":4,"SizeBack":4,"SizeLeft":4,"SizeRight":4},
        "Roles":[{"$id":"1"}], "Dancers":[{"$id":"2","Role":{"$ref":"1"},"Shortcut":"1"}],
        "Scenes":[
            {"Name":"A","Timestamp":"0","Positions":[
                {"Dancer":{"$ref":"2"},"X":-3,"Y":0,"BX":0,"BY":3}]},
            {"Name":"D","Timestamp":"2","Positions":[{"Dancer":{"$ref":"2"},"X":3,"Y":0}]}]
    }"#,
    )
    .unwrap();
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    runtime.route_external_file_path(&file.path().to_string_lossy());
    runtime.dispatch(ChoreoMainAction::SelectMode { index: 8 });
    let ctx = egui::Context::default();
    let frame = |events| floor_frame(&ctx, &runtime, events);
    for _ in 0..4 {
        frame(vec![]);
    }
    let screen = |x: f32, y: f32| {
        let state = runtime.state();
        let s = state.borrow();
        let f = &s.floor_state;
        let scale = f.floor_width as f32 / 8.;
        egui::pos2(
            4. + f.center_x as f32 + x * scale,
            88. + f.center_y as f32 - y * scale,
        )
    };
    let original = runtime.state().borrow().scene_models.clone();
    floor_swipe(&ctx, &runtime, screen(-3., 0.), egui::Vec2::ZERO);
    let b = frame(vec![])[0];
    assert!(b.distance(screen(-1., 2.)) < 2.);
    let touch = |id, pos, phase| Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        pos,
        phase,
        force: None,
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    frame(vec![
        touch(1, b, TouchPhase::Start),
        Event::PointerMoved(b),
        button(b, true),
    ]);
    let moved = b + vec2(0., 18.);
    let preview = frame(vec![
        touch(1, moved, TouchPhase::Move),
        Event::PointerMoved(moved),
    ]);
    assert!(preview[0].distance(moved) < 2.);
    let c = moved + vec2(100., 0.);
    let before = screen(1., 0.).distance(screen(0., 0.));
    frame(vec![touch(2, c, TouchPhase::Start)]);
    let spread = c + vec2(25., 0.);
    frame(vec![touch(2, spread, TouchPhase::Move)]);
    frame(vec![touch(2, spread, TouchPhase::End)]);
    frame(vec![
        touch(1, moved, TouchPhase::End),
        button(moved, false),
        Event::PointerGone,
    ]);
    let scale = screen(1., 0.).distance(screen(0., 0.));
    assert!(scale > before);
    assert_eq!(runtime.state().borrow().scene_models, original);
    let grips = frame(vec![]);
    assert!(grips[0].distance(screen(-1., 2.)) < 2.);
    assert!(grips[1].distance(screen(1., 2.)) < 2.);
    floor_swipe(&ctx, &runtime, grips[0], vec2(scale * 0.5, 0.));
    let p = runtime.state().borrow().scene_models[0].positions[0].clone();
    assert!((p.curve1_x.unwrap() + 0.5).abs() < 0.001);
    assert_eq!(
        (p.curve1_y, p.curve2_x, p.curve2_y),
        (Some(2.), Some(1.), Some(2.))
    );
}

#[test]
fn movement_spline_touch_edits_survive_pan_zoom_and_save() {
    use egui::{pos2, vec2};
    let file = create_temp_file("choreo");
    fs::write(file.path(), r#"{
        "Settings": {}, "Floor": {"SizeFront":4,"SizeBack":4,"SizeLeft":4,"SizeRight":4},
        "Roles":[{"$id":"1"}],
        "Dancers":[{"$id":"2","Role":{"$ref":"1"},"Shortcut":"1"},{"$id":"3","Role":{"$ref":"1"},"Shortcut":"1"}],
        "Scenes":[
            {"Name":"A","Timestamp":"0","Positions":[
                {"Dancer":{"$ref":"2"},"X":-2,"Y":0,"O":90,"HeadAngle":-45,"BX":-1,"BY":1.5,"CX":1,"CY":1.5},
                {"Dancer":{"$ref":"3"},"X":0,"Y":-2}]},
            {"Name":"D","Timestamp":"2","Positions":[
                {"Dancer":{"$ref":"3"},"X":0,"Y":-2},
                {"Dancer":{"$ref":"2"},"X":2,"Y":0}]}]
    }"#).unwrap();
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    runtime.route_external_file_path(&file.path().to_string_lossy());
    let ctx = egui::Context::default();
    let frame = || floor_frame(&ctx, &runtime, Vec::new());
    let swipe = |p, d| floor_swipe(&ctx, &runtime, p, d);
    let tap = |p| swipe(p, egui::Vec2::ZERO);
    let settle = || {
        for _ in 0..4 {
            frame();
        }
    };
    settle();
    tap(pos2(460., 42.));
    settle();
    swipe(pos2(460., 350.), vec2(0., -220.));
    for _ in 0..60 {
        frame();
    }
    tap(pos2(460., 378.));
    settle();
    assert_eq!(
        runtime.state().borrow().selected_mode_index,
        8,
        "select Movement spline by touch"
    );
    assert!(frame().is_empty());
    let screen = |x: f32, y: f32| {
        let state = runtime.state();
        let s = state.borrow();
        let f = &s.floor_state;
        let scale = f.floor_width as f32 / 8.;
        pos2(
            4. + f.center_x as f32 + x * scale,
            88. + f.center_y as f32 - y * scale,
        )
    };
    let source = || runtime.state().borrow().scene_models[0].positions[0].clone();
    let original = runtime.state().borrow().scene_models.clone();
    tap(screen(-2., 0.));
    let handles = frame();
    assert!(handles[0].distance(screen(-1., 1.5)) < 2.);
    assert!(handles[1].distance(screen(1., 1.5)) < 2.);
    let origin = screen(0., 0.);
    swipe(pos2(140., 155.), vec2(40., 24.));
    assert!(screen(0., 0.).distance(origin) > 30.);
    let before = screen(1., 0.).distance(screen(0., 0.));
    let wheel = egui::Event::MouseWheel {
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0., 120.),
        modifiers: egui::Modifiers::CTRL,
    };
    floor_frame(
        &ctx,
        &runtime,
        vec![egui::Event::PointerMoved(screen(0., 0.)), wheel],
    );
    settle();
    let scale = screen(1., 0.).distance(screen(0., 0.));
    assert!(scale > before);
    assert_eq!(runtime.state().borrow().scene_models, original);
    let handles = frame();
    assert!(handles[0].distance(screen(-1., 1.5)) < 2.);
    assert!(handles[1].distance(screen(1., 1.5)) < 2.);
    swipe(handles[0], vec2(-scale * 0.5, -scale * 0.5));
    assert_eq!(source().curve2_x, Some(1.));
    swipe(frame()[1], vec2(scale * 0.5, scale * 0.5));
    let p = source();
    assert!((p.curve1_x.unwrap() + 1.5).abs() < 0.001 && (p.curve1_y.unwrap() - 2.).abs() < 0.001);
    assert!((p.curve2_x.unwrap() - 1.5).abs() < 0.001 && (p.curve2_y.unwrap() - 1.).abs() < 0.001);
    assert_eq!(
        (p.x, p.y, p.orientation, p.head_angle),
        (-2., 0., Some(90.), Some(-45.))
    );
    assert_eq!(
        runtime.state().borrow().scene_models[0].positions[1],
        original[0].positions[1]
    );
    assert_eq!(runtime.state().borrow().scene_models[1], original[1]);
    runtime.dispatch(ChoreoMainAction::ResetFloorViewport);
    settle();
    assert!(frame()[0].distance(screen(-1.5, 2.)) < 2.);
    runtime.dispatch(ChoreoMainAction::RequestSaveChoreo);
    let reopened = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    reopened.route_external_file_path(&file.path().to_string_lossy());
    reopened.dispatch(ChoreoMainAction::UpdateAudioPosition { seconds: 1. });
    let mid = reopened.state().borrow().floor_state.interpolated_positions[0];
    assert!(mid.x.abs() < 0.001 && (mid.y - 1.125).abs() < 0.001);
    tap(screen(-2., 0.));
    tap(screen(-2., 0.));
    let p = source();
    assert_eq!(
        (p.curve1_x, p.curve1_y, p.curve2_x, p.curve2_y),
        (None, None, None, None)
    );
    // A control on the dancer must not displace a distant control.
    let key = runtime.state().borrow().floor_state.source_positions[0]
        .dancer_key
        .clone()
        .unwrap();
    use choreo_components::floor::state::FloorPosition;
    runtime.dispatch(ChoreoMainAction::SetMovementSpline {
        scene_index: 0,
        dancer_key: key,
        controls: Some([FloorPosition::new(-2., 0.), FloorPosition::new(2., 2.)]),
    });
    assert!(frame()[1].distance(screen(2., 2.)) < 2.);
    // Even a stationary dancer must have two distinct, usable handles.
    tap(screen(0., -2.));
    let handles = frame();
    assert!(handles[0].distance(handles[1]) >= 48.);
    swipe(handles[1], vec2(scale, 0.));
    assert!(
        runtime.state().borrow().scene_models[0].positions[1]
            .curve2_x
            .unwrap()
            > 0.9
    );
    runtime.dispatch(ChoreoMainAction::SelectScene { index: 1 });
    settle();
    tap(screen(2., 0.));
    assert!(frame().is_empty());
}

#[test]
fn touch_drag_and_double_tap_edit_only_the_active_dancer_angle() {
    use egui::pos2;

    let file = create_temp_file("choreo");
    fs::write(
        file.path(),
        r#"{
        "Settings": {}, "Floor": {"SizeFront": 4, "SizeBack": 4, "SizeLeft": 4, "SizeRight": 4},
        "Roles": [{"$id":"1"}],
        "Dancers": [
            {"$id":"2","Role":{"$ref":"1"},"Shortcut":"1"},
            {"$id":"3","Role":{"$ref":"1"},"Shortcut":"1"}],
        "Scenes": [
            {"Name":"Start","Timestamp":"0","Positions":[
                {"Dancer":{"$ref":"2"},"X":0,"Y":0},
                {"Dancer":{"$ref":"3"},"X":2,"Y":0,"O":45}]},
            {"Name":"Next","Timestamp":"2","Positions":[
                {"Dancer":{"$ref":"3"},"X":1,"Y":0,"O":30},
                {"Dancer":{"$ref":"2"},"X":0,"Y":1,"O":180}]}]
    }"#,
    )
    .expect("write orientation fixture");
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    runtime.route_external_file_path(&file.path().to_string_lossy());
    let context = egui::Context::default();
    let frame = |events| {
        floor_frame(&context, &runtime, events);
    };
    let settle = || {
        for _ in 0..4 {
            frame(Vec::new());
        }
    };
    let swipe = |start, delta| floor_swipe(&context, &runtime, start, delta);
    settle();
    let open_modes = || {
        swipe(pos2(460.0, 42.0), egui::Vec2::ZERO);
        settle();
        assert!(
            egui::Popup::is_id_open(
                &context,
                egui::Id::unique("main_page_mode_dropdown").with("popup")
            ),
            "a finger tap should open the edit modes"
        );
    };
    open_modes();
    swipe(pos2(460.0, 350.0), egui::vec2(0.0, -180.0));
    for _ in 0..60 {
        frame(Vec::new());
    }
    swipe(pos2(460.0, 268.0), egui::Vec2::ZERO);
    settle();
    assert_eq!(
        runtime.state().borrow().selected_mode_index,
        6,
        "select body by touch"
    );
    let point = runtime.state().borrow().floor_state.rendered_positions[0].point;
    let start = pos2(point.x as f32 + 4.0, point.y as f32 + 88.0);
    let gesture = |delta: egui::Vec2| swipe(start, delta);
    let angles = || {
        let state = runtime.state();
        let state = state.borrow();
        let p = &state.scene_models[0].positions[0];
        (p.orientation, p.head_angle)
    };
    let mut errors = Vec::new();
    gesture(egui::vec2(-80.0, 0.0));
    check_eq!(errors, angles(), (Some(90.0), None::<f64>));
    open_modes();
    swipe(pos2(460.0, 322.0), egui::Vec2::ZERO);
    settle();
    assert_eq!(
        runtime.state().borrow().selected_mode_index,
        7,
        "select head by touch"
    );
    // Chest faces screen left. Aim behind either shoulder.
    gesture(egui::vec2(60.0, 60.0));
    check_eq!(errors, angles(), (Some(90.0), Some(-90.0)));
    gesture(egui::vec2(60.0, -60.0));
    check_eq!(errors, angles(), (Some(90.0), Some(90.0)));
    gesture(egui::vec2(-60.0, 60.0));
    check_eq!(errors, angles(), (Some(90.0), Some(-45.0)));
    runtime.dispatch(ChoreoMainAction::RequestSaveChoreo);
    let saved = import(&fs::read_to_string(file.path()).expect("read saved file"))
        .expect("parse saved file");
    let model = ChoreographyModelMapper.map_to_model(&saved);
    check_eq!(errors, model.scenes[0].positions[0].head_angle, Some(-45.0));
    check_eq!(errors, model.scenes[0].positions[1].orientation, Some(45.0));
    check_eq!(errors, model.scenes[1].positions[0].orientation, Some(30.0));
    check_eq!(
        errors,
        runtime.state().borrow().floor_state.rendered_positions[0].point,
        point
    );
    let tap = || gesture(egui::Vec2::ZERO);
    tap();
    check_eq!(errors, angles(), (Some(90.0), Some(-45.0)));
    tap();
    check_eq!(errors, angles(), (Some(90.0), None::<f64>));
    gesture(egui::vec2(-80.0, 0.0));
    check_eq!(errors, angles(), (Some(90.0), Some(0.0)));
    open_modes();
    swipe(pos2(460.0, 268.0), egui::Vec2::ZERO);
    settle();
    tap();
    tap();
    check_eq!(errors, angles(), (None::<f64>, Some(0.0)));
    assert_no_errors(errors);
}

#[test]
fn formation_head_turns_are_limited_before_interpolation() {
    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    let contents = r#"{
        "Settings": {}, "Floor": {},
        "Roles": [{"$id":"1"}],
        "Dancers": [{"$id":"2","Role":{"$ref":"1"},"Shortcut":"1"}],
        "Scenes": [
            {"Name":"Left","Timestamp":"0","Positions":[
                {"Dancer":{"$ref":"2"},"X":0,"Y":0,"O":225,"HeadAngle":-120}]},
            {"Name":"Right","Timestamp":"2","Positions":[
                {"Dancer":{"$ref":"2"},"X":0,"Y":0,"O":225,"HeadAngle":150}]}]
    }"#;
    runtime.dispatch(ChoreoMainAction::RequestOpenChoreo(OpenChoreoRequested {
        file_path: None,
        file_name: Some("head-turns.choreo".to_owned()),
        contents: contents.to_owned(),
    }));
    for (seconds, expected) in [(0.0, -90.0), (0.5, -45.0), (1.0, 0.0), (2.0, 90.0)] {
        runtime.dispatch(ChoreoMainAction::UpdateAudioPosition { seconds });
        let state = runtime.state();
        let state = state.borrow();
        let dancer = &state.floor_state.rendered_positions[0];
        assert_eq!(dancer.orientation_degrees, Some(225.0));
        assert_eq!(dancer.head_angle_degrees, Some(expected), "at {seconds}s");
    }
    let state = runtime.state();
    let state = state.borrow();
    let scenes = &state.choreography_settings_state.choreography.scenes;
    assert_eq!(scenes[0].positions[0].head_angle, Some(-120.0));
    assert_eq!(scenes[1].positions[0].head_angle, Some(150.0));
}

#[test]
fn imported_facings_rotate_independently_of_travel_and_keep_labels_upright() {
    use choreo_components::floor::state::FloorLayer;
    use egui::Shape;

    let runtime = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies::default());
    let contents = r#"{
        "Settings": {}, "Floor": {"SizeFront": 5, "SizeBack": 5, "SizeLeft": 5, "SizeRight": 5},
        "Roles": [{"$id": "1"}],
        "Dancers": [
            {"$id": "2", "Role": {"$ref": "1"}, "Shortcut": "7"},
            {"$id": "3", "Role": {"$ref": "1"}, "Shortcut": "7"},
            {"$id": "4", "Role": {"$ref": "1"}, "Shortcut": "8"}
        ],
        "Scenes": [
            {"Name": "Start", "Timestamp": "0", "Positions": [
                {"Dancer": {"$ref": "2"}, "X": -3, "Y": 0, "O": 315, "HeadAngle": 0},
                {"Dancer": {"$ref": "3"}, "X": 0, "Y": 0, "O": 90, "HeadAngle": -90},
                {"Dancer": {"$ref": "4"}, "X": 3, "Y": 0}
            ]},
            {"Name": "End", "Timestamp": "2", "Positions": [
                {"Dancer": {"$ref": "3"}, "X": 0, "Y": 0, "O": 90, "HeadAngle": 90},
                {"Dancer": {"$ref": "2"}, "X": -2, "Y": 0, "O": 45, "HeadAngle": 0},
                {"Dancer": {"$ref": "4"}, "X": 3, "Y": 0, "O": 180}
            ]}
        ]
    }"#;
    runtime.dispatch(ChoreoMainAction::RequestOpenChoreo(OpenChoreoRequested {
        file_path: None,
        file_name: Some("facings.choreo".to_string()),
        contents: contents.to_string(),
    }));
    let context = egui::Context::default();
    let draw_at = |seconds| {
        runtime.dispatch(ChoreoMainAction::UpdateAudioPosition { seconds });
        let mut floor = runtime.state().borrow().floor_state.clone();
        floor.layer_order = vec![FloorLayer::PositionCircles, FloorLayer::PositionNumbers];
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            let _ = choreo_components::floor::ui::draw(ui, &floor);
        });
        output.textures_delta.clear();
        let mut bodies = Vec::new();
        let mut fronts = Vec::new();
        let mut labels = Vec::new();
        let mut circles = Vec::new();
        for clipped in output.shapes {
            match clipped.shape {
                Shape::Path(path) if path.points.len() == 3 => {
                    fronts.push(egui::Rect::from_points(&path.points).center())
                }
                Shape::Path(path) if path.closed => {
                    bodies.push(egui::Rect::from_points(&path.points))
                }
                Shape::Circle(circle) if circle.fill != egui::Color32::TRANSPARENT => {
                    circles.push(circle)
                }
                Shape::Text(text) => labels.push(text.angle),
                _ => {}
            }
        }
        (bodies, fronts, labels, circles)
    };

    let mut errors = Vec::new();
    let (bodies, fronts, labels, circles) = draw_at(1.0);
    check_eq!(errors, circles.len(), 3);
    if let ([head, other_head, unknown], [body, other_body]) =
        (circles.as_slice(), bodies.as_slice())
    {
        check!(errors, head.radius < unknown.radius);
        check!(errors, head.center.y > body.center().y);
        check!(errors, other_head.center.x < other_body.center().x);
    }
    check_eq!(errors, labels, vec![0.0; 3]);
    check_eq!(errors, bodies.len(), 2);
    check_eq!(errors, fronts.len(), 2);
    if let ([first, second], [front, side]) = (bodies.as_slice(), fronts.as_slice()) {
        check!(errors, first.width() > first.height());
        check!(errors, second.height() > second.width());
        check!(
            errors,
            front.y > first.center().y && (front.x - first.center().x).abs() < 0.01
        );
        check!(
            errors,
            side.x < second.center().x && (side.y - second.center().y).abs() < 0.01
        );
    }
    let (_, start_noses, _, start_heads) = draw_at(0.0);
    let (end_bodies, end_noses, _, end_heads) = draw_at(2.0);
    check_eq!(errors, end_bodies.len(), 3);
    check_eq!(errors, end_heads.len(), 3);
    // The third dancer now has a body angle but no head turn.
    check_eq!(errors, end_noses.len(), 2);
    // The second dancer keeps facing 90° while looking left, center, then right.
    if let (Some(nose), Some(head)) = (start_noses.get(1), start_heads.get(1)) {
        check!(
            errors,
            nose.y > head.center.y && (nose.x - head.center.x).abs() < 0.01
        );
    }
    if let (Some(nose), Some(head)) = (end_noses.get(1), end_heads.get(1)) {
        check!(
            errors,
            nose.y < head.center.y && (nose.x - head.center.x).abs() < 0.01
        );
    }

    let state = runtime.state();
    let state = state.borrow();
    let saved = export(
        &ChoreographyModelMapper.map_to_json(&state.choreography_settings_state.choreography),
    )
    .expect("serialize head turns");
    let json: serde_json::Value = serde_json::from_str(&saved).expect("valid choreography");
    let positions = &json["Scenes"][0]["Positions"];
    check_eq!(errors, positions[0]["HeadAngle"].as_f64(), Some(0.0));
    check_eq!(errors, positions[1]["HeadAngle"].as_f64(), Some(-90.0));
    check!(errors, positions[2].get("HeadAngle").is_none());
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
