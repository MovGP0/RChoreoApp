use crate::floor::floor_component::actions::FloorAction;
use crate::floor::floor_component::reducer::reduce;
use crate::floor::floor_component::state::FloorLayer;
use crate::floor::floor_component::state::FloorPosition;
use crate::floor::floor_component::state::FloorState;
use crate::floor::floor_component::state::Point;
use crate::floor::floor_component::state::SceneRenderPosition;
use crate::floor::floor_component::state::TouchAction;
use crate::floor::floor_component::state::TouchDeviceType;
use crate::floor::floor_component::ui::floor_canvas_color_roles;
use std::fs;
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

fn check_close(errors: &mut Vec<String>, label: &str, actual: f64, expected: f64) {
    let epsilon = 0.001;
    if (actual - expected).abs() > epsilon {
        errors.push(format!(
            "{label}: expected {expected} +/- {epsilon}, got {actual}"
        ));
    }
}

fn assert_no_errors(errors: Vec<String>) {
    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

#[test]
fn floor_canvas_material_roles_match_original_choreoapp() {
    let palette = crate::material::styling::material_palette::MaterialPalette::dark();
    let roles = floor_canvas_color_roles(palette);
    let mut errors = Vec::new();

    check_eq!(errors, roles.canvas_background, palette.surface);
    check_eq!(errors, roles.grid, palette.secondary);
    check_eq!(errors, roles.floor_border, palette.primary);

    assert_no_errors(errors);
}

#[test]
fn draw_floor_builds_expected_layer_order_and_primitives() {
    let mut state = FloorState {
        show_legend: true,
        ..FloorState::default()
    };

    reduce(
        &mut state,
        FloorAction::SetPositions {
            positions: vec![
                FloorPosition::new(120.0, 180.0),
                FloorPosition::new(180.0, 220.0),
                FloorPosition::new(260.0, 280.0),
            ],
        },
    );
    reduce(
        &mut state,
        FloorAction::SelectRectangle {
            start: Point::new(110.0, 170.0),
            end: Point::new(300.0, 300.0),
        },
    );
    reduce(
        &mut state,
        FloorAction::SetSvgOverlay {
            svg_path: Some("overlay.svg".to_string()),
        },
    );
    reduce(
        &mut state,
        FloorAction::SetAxisLabels {
            x_axis: "Left/Right".to_string(),
            y_axis: "Front/Back".to_string(),
        },
    );
    reduce(
        &mut state,
        FloorAction::SetLegendEntries {
            entries: vec![("Couple A".to_string(), [255, 0, 0, 255])],
        },
    );
    reduce(
        &mut state,
        FloorAction::SetPlacementRemaining { count: Some(2) },
    );
    reduce(&mut state, FloorAction::DrawFloor);

    let mut errors = Vec::new();

    check_eq!(
        errors,
        state.layer_order,
        vec![
            FloorLayer::Background,
            FloorLayer::GridLines,
            FloorLayer::FloorSvg,
            FloorLayer::PathSegments,
            FloorLayer::PositionCircles,
            FloorLayer::PositionNumbers,
            FloorLayer::SelectionSegments,
            FloorLayer::HeaderOverlay,
        ]
    );
    check!(errors, state.background_rect.is_some());
    check!(errors, state.header_overlay_rect.is_some());
    check!(errors, state.svg_overlay_bounds.is_some());
    check!(errors, !state.grid_lines.is_empty());
    check!(errors, !state.path_segments.is_empty());
    check!(errors, !state.dashed_path_segments.is_empty());
    check_eq!(errors, state.position_circles.len(), 3);
    check_eq!(errors, state.position_labels.len(), 3);
    check_eq!(errors, state.selection_segments.len(), 4);
    check_eq!(errors, state.center_mark_segments.len(), 2);
    check_eq!(errors, state.axis_labels.len(), 2);
    check_eq!(errors, state.legend_entries.len(), 1);
    check_eq!(errors, state.legend_entries[0].name, "Couple A");
    check_eq!(errors, state.placement_remaining, Some(2));

    assert_no_errors(errors);
}

#[test]
fn draw_floor_reads_svg_file_for_egui_overlay_image() {
    let svg_file = create_temp_svg_file();
    let path = svg_file.path();
    fs::write(
        path,
        r##"<svg viewBox="0 0 100 50">
  <line x1="0" y1="0" x2="100" y2="50" stroke="#ff0000" stroke-width="2" />
  <polyline points="0,50 50,0 100,50" stroke="#0000ff" fill="none" />
</svg>"##,
    )
    .expect("test svg should be written");

    let mut state = FloorState::default();
    reduce(
        &mut state,
        FloorAction::SetSvgOverlay {
            svg_path: Some(path.to_string_lossy().into_owned()),
        },
    );
    reduce(&mut state, FloorAction::DrawFloor);

    let mut errors = Vec::new();

    let expected_bytes = fs::read(path).expect("test svg should still exist");
    check_eq!(
        errors,
        state.svg_source_path.as_deref(),
        Some(path.to_string_lossy().as_ref())
    );
    check_eq!(
        errors,
        state.svg_source_bytes.as_deref(),
        Some(expected_bytes.as_slice())
    );
    check_eq!(errors, state.svg_source_size, Some((100.0, 50.0)));
    check_eq!(
        errors,
        state.svg_overlay_bounds,
        Some(
            crate::floor::floor_component::state::RectPrimitive::from_xywh(
                state.center_x - (state.layout_width_px / 2.0),
                state.center_y - (state.layout_width_px / 4.0),
                state.layout_width_px,
                state.layout_width_px / 2.0
            )
        )
    );

    assert_no_errors(errors);
}

#[test]
fn layout_reserves_header_and_binds_overlay_to_floor_coordinates() {
    let mut state = FloorState::default();

    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 1200.0,
            height_px: 900.0,
        },
    );

    let header = state
        .header_overlay_rect
        .expect("header overlay should be built from layout");
    let mut errors = Vec::new();

    check!(errors, state.floor_y >= state.header_height_px);
    check_eq!(errors, header.x, state.floor_x);
    check_eq!(errors, header.width, state.floor_width);
    check!(
        errors,
        (header.y - (state.floor_y - state.header_height_px)).abs() < 0.001
    );

    assert_no_errors(errors);
}

struct TempSvgFile {
    _temp_dir: TempDir,
    path: std::path::PathBuf,
}

impl TempSvgFile {
    fn path(&self) -> &std::path::Path {
        &self.path
    }
}

fn create_temp_svg_file() -> TempSvgFile {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let path = temp_dir.path().join("floor_overlay.svg");
    TempSvgFile {
        _temp_dir: temp_dir,
        path,
    }
}

#[test]
fn legend_panel_uses_layout_metrics_and_sits_right_of_floor() {
    let mut state = FloorState {
        show_legend: true,
        ..FloorState::default()
    };

    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 2200.0,
            height_px: 900.0,
        },
    );
    reduce(
        &mut state,
        FloorAction::SetLegendEntries {
            entries: vec![("Couple A".to_string(), [255, 0, 0, 255])],
        },
    );
    reduce(&mut state, FloorAction::DrawFloor);

    let legend = state
        .legend_panel_rect
        .expect("legend panel rect should be built when entries are present");
    let mut errors = Vec::new();

    check!(errors, legend.x >= state.floor_x + state.floor_width);
    check!(
        errors,
        (legend.width - (state.metrics.legend_panel_width * state.layout_scale)).abs() < 0.001
    );
    check!(
        errors,
        (legend.height - (state.metrics.legend_panel_height * state.layout_scale)).abs() < 0.001
    );

    assert_no_errors(errors);
}

#[test]
fn legend_panel_pans_and_scales_with_floor_transform() {
    let mut state = FloorState {
        show_legend: true,
        ..FloorState::default()
    };
    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 4000.0,
            height_px: 2000.0,
        },
    );
    reduce(
        &mut state,
        FloorAction::SetLegendEntries {
            entries: vec![("Couple A".to_string(), [255, 0, 0, 255])],
        },
    );
    reduce(&mut state, FloorAction::DrawFloor);
    let baseline = state
        .legend_panel_rect
        .expect("legend panel rect should be built before transform");

    state.transformation_matrix.set_uniform_scale(1.5);
    state.transformation_matrix.translate(84.0, 60.0);
    reduce(&mut state, FloorAction::DrawFloor);
    let transformed = state
        .legend_panel_rect
        .expect("legend panel rect should be built after transform");

    let mut errors = Vec::new();
    let expected_margin =
        48.0 * state.zoom * state.layout_scale * state.transformation_matrix.scale_x;

    check_close(
        &mut errors,
        "legend_width",
        transformed.width,
        baseline.width * 1.5,
    );
    check_close(
        &mut errors,
        "legend_x_margin",
        transformed.x - (state.floor_x + state.floor_width),
        expected_margin,
    );
    check_close(&mut errors, "legend_y", transformed.y, state.floor_y);

    assert_no_errors(errors);
}

#[test]
fn legend_panel_height_fits_all_rows() {
    let mut state = FloorState {
        show_legend: true,
        ..FloorState::default()
    };
    let entries: Vec<(String, [u8; 4])> = (1..=20)
        .map(|index| (format!("Couple {index}"), [255, 0, 0, 255]))
        .collect();

    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 4000.0,
            height_px: 2000.0,
        },
    );
    reduce(&mut state, FloorAction::SetLegendEntries { entries });
    reduce(&mut state, FloorAction::DrawFloor);

    let legend = state
        .legend_panel_rect
        .expect("legend panel rect should be built when entries are present");
    let expected_minimum_height = state.metrics.legend_content_padding_top
        + (state.legend_entries.len() as f64 * 24.0 * state.zoom)
        + state.metrics.legend_content_padding_bottom;

    let mut errors = Vec::new();
    check!(errors, legend.height >= expected_minimum_height);

    assert_no_errors(errors);
}

#[test]
fn legend_panel_height_fits_scene_derived_rows() {
    let mut state = FloorState {
        show_legend: true,
        source_positions: (1..=20)
            .map(|index| SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some(format!("id:{index}")),
                dancer_name: format!("Dancer {index}"),
                shortcut: index.to_string(),
                x: f64::from(index),
                y: 0.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            })
            .collect(),
        ..FloorState::default()
    };

    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 4000.0,
            height_px: 2000.0,
        },
    );
    reduce(&mut state, FloorAction::DrawFloor);

    let legend = state
        .legend_panel_rect
        .expect("legend panel rect should be built when derived entries are present");
    let expected_minimum_height = state.metrics.legend_content_padding_top
        + (state.legend_entries.len() as f64 * 24.0 * state.zoom)
        + state.metrics.legend_content_padding_bottom;

    let mut errors = Vec::new();
    check!(errors, legend.height >= expected_minimum_height);
    check_eq!(errors, state.legend_entries.len(), 20);

    assert_no_errors(errors);
}

#[test]
fn side_position_labels_scale_with_floor_transform() {
    let mut state = FloorState {
        positions_at_side: true,
        source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:1".to_string()),
                dancer_name: "Lead".to_string(),
                shortcut: "L".to_string(),
                x: -1.0,
                y: 1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [220, 20, 60, 255],
                border_color: [128, 0, 0, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:2".to_string()),
                dancer_name: "Follow".to_string(),
                shortcut: "F".to_string(),
                x: 1.0,
                y: -1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
        ],
        ..FloorState::default()
    };

    reduce(&mut state, FloorAction::DrawFloor);
    let baseline_top_gap = state.floor_y
        - state
            .axis_labels
            .iter()
            .filter(|label| label.position.y < state.floor_y)
            .map(|label| label.position.y)
            .fold(f64::INFINITY, f64::min);

    state.transformation_matrix.set_uniform_scale(1.5);
    reduce(&mut state, FloorAction::DrawFloor);
    let transformed_top_gap = state.floor_y
        - state
            .axis_labels
            .iter()
            .filter(|label| label.position.y < state.floor_y)
            .map(|label| label.position.y)
            .fold(f64::INFINITY, f64::min);

    let mut errors = Vec::new();
    check_close(
        &mut errors,
        "side_position_top_gap",
        transformed_top_gap,
        baseline_top_gap * 1.5,
    );

    assert_no_errors(errors);
}

#[test]
fn overlays_scale_with_available_layout_size_like_floor() {
    let svg_file = create_temp_svg_file();
    let svg_path = svg_file.path();
    fs::write(
        svg_path,
        r##"<svg viewBox="0 0 100 50"><path d="M 0 0 L 100 50" stroke="#ff0000" /></svg>"##,
    )
    .expect("test svg should be written");

    let mut large = resize_overlay_state(svg_path.to_string_lossy().as_ref());
    reduce(
        &mut large,
        FloorAction::SetLayout {
            width_px: 1200.0,
            height_px: 900.0,
        },
    );
    reduce(&mut large, FloorAction::DrawFloor);

    let mut small = resize_overlay_state(svg_path.to_string_lossy().as_ref());
    reduce(
        &mut small,
        FloorAction::SetLayout {
            width_px: 600.0,
            height_px: 450.0,
        },
    );
    reduce(&mut small, FloorAction::DrawFloor);

    let large_legend = large
        .legend_panel_rect
        .expect("large legend should be built");
    let small_legend = small
        .legend_panel_rect
        .expect("small legend should be built");
    let large_svg = large
        .svg_overlay_bounds
        .expect("large svg bounds should be built");
    let small_svg = small
        .svg_overlay_bounds
        .expect("small svg bounds should be built");
    let floor_scale_ratio = small.floor_width / large.floor_width;
    let large_top_gap = top_side_label_gap(&large);
    let small_top_gap = top_side_label_gap(&small);

    let mut errors = Vec::new();
    check_close(
        &mut errors,
        "legend_width_ratio",
        small_legend.width / large_legend.width,
        floor_scale_ratio,
    );
    check_close(
        &mut errors,
        "legend_height_ratio",
        small_legend.height / large_legend.height,
        floor_scale_ratio,
    );
    check_close(
        &mut errors,
        "svg_width_ratio",
        small_svg.width / large_svg.width,
        floor_scale_ratio,
    );
    check_close(
        &mut errors,
        "header_height_ratio",
        small.header_height_px / large.header_height_px,
        floor_scale_ratio,
    );
    check_close(
        &mut errors,
        "top_side_label_gap_ratio",
        small_top_gap / large_top_gap,
        floor_scale_ratio,
    );

    assert_no_errors(errors);
}

#[test]
fn header_overlay_scales_with_floor_transform() {
    let mut state = FloorState {
        choreography_name: "Viennese Waltz".to_string(),
        scene_name: "Opening".to_string(),
        ..FloorState::default()
    };

    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 1200.0,
            height_px: 900.0,
        },
    );
    reduce(&mut state, FloorAction::DrawFloor);
    let baseline = state
        .header_overlay_rect
        .expect("header overlay should be built before transform");

    state.transformation_matrix.set_uniform_scale(1.5);
    reduce(&mut state, FloorAction::DrawFloor);
    let transformed = state
        .header_overlay_rect
        .expect("header overlay should be built after transform");

    let mut errors = Vec::new();

    check_close(
        &mut errors,
        "header_width",
        transformed.width,
        baseline.width * 1.5,
    );
    check_close(
        &mut errors,
        "header_height",
        transformed.height,
        baseline.height * 1.5,
    );
    check_close(&mut errors, "header_x", transformed.x, state.floor_x);

    assert_no_errors(errors);
}

fn resize_overlay_state(svg_path: &str) -> FloorState {
    FloorState {
        choreography_name: "Viennese Waltz".to_string(),
        scene_name: "Opening".to_string(),
        positions_at_side: true,
        show_legend: true,
        svg_path: Some(svg_path.to_string()),
        source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:1".to_string()),
                dancer_name: "Lead".to_string(),
                shortcut: "L".to_string(),
                x: -1.0,
                y: 1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [220, 20, 60, 255],
                border_color: [128, 0, 0, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:2".to_string()),
                dancer_name: "Follow".to_string(),
                shortcut: "F".to_string(),
                x: 1.0,
                y: -1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
        ],
        ..FloorState::default()
    }
}

fn top_side_label_gap(state: &FloorState) -> f64 {
    state.floor_y
        - state
            .axis_labels
            .iter()
            .filter(|label| label.position.y < state.floor_y)
            .map(|label| label.position.y)
            .fold(f64::INFINITY, f64::min)
}

#[test]
fn header_overlay_sits_above_top_side_position_labels() {
    let mut state = FloorState {
        choreography_name: "Viennese Waltz".to_string(),
        scene_name: "Opening".to_string(),
        positions_at_side: true,
        source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:1".to_string()),
                dancer_name: "Lead".to_string(),
                shortcut: "L".to_string(),
                x: -1.0,
                y: 1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [220, 20, 60, 255],
                border_color: [128, 0, 0, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:2".to_string()),
                dancer_name: "Follow".to_string(),
                shortcut: "F".to_string(),
                x: 1.0,
                y: -1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
        ],
        ..FloorState::default()
    };

    reduce(&mut state, FloorAction::DrawFloor);

    let header = state
        .header_overlay_rect
        .expect("header overlay should be built");
    let top_label_y = state
        .axis_labels
        .iter()
        .filter(|label| label.position.y < state.floor_y)
        .map(|label| label.position.y)
        .fold(f64::INFINITY, f64::min);

    let mut errors = Vec::new();

    check!(errors, top_label_y.is_finite());
    check!(errors, header.y + header.height <= top_label_y);

    assert_no_errors(errors);
}

#[test]
fn draw_floor_projects_scene_render_positions_into_labels_legend_and_paths() {
    let mut state = FloorState {
        choreography_name: "Viennese Waltz".to_string(),
        scene_name: "Opening".to_string(),
        positions_at_side: true,
        show_legend: true,
        source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:1".to_string()),
                dancer_name: "Lead".to_string(),
                shortcut: "L".to_string(),
                x: -1.0,
                y: 1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [220, 20, 60, 255],
                border_color: [128, 0, 0, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:2".to_string()),
                dancer_name: "Follow".to_string(),
                shortcut: "F".to_string(),
                x: 1.0,
                y: -1.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
        ],
        previous_source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:1".to_string()),
                dancer_name: "Lead".to_string(),
                shortcut: "L".to_string(),
                x: -2.0,
                y: 0.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [220, 20, 60, 255],
                border_color: [128, 0, 0, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:2".to_string()),
                dancer_name: "Follow".to_string(),
                shortcut: "F".to_string(),
                x: 0.0,
                y: -2.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
        ],
        next_source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:1".to_string()),
                dancer_name: "Lead".to_string(),
                shortcut: "L".to_string(),
                x: 0.0,
                y: 2.0,
                curve1_x: Some(-0.5),
                curve1_y: Some(1.5),
                curve2_x: None,
                curve2_y: None,
                fill_color: [220, 20, 60, 255],
                border_color: [128, 0, 0, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("id:2".to_string()),
                dancer_name: "Follow".to_string(),
                shortcut: "F".to_string(),
                x: 2.0,
                y: 0.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [30, 144, 255, 255],
                border_color: [0, 64, 128, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
        ],
        ..FloorState::default()
    };

    reduce(
        &mut state,
        FloorAction::SetLayout {
            width_px: 1200.0,
            height_px: 900.0,
        },
    );
    reduce(&mut state, FloorAction::DrawFloor);

    let mut errors = Vec::new();

    check_eq!(errors, state.rendered_positions.len(), 2);
    check_eq!(errors, state.position_labels[0].text, "L");
    check!(errors, state.axis_labels.len() >= 4);
    check_eq!(errors, state.legend_entries[0].shortcut, "F");
    check_eq!(
        errors,
        state.legend_entries[0].position_text,
        "(1.00, -1.00)"
    );
    check!(errors, !state.path_segments.is_empty());
    check!(errors, !state.colored_path_segments.is_empty());
    check!(errors, !state.colored_dashed_path_segments.is_empty());
    check!(
        errors,
        state
            .colored_path_segments
            .iter()
            .any(|segment| segment.color == [220, 20, 60, 255])
    );
    check!(
        errors,
        state
            .colored_path_segments
            .iter()
            .any(|segment| segment.color == [30, 144, 255, 255])
    );
    check!(
        errors,
        state
            .colored_dashed_path_segments
            .iter()
            .any(|segment| segment.color == [220, 20, 60, 255])
    );
    check!(
        errors,
        state
            .colored_dashed_path_segments
            .iter()
            .any(|segment| segment.color == [30, 144, 255, 255])
    );

    assert_no_errors(errors);
}

#[test]
fn draw_floor_renders_dancer_fills_and_contrast_text_colors() {
    let mut state = FloorState {
        source_positions: vec![
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("light".to_string()),
                dancer_name: "Light".to_string(),
                shortcut: "L".to_string(),
                x: -1.0,
                y: 0.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [250, 250, 250, 255],
                border_color: [20, 20, 20, 255],
                text_color: [255, 255, 255, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("dark".to_string()),
                dancer_name: "Dark".to_string(),
                shortcut: "D".to_string(),
                x: 0.0,
                y: 0.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [16, 24, 32, 255],
                border_color: [240, 240, 240, 255],
                text_color: [0, 0, 0, 255],
                has_dancer: true,
            },
            SceneRenderPosition {
                orientation_degrees: None,
                head_angle_degrees: None,
                dancer_key: Some("transparent".to_string()),
                dancer_name: "Transparent".to_string(),
                shortcut: "T".to_string(),
                x: 1.0,
                y: 0.0,
                curve1_x: None,
                curve1_y: None,
                curve2_x: None,
                curve2_y: None,
                fill_color: [255, 0, 0, 0],
                border_color: [120, 0, 0, 255],
                text_color: [0, 0, 0, 255],
                has_dancer: true,
            },
        ],
        ..FloorState::default()
    };

    reduce(&mut state, FloorAction::DrawFloor);

    let mut errors = Vec::new();

    check_eq!(errors, state.rendered_positions.len(), 3);
    check_eq!(
        errors,
        state.rendered_positions[0].text_color,
        [0, 0, 0, 255]
    );
    check_eq!(
        errors,
        state.rendered_positions[1].text_color,
        [255, 255, 255, 255]
    );
    check!(errors, state.rendered_positions[2].fill_color[3] > 0);

    assert_no_errors(errors);
}

#[test]
fn touch_cancelled_clears_active_gesture_state() {
    let mut state = FloorState::default();

    reduce(
        &mut state,
        FloorAction::Touch {
            id: 7,
            action: TouchAction::Pressed,
            point: Point::new(20.0, 30.0),
            is_in_contact: true,
            device: TouchDeviceType::Touch,
        },
    );
    let mut errors = Vec::new();

    check_eq!(errors, state.active_touches.len(), 1);

    reduce(
        &mut state,
        FloorAction::Touch {
            id: 7,
            action: TouchAction::Cancelled,
            point: Point::new(20.0, 30.0),
            is_in_contact: false,
            device: TouchDeviceType::Touch,
        },
    );

    check!(errors, state.active_touches.is_empty());
    check!(errors, state.pinch_distance.is_none());
    check!(errors, state.pointer_anchor.is_none());

    assert_no_errors(errors);
}

#[test]
fn touch_device_variants_are_covered_for_contract_parity() {
    let mut state = FloorState::default();

    reduce(
        &mut state,
        FloorAction::Touch {
            id: 1,
            action: TouchAction::Pressed,
            point: Point::new(10.0, 10.0),
            is_in_contact: true,
            device: TouchDeviceType::Mouse,
        },
    );
    reduce(
        &mut state,
        FloorAction::Touch {
            id: 2,
            action: TouchAction::Pressed,
            point: Point::new(20.0, 20.0),
            is_in_contact: true,
            device: TouchDeviceType::Pen,
        },
    );

    let mut errors = Vec::new();

    check_eq!(errors, state.last_touch_device, Some(TouchDeviceType::Pen));
    check!(errors, state.active_touches.is_empty());
    check!(errors, state.pinch_distance.is_none());

    assert_no_errors(errors);
}
